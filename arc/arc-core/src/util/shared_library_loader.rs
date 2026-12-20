// port of: Arc-160.8/arc-core/src/arc/util/SharedLibraryLoader.java

//! Loads shared libraries from a natives jar file (desktop) or arm folders (Android). For desktop projects, have the natives jar
//! in the classpath, for Android projects put the shared libraries in the libs/armeabi and libs/armeabi-v7a folders.
//! @author mzechner
//! @author Nathan Sweet
//!
//! Port notes:
//! - `System.load` is `dlopen` through `libloading`; loaded libraries stay loaded for the life of the process, as in Java.
//! - The Java classpath (`getResourceAsStream("/" + path)`) is the list of directories and jars in the system property
//!   `java.class.path` (path-separator separated), defaulting to the directory of the executable.
//! - `java.io.File` is `std::path::PathBuf`; `IOException`s become `io::Result`.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use crate::rt::jrandom::JavaRandom;
use crate::rt::system;
use crate::rt::zip::Crc32;
use crate::rt::zip_file::ZipFile;
use crate::util::os::OS;

static LOADED_LIBRARIES: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
/// `synchronized(SharedLibraryLoader.class)`
static CLASS_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Default)]
pub struct SharedLibraryLoader {
    natives_jar: Option<String>,
}

/// `UUID.randomUUID().toString()`
fn random_uuid() -> String {
    let mut r = JavaRandom::new();
    let mut b = [0u8; 16];
    for chunk in b.chunks_mut(8) {
        chunk.copy_from_slice(&r.next_long().to_be_bytes());
    }
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// `new File(path).getName()`
fn file_name(path: &str) -> String {
    Path::new(path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn prop(name: &str) -> String {
    system::get_property(name).unwrap_or_else(|| "null".to_string())
}

/// `File.createTempFile(prefix, null)`
fn create_temp_file(prefix: &str) -> io::Result<PathBuf> {
    let dir = PathBuf::from(prop("java.io.tmpdir"));
    let mut r = JavaRandom::new();
    for _ in 0..100 {
        let n = r.next_long().unsigned_abs();
        let p = dir.join(format!("{prefix}{n}.tmp"));
        match fs::OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(_) => return Ok(p),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::other("Unable to create temporary file"))
}

#[cfg(unix)]
fn file_can_execute(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(file).map(|m| m.permissions().mode() & 0o111 != 0).unwrap_or(false)
}

#[cfg(not(unix))]
fn file_can_execute(file: &Path) -> bool {
    file.exists()
}

/// `setExecutable(true, false)`
#[cfg(unix)]
fn set_executable(file: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = fs::metadata(file) {
        let mut p = m.permissions();
        p.set_mode(p.mode() | 0o111);
        let _ = fs::set_permissions(file, p);
    }
}

#[cfg(not(unix))]
fn set_executable(_file: &Path) {}

fn file_can_write(file: &Path) -> bool {
    fs::metadata(file).map(|m| !m.permissions().readonly()).unwrap_or(false)
}

/// `System.load(path)`
fn system_load(path: &Path) -> Result<(), String> {
    // SAFETY: loading a native library runs its initializers, exactly what Java's System.load does.
    match unsafe { libloading::Library::new(path) } {
        Ok(lib) => {
            std::mem::forget(lib);
            Ok(())
        }
        Err(e) => Err(format!("UnsatisfiedLinkError: Can't load library: {} ({e})", path.display())),
    }
}

/// `System.loadLibrary(name)`: the platform library name searched by the system loader.
fn system_load_library(name: &str) -> Result<(), String> {
    // SAFETY: see system_load.
    match unsafe { libloading::Library::new(libloading::library_filename(name)) } {
        Ok(lib) => {
            std::mem::forget(lib);
            Ok(())
        }
        Err(e) => Err(format!("UnsatisfiedLinkError: no {name} in java.library.path ({e})")),
    }
}

/// The classpath roots searched by `getResourceAsStream`.
fn classpath() -> Vec<PathBuf> {
    match system::get_property("java.class.path") {
        Some(cp) => {
            let sep = if cfg!(windows) { ';' } else { ':' };
            cp.split(sep).filter(|s| !s.is_empty()).map(PathBuf::from).collect()
        }
        None => std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).into_iter().collect(),
    }
}

/// `Class.getResourceAsStream("/" + path)`
fn classpath_resource(path: &str) -> Option<Box<dyn Read + Send>> {
    for root in classpath() {
        if root.is_dir() {
            if let Ok(f) = File::open(root.join(path)) {
                return Some(Box::new(f));
            }
        } else if let Ok(z) = ZipFile::open(&root) {
            if let Some(e) = z.get_entry(path).cloned() {
                if let Ok(s) = z.get_input_stream(&e) {
                    return Some(s);
                }
            }
        }
    }
    None
}

impl SharedLibraryLoader {
    pub fn new() -> Self {
        SharedLibraryLoader { natives_jar: None }
    }

    /// Fetches the natives from the given natives jar file. Used for testing a shared lib on the fly.
    pub fn with_jar(natives_jar: &str) -> Self {
        SharedLibraryLoader { natives_jar: Some(natives_jar.to_string()) }
    }

    /// Sets the library as loaded, for when application code wants to handle libary loading itself.
    pub fn set_loaded(library_name: &str) {
        LOADED_LIBRARIES.lock().unwrap().insert(library_name.to_string());
    }

    pub fn is_loaded(library_name: &str) -> bool {
        LOADED_LIBRARIES.lock().unwrap().contains(library_name)
    }

    /// Returns a CRC of the remaining bytes in the stream (`Long.toString(crc, 16)`).
    pub fn crc(&self, mut input: impl Read) -> String {
        let mut crc = Crc32::new();
        let mut buffer = [0u8; 4096];
        loop {
            match input.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(length) => crc.update(&buffer[..length]),
            }
        }
        format!("{:x}", crc.get_value())
    }

    /// Maps a platform independent library name to a platform dependent name.
    pub fn map_library_name(&self, library_name: &str) -> String {
        let os = OS::get();
        if os.is_windows {
            return format!("{library_name}{}", if os.is_64_bit { "64.dll" } else { ".dll" });
        }
        if os.is_linux {
            return format!("lib{library_name}{}{}", if os.is_arm { "arm" } else { "" }, if os.is_64_bit { "64.so" } else { ".so" });
        }
        if os.is_mac {
            return format!("lib{library_name}{}{}", if os.is_arm { "arm" } else { "" }, if os.is_64_bit { "64.dylib" } else { ".dylib" });
        }
        library_name.to_string()
    }

    /// Loads a shared library for the platform the application is running on.
    /// `library_name`: the platform independent library name, without a prefix (eg lib) or suffix (eg .dll).
    pub fn load(&self, library_name: &str) {
        let os = OS::get();
        // in case of iOS, things have been linked statically to the executable, bail out.
        if os.is_ios {
            return;
        }

        let _lock = CLASS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if Self::is_loaded(library_name) {
            return;
        }
        let platform_name = self.map_library_name(library_name);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if os.is_android { system_load_library(&platform_name) } else { self.load_file(&platform_name) }
        }));
        let err = match result {
            Ok(Ok(())) => {
                Self::set_loaded(library_name);
                return;
            }
            Ok(Err(e)) => e,
            Err(p) => crate::rt::throwable::Throwable::from_panic(&*p).to_string(),
        };
        panic!(
            "ArcRuntimeException: Couldn't load shared library '{platform_name}' for target: {}{} (caused by {err})",
            os.os_name.as_deref().unwrap_or("null"),
            if os.is_64_bit { ", 64-bit" } else { ", 32-bit" }
        );
    }

    /// `readFile(String path)`: the file from the classpath or the natives jar.
    pub fn read_file(&self, path: &str) -> Box<dyn Read + Send> {
        let Some(jar) = &self.natives_jar else {
            return match classpath_resource(path) {
                Some(input) => input,
                None => panic!("ArcRuntimeException: Unable to read file for extraction: {path}"),
            };
        };

        // Read from JAR.
        let file = ZipFile::open(jar).unwrap_or_else(|e| panic!("ArcRuntimeException: Error reading '{path}' in JAR: {jar} ({e})"));
        let entry = file.get_entry(path).cloned().unwrap_or_else(|| panic!("ArcRuntimeException: Couldn't find '{path}' in JAR: {jar}"));
        file.get_input_stream(&entry).unwrap_or_else(|e| panic!("ArcRuntimeException: Error reading '{path}' in JAR: {jar} ({e})"))
    }

    /// Extracts the specified file to the specified directory if it does not already exist or the CRC does not match. If file
    /// extraction fails and the file exists at java.library.path, that file is returned.
    /// `dir_name`: the name of the subdirectory where the file will be extracted. If `None`, the file's CRC will be used.
    pub fn extract_file(&self, source_path: &str, dir_name: Option<&str>) -> io::Result<PathBuf> {
        let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> io::Result<PathBuf> {
            let source_crc = self.crc(self.read_file(source_path));
            let dir_name = dir_name.map(str::to_string).unwrap_or_else(|| source_crc.clone());

            let extracted_file = match self.get_extracted_file(&dir_name, &file_name(source_path)) {
                Some(f) => f,
                None => match self.get_extracted_file(&random_uuid(), &file_name(source_path)) {
                    Some(f) => f,
                    None => panic!("ArcRuntimeException: Unable to find writable path to extract file. Is the user home directory writable?"),
                },
            };
            self.extract_file_crc(source_path, &source_crc, &extracted_file)
        }));
        match attempt {
            Ok(r) => r,
            Err(p) => {
                // Fallback to file at java.library.path location, eg for applets.
                let file = PathBuf::from(prop("java.library.path")).join(source_path);
                if file.exists() {
                    return Ok(file);
                }
                std::panic::resume_unwind(p)
            }
        }
    }

    /// Extracts the specified file into the given directory if it does not already exist or the CRC does not match.
    pub fn extract_file_to(&self, source_path: &str, dir: &Path) -> io::Result<()> {
        let crc = self.crc(self.read_file(source_path));
        self.extract_file_crc(source_path, &crc, &dir.join(file_name(source_path)))?;
        Ok(())
    }

    /// Returns a path to a file that can be written. Tries multiple locations and verifies writing succeeds.
    /// Returns `None` if a writable path could not be found.
    fn get_extracted_file(&self, dir_name: &str, file_name: &str) -> Option<PathBuf> {
        let os = OS::get();
        // Temp directory with username in path.
        let ideal_file =
            PathBuf::from(format!("{}/arc{}/{}", prop("java.io.tmpdir"), os.username.as_deref().unwrap_or("null"), dir_name)).join(file_name);
        if self.can_write(&ideal_file) {
            return Some(ideal_file);
        }

        // System provided temp directory.
        if let Ok(file) = create_temp_file(dir_name) {
            if fs::remove_file(&file).is_ok() {
                let file = file.join(file_name);
                if self.can_write(&file) {
                    return Some(file);
                }
            }
        }

        // User home.
        let file = PathBuf::from(format!("{}/.arc/{}", os.user_home.as_deref().unwrap_or("null"), dir_name)).join(file_name);
        if self.can_write(&file) {
            return Some(file);
        }

        // Relative directory.
        let file = PathBuf::from(format!(".temp/{dir_name}")).join(file_name);
        if self.can_write(&file) {
            return Some(file);
        }

        // We are running in the OS X sandbox.
        if system::getenv("APP_SANDBOX_CONTAINER_ID").is_some() {
            return Some(ideal_file);
        }

        None
    }

    /// Returns true if the parent directories of the file can be created and the file can be written.
    fn can_write(&self, file: &Path) -> bool {
        let parent = file.parent().map(Path::to_path_buf).unwrap_or_default();
        let test_file;
        if file.exists() {
            if !file_can_write(file) || !self.can_execute(file) {
                return false;
            }
            // Don't overwrite existing file just to check if we can write to directory.
            test_file = parent.join(random_uuid());
        } else {
            let _ = fs::create_dir_all(&parent);
            if !parent.is_dir() {
                return false;
            }
            test_file = file.to_path_buf();
        }
        let ok = match File::create(&test_file) {
            Ok(f) => {
                drop(f);
                self.can_execute(&test_file)
            }
            Err(_) => false,
        };
        let _ = fs::remove_file(&test_file);
        ok
    }

    fn can_execute(&self, file: &Path) -> bool {
        if file_can_execute(file) {
            return true;
        }
        set_executable(file);
        file_can_execute(file)
    }

    /// `extractFile(String sourcePath, String sourceCrc, File extractedFile)`
    pub fn extract_file_crc(&self, source_path: &str, source_crc: &str, extracted_file: &Path) -> io::Result<PathBuf> {
        let mut extracted_crc: Option<String> = None;
        if extracted_file.exists() {
            if let Ok(f) = File::open(extracted_file) {
                extracted_crc = Some(self.crc(f));
            }
        }

        // If file doesn't exist or the CRC doesn't match, extract it to the temp dir.
        if extracted_crc.as_deref() != Some(source_crc) {
            let mut input = self.read_file(source_path);
            let res = (|| -> io::Result<()> {
                if let Some(parent) = extracted_file.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let mut output = File::create(extracted_file)?;
                io::copy(&mut input, &mut output)?;
                Ok(())
            })();
            if let Err(ex) = res {
                let abs = std::path::absolute(extracted_file).unwrap_or_else(|_| extracted_file.to_path_buf());
                panic!("ArcRuntimeException: Error extracting file: {source_path}\nTo: {} ({ex})", abs.display());
            }
        }

        Ok(extracted_file.to_path_buf())
    }

    /// Extracts the source file and calls System.load. Attemps to extract and load from multiple locations. Fails if all fail.
    fn load_file(&self, source_path: &str) -> Result<(), String> {
        let source_crc = self.crc(self.read_file(source_path));

        let file_name = file_name(source_path);

        // Temp directory with arc in path.
        let file = PathBuf::from(format!("{}/arc/{}", prop("java.io.tmpdir"), source_crc)).join(&file_name);
        let result = match self.load_file_at(source_path, &source_crc, &file) {
            None => return Ok(()),
            Some(e) => e,
        };

        // System provided temp directory.
        if let Ok(file) = create_temp_file(&source_crc) {
            if fs::remove_file(&file).is_ok() && self.load_file_at(source_path, &source_crc, &file).is_none() {
                return Ok(());
            }
        }

        // User home.
        let file = PathBuf::from(format!("{}/.arc/{}", OS::get().user_home.as_deref().unwrap_or("null"), source_crc)).join(&file_name);
        if self.load_file_at(source_path, &source_crc, &file).is_none() {
            return Ok(());
        }

        // Relative directory.
        let file = PathBuf::from(format!(".temp/{source_crc}")).join(&file_name);
        if self.load_file_at(source_path, &source_crc, &file).is_none() {
            return Ok(());
        }

        // Right next to the directory.
        let file = PathBuf::from(&file_name);
        if self.load_file_at(source_path, &source_crc, &file).is_none() {
            return Ok(());
        }

        // Fallback to java.library.path location, eg for applets.
        let file = PathBuf::from(prop("java.library.path")).join(source_path);
        if file.exists() {
            let abs = std::path::absolute(&file).unwrap_or(file);
            return system_load(&abs);
        }

        Err(format!("ArcRuntimeException: {result}"))
    }

    /// `loadFile(String sourcePath, String sourceCrc, File extractedFile)`: `None` if the file was extracted and loaded.
    pub fn load_file_at(&self, source_path: &str, source_crc: &str, extracted_file: &Path) -> Option<String> {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<(), String> {
            let f = self.extract_file_crc(source_path, source_crc, extracted_file).map_err(|e| e.to_string())?;
            let abs = std::path::absolute(&f).unwrap_or(f);
            system_load(&abs)
        }));
        match r {
            Ok(Ok(())) => None,
            Ok(Err(e)) => Some(e),
            Err(p) => Some(crate::rt::throwable::Throwable::from_panic(&*p).to_string()),
        }
    }
}
