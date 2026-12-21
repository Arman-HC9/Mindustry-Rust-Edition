//! `java.io.File`: an abstract pathname with Java's normalization and name/parent rules
//! (`UnixFileSystem`; a simplified `WinNTFileSystem` on Windows), plus the filesystem queries
//! used by `arc.files.Fi`. Like Java, queries never fail: they return `false`/`0`/`None`.
//!
//! Resources on the "classpath" (`Class.getResource`) are looked up in the directories registered
//! with [`add_classpath_root`]: the Rust binaries have no jar, so a launcher registers e.g.
//! `Mindustry-160.8/core/assets` (the folder that Gradle packs into the jar).

use std::cmp::Ordering;
use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use crate::rt::system;

/// `File.separatorChar`
pub const SEPARATOR_CHAR: char = if cfg!(windows) { '\\' } else { '/' };
/// `File.separator`
pub const SEPARATOR: &str = if cfg!(windows) { "\\" } else { "/" };

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct JFile {
    path: String,
    prefix_length: usize,
}

#[cfg(not(windows))]
fn normalize(pathname: &str) -> String {
    // UnixFileSystem.normalize: collapse duplicate slashes, drop a trailing slash (except for "/").
    let mut out = String::with_capacity(pathname.len());
    let mut prev = '\0';
    for c in pathname.chars() {
        if c == '/' && prev == '/' {
            continue;
        }
        out.push(c);
        prev = c;
    }
    if out.len() > 1 && out.ends_with('/') {
        out.pop();
    }
    out
}

#[cfg(not(windows))]
fn prefix_length(path: &str) -> usize {
    if path.starts_with('/') { 1 } else { 0 }
}

#[cfg(not(windows))]
fn resolve(parent: &str, child: &str) -> String {
    if child.is_empty() {
        return parent.to_string();
    }
    if child.starts_with('/') {
        if parent == "/" {
            return child.to_string();
        }
        return format!("{parent}{child}");
    }
    if parent == "/" {
        return format!("{parent}{child}");
    }
    format!("{parent}/{child}")
}

#[cfg(not(windows))]
fn default_parent() -> &'static str {
    "/"
}

#[cfg(windows)]
fn normalize(pathname: &str) -> String {
    // Simplified WinNTFileSystem.normalize: '/' becomes '\', duplicate separators collapse (except a
    // leading UNC "\\"), a trailing separator is dropped unless it ends a root ("C:\", "\").
    let s: String = pathname.chars().map(|c| if c == '/' { '\\' } else { c }).collect();
    let mut out = String::with_capacity(s.len());
    let mut prev = '\0';
    for (i, c) in s.chars().enumerate() {
        if c == '\\' && prev == '\\' && i != 1 {
            continue;
        }
        out.push(c);
        prev = c;
    }
    let is_root = out == "\\" || out == "\\\\" || (out.len() == 3 && out.as_bytes()[1] == b':' && out.ends_with('\\'));
    if out.len() > 1 && out.ends_with('\\') && !is_root {
        out.pop();
    }
    out
}

#[cfg(windows)]
fn prefix_length(path: &str) -> usize {
    let b = path.as_bytes();
    if b.len() >= 2 && b[1] == b':' {
        if b.len() >= 3 && b[2] == b'\\' { 3 } else { 2 }
    } else if path.starts_with("\\\\") {
        2
    } else if path.starts_with('\\') {
        1
    } else {
        0
    }
}

#[cfg(windows)]
fn resolve(parent: &str, child: &str) -> String {
    if child.is_empty() {
        return parent.to_string();
    }
    let child = child.strip_prefix('\\').unwrap_or(child);
    if parent.ends_with('\\') {
        return format!("{parent}{child}");
    }
    format!("{parent}\\{child}")
}

#[cfg(windows)]
fn default_parent() -> &'static str {
    "\\"
}

impl JFile {
    /// `new File(String pathname)`
    pub fn new(pathname: &str) -> JFile {
        let path = normalize(pathname);
        let prefix_length = prefix_length(&path);
        JFile { path, prefix_length }
    }

    /// `new File(File parent, String child)`
    pub fn with_parent(parent: &JFile, child: &str) -> JFile {
        let path = if parent.path.is_empty() {
            resolve(default_parent(), &normalize(child))
        } else {
            resolve(&parent.path, &normalize(child))
        };
        let prefix_length = prefix_length(&path);
        JFile { path, prefix_length }
    }

    /// `new File(String parent, String child)` (`parent` may be null).
    pub fn with_parent_str(parent: Option<&str>, child: &str) -> JFile {
        match parent {
            None => JFile::new(child),
            Some("") => {
                let path = resolve(default_parent(), &normalize(child));
                let prefix_length = prefix_length(&path);
                JFile { path, prefix_length }
            }
            Some(p) => {
                let path = resolve(&normalize(p), &normalize(child));
                let prefix_length = prefix_length(&path);
                JFile { path, prefix_length }
            }
        }
    }

    /// `getPath()`
    pub fn get_path(&self) -> &str {
        &self.path
    }

    /// `getName()`
    pub fn get_name(&self) -> &str {
        match self.path.rfind(SEPARATOR_CHAR) {
            Some(index) if index >= self.prefix_length => &self.path[index + 1..],
            _ => &self.path[self.prefix_length..],
        }
    }

    /// `getParent()`
    pub fn get_parent(&self) -> Option<String> {
        match self.path.rfind(SEPARATOR_CHAR) {
            Some(index) if index >= self.prefix_length => Some(self.path[..index].to_string()),
            _ => {
                if self.prefix_length > 0 && self.path.len() > self.prefix_length {
                    Some(self.path[..self.prefix_length].to_string())
                } else {
                    None
                }
            }
        }
    }

    /// `getParentFile()`
    pub fn get_parent_file(&self) -> Option<JFile> {
        self.get_parent().map(|p| JFile::new(&p))
    }

    /// `isAbsolute()`
    pub fn is_absolute(&self) -> bool {
        if cfg!(windows) {
            self.prefix_length == 3 || (self.prefix_length == 2 && self.path.starts_with("\\\\"))
        } else {
            self.prefix_length == 1
        }
    }

    /// `getAbsolutePath()`: resolved against the `user.dir` property.
    /// `getCanonicalPath()`: the absolute path with symbolic links and `.`/`..` resolved (`IOException` as `Err`).
    pub fn get_canonical_path(&self) -> std::io::Result<String> {
        let abs = self.get_absolute_path();
        match std::fs::canonicalize(&abs) {
            Ok(p) => Ok(p.to_string_lossy().into_owned()),
            // Java also canonicalizes paths that do not exist yet
            Err(_) if !std::path::Path::new(&abs).exists() => Ok(abs),
            Err(e) => Err(e),
        }
    }

    pub fn get_absolute_path(&self) -> String {
        if self.is_absolute() {
            return self.path.clone();
        }
        let user_dir = system::get_property("user.dir").unwrap_or_else(|| {
            std::env::current_dir().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default()
        });
        resolve(&user_dir, &self.path)
    }

    /// `getAbsoluteFile()`
    pub fn get_absolute_file(&self) -> JFile {
        JFile::new(&self.get_absolute_path())
    }

    /// Path used for OS calls: relative paths resolve against `user.dir`, like Java.
    pub fn to_path_buf(&self) -> PathBuf {
        PathBuf::from(self.get_absolute_path())
    }

    /// `exists()`
    pub fn exists(&self) -> bool {
        fs::metadata(self.to_path_buf()).is_ok()
    }

    /// `isDirectory()`
    pub fn is_directory(&self) -> bool {
        fs::metadata(self.to_path_buf()).map(|m| m.is_dir()).unwrap_or(false)
    }

    /// `isFile()`
    pub fn is_file(&self) -> bool {
        fs::metadata(self.to_path_buf()).map(|m| m.is_file()).unwrap_or(false)
    }

    /// `length()`: 0 if the file does not exist.
    pub fn length(&self) -> i64 {
        fs::metadata(self.to_path_buf()).map(|m| m.len() as i64).unwrap_or(0)
    }

    /// `lastModified()`: milliseconds since the epoch, 0 if the file does not exist.
    pub fn last_modified(&self) -> i64 {
        fs::metadata(self.to_path_buf())
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    /// `list()`: names in directory order (`readdir`, as the JDK), `None` if not a directory.
    pub fn list(&self) -> Option<Vec<String>> {
        let rd = fs::read_dir(self.to_path_buf()).ok()?;
        let mut out = Vec::new();
        for e in rd.flatten() {
            out.push(e.file_name().to_string_lossy().into_owned());
        }
        Some(out)
    }

    /// `listFiles()`
    pub fn list_files(&self) -> Option<Vec<JFile>> {
        self.list().map(|names| names.iter().map(|n| JFile::with_parent(self, n)).collect())
    }

    /// `delete()`: a file or an empty directory.
    pub fn delete(&self) -> bool {
        let p = self.to_path_buf();
        match fs::symlink_metadata(&p) {
            Ok(m) if m.is_dir() => fs::remove_dir(&p).is_ok(),
            Ok(_) => fs::remove_file(&p).is_ok(),
            Err(_) => false,
        }
    }

    /// `mkdir()`
    pub fn mkdir(&self) -> bool {
        fs::create_dir(self.to_path_buf()).is_ok()
    }

    /// `mkdirs()`: false if the directory already exists, like Java.
    pub fn mkdirs(&self) -> bool {
        if self.exists() {
            return false;
        }
        if self.mkdir() {
            return true;
        }
        let canon = self.get_absolute_file();
        match canon.get_parent_file() {
            Some(parent) => (parent.mkdirs() || parent.exists()) && canon.mkdir(),
            None => false,
        }
    }

    /// `renameTo(File dest)`
    pub fn rename_to(&self, dest: &JFile) -> bool {
        fs::rename(self.to_path_buf(), dest.to_path_buf()).is_ok()
    }

    /// `compareTo(File)`: lexicographic path comparison (`String.compareTo` on Unix).
    pub fn compare_to(&self, other: &JFile) -> i32 {
        let a = self.path.encode_utf16();
        let mut b = other.path.encode_utf16();
        for ca in a {
            match b.next() {
                Some(cb) if ca != cb => return ca as i32 - cb as i32,
                Some(_) => {}
                None => return 1,
            }
        }
        if b.next().is_some() { -1 } else { 0 }
    }

    /// `File.createTempFile(prefix, suffix)` in `java.io.tmpdir` (suffix `null` means `.tmp`).
    pub fn create_temp_file(prefix: &str, suffix: Option<&str>) -> std::io::Result<JFile> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        if prefix.chars().count() < 3 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Prefix string too short"));
        }
        let tmpdir = system::get_property("java.io.tmpdir").unwrap_or_else(|| std::env::temp_dir().to_string_lossy().into_owned());
        let suffix = suffix.unwrap_or(".tmp");
        loop {
            let n = (crate::rt::java::nano_time() as u64)
                .wrapping_mul(6364136223846793005)
                .wrapping_add(COUNTER.fetch_add(1, AtomicOrdering::Relaxed).wrapping_mul(1442695040888963407))
                ^ std::process::id() as u64;
            let f = JFile::with_parent_str(Some(&tmpdir), &format!("{prefix}{n}{suffix}"));
            match fs::OpenOptions::new().write(true).create_new(true).open(f.to_path_buf()) {
                Ok(_) => return Ok(f),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }

    /// `File.listRoots()`
    pub fn list_roots() -> Vec<JFile> {
        if cfg!(windows) {
            (b'A'..=b'Z').map(|c| JFile::new(&format!("{}:\\", c as char))).filter(|f| f.exists()).collect()
        } else {
            vec![JFile::new("/")]
        }
    }
}

impl std::fmt::Display for JFile {
    /// `toString()`: the path.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.path)
    }
}

impl PartialOrd for JFile {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for JFile {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compare_to(other).cmp(&0)
    }
}

static CLASSPATH: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

/// Registers a directory standing for a classpath root (searched in registration order).
pub fn add_classpath_root(dir: impl Into<PathBuf>) {
    CLASSPATH.write().unwrap().push(dir.into());
}

/// Registers where a launcher finds the game's `assets` and `resources`: the `MINDUSTRY_ASSETS`/`MINDUSTRY_RESOURCES`
/// directories if set, else the `assets`/`resources` folders next to the executable, else (when given) the development
/// directories (`dev`, the source tree the binary was built from). Returns whether any directory was registered.
pub fn register_default_roots(dev: Option<(&str, &str)>) -> bool {
    let mut found = false;
    for (var, name, dev_dir) in [("MINDUSTRY_ASSETS", "assets", dev.map(|d| d.0)), ("MINDUSTRY_RESOURCES", "resources", dev.map(|d| d.1))] {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Ok(v) = std::env::var(var) {
            candidates.push(PathBuf::from(v));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(name));
            }
        }
        if let Some(d) = dev_dir {
            candidates.push(PathBuf::from(d));
        }
        if let Some(dir) = candidates.into_iter().find(|c| c.is_dir()) {
            add_classpath_root(dir);
            found = true;
        }
    }
    found
}

/// Removes every classpath root.
pub fn clear_classpath_roots() {
    CLASSPATH.write().unwrap().clear();
}

/// Resources compiled into the executable (the `embed-assets` feature of the launchers): a read-only table of files.
pub trait EmbeddedResources: Send + Sync {
    /// The bytes of the resource at `path` (relative to the classpath root, `/` separators), if embedded.
    fn get(&self, path: &str) -> Option<&'static [u8]>;
}

static EMBEDDED: RwLock<Vec<&'static dyn EmbeddedResources>> = RwLock::new(Vec::new());

/// Registers a table of embedded resources; it is searched after the classpath directories.
pub fn add_embedded_resources(resources: &'static dyn EmbeddedResources) {
    EMBEDDED.write().unwrap().push(resources);
}

/// The bytes of an embedded resource (`Class.getResourceAsStream` of a jar), if any.
pub fn get_embedded_resource(path: &str) -> Option<&'static [u8]> {
    let rel = path.trim_start_matches('/');
    EMBEDDED.read().unwrap().iter().find_map(|e| e.get(rel))
}

/// `Class.getResource("/" + path)`: the file standing for the resource, if any.
pub fn get_resource(path: &str) -> Option<PathBuf> {
    let rel = path.trim_start_matches('/');
    CLASSPATH.read().unwrap().iter().map(|root| root.join(rel)).find(|p| p.exists())
}

/// `Class.getResourceAsStream("/" + path)`
pub fn get_resource_as_stream(path: &str) -> Option<fs::File> {
    get_resource(path).and_then(|p| fs::File::open(p).ok())
}

/// Whether the resource exists, on a classpath directory or embedded.
pub fn resource_exists(path: &str) -> bool {
    get_resource(path).is_some() || get_embedded_resource(path).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(windows))]
    #[test]
    fn unix_rules() {
        assert_eq!(JFile::new("a//b/").get_path(), "a/b");
        assert_eq!(JFile::new("/").get_name(), "");
        assert_eq!(JFile::new("/").get_parent(), None);
        assert_eq!(JFile::new("/a").get_parent().as_deref(), Some("/"));
        assert_eq!(JFile::new("a").get_parent(), None);
        assert_eq!(JFile::with_parent(&JFile::new(""), "x").get_path(), "/x");
        assert_eq!(JFile::with_parent(&JFile::new("/"), "x").get_path(), "/x");
        assert_eq!(JFile::with_parent(&JFile::new("a"), "").get_path(), "a");
        assert_eq!(JFile::with_parent_str(None, "x/").get_path(), "x");
    }
}
