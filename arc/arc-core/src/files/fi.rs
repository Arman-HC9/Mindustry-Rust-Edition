// port of: Arc-160.8/arc-core/src/arc/files/Fi.java

//! Represents a file or directory on the filesystem, classpath, Android SD card, or Android assets directory. FileHandles are
//! created via a [`Files`](crate::files_class::Files) instance.
//!
//! Because some of the file types are backed by composite files and may be compressed (for example, if they are in an Android .apk
//! or are found via the classpath), the methods for extracting a `path()` or `file()` may not be appropriate for all
//! types. Use the Reader or Stream methods here to hide these dependencies from your platform independent code.
//!
//! Port notes:
//! - `Fi` is a cheap-to-clone value (`java.io.File` path + [`FileType`] + optional overrides). Java subclasses (`ZipFi`,
//!   `SdlFi`, the anonymous Windows root, ...) implement [`FiImpl`], whose methods default to the `Fi::base_*` versions
//!   (the Java `super` calls). Every overridable method of `Fi` dispatches through it.
//! - `Fi[]` → `Vec<Fi>`; `InputStream` → `Box<dyn Read + Send>`; `OutputStream` → `Box<dyn Write + Send>`;
//!   `Reader` → [`BufRead`] yielding UTF-8; `Writer` → [`FiWriter`] (encodes with the requested charset).
//! - The classpath is the list of directories registered with `rt::jfile::add_classpath_root`.
//! - `map()` reads the file into a heap [`ByteBuffer`] (native order); with `READ_WRITE`, changes to the buffer
//!   are not written back to the file (no memory mapping in the port).
//! - `parent()` may be null only for the root of a [`ZipFi`](super::zip_fi::ZipFi): [`Fi::parent_opt`] is the nullable
//!   virtual, [`Fi::parent`] unwraps it.
//! - Errors panic with `ArcRuntimeException: <Java message>` (the cause is not kept).

use std::fmt;
use std::fs;
use std::io::{self, BufRead, BufReader, BufWriter, Cursor, Read, Write};
use std::sync::Arc;

use sha2::{Digest, Sha256};

use crate::core::Core;
use crate::files_class::FileType;
use crate::rt::charset::Charset;
use crate::rt::java::{JavaHash, string_hash};
use crate::rt::jfile::{self, JFile};
use crate::rt::jio::{DataInputStream, DataOutputStream};
use crate::rt::nio::{ByteBuffer, ByteOrder};
use crate::rt::zip::{DeflaterOutputStream, InflaterInputStream};
use crate::struct_::seq::Seq;
use crate::util::io::reads::Reads;
use crate::util::io::streams::Streams;
use crate::util::io::writes::Writes;
use crate::util::os::OS;

/// `Streams.defaultBufferSize`
const DEFAULT_BUFFER_SIZE: usize = 8192;

/// `java.nio.channels.FileChannel.MapMode`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapMode {
    READ_ONLY,
    READ_WRITE,
    PRIVATE,
}

/// Overridable behavior of a [`Fi`] (the Java subclass methods). Every method defaults to the
/// `Fi::base_*` implementation; `fi` is the handle the call was made on (`this`).
pub trait FiImpl: Send + Sync {
    /// `this instanceof ZipFi`
    fn is_zip(&self) -> bool {
        false
    }
    fn path(&self, fi: &Fi) -> String {
        fi.base_path()
    }
    fn name(&self, fi: &Fi) -> String {
        fi.base_name()
    }
    fn file(&self, fi: &Fi) -> JFile {
        fi.base_file()
    }
    fn read(&self, fi: &Fi) -> Box<dyn Read + Send> {
        fi.base_read()
    }
    fn write(&self, fi: &Fi, append: bool) -> Box<dyn Write + Send> {
        fi.base_write(append)
    }
    fn map(&self, fi: &Fi, mode: MapMode) -> ByteBuffer {
        fi.base_map(mode)
    }
    fn list(&self, fi: &Fi) -> Vec<Fi> {
        fi.base_list()
    }
    fn list_file_filter(&self, fi: &Fi, filter: &dyn Fn(&JFile) -> bool) -> Vec<Fi> {
        fi.base_list_file_filter(filter)
    }
    fn list_filename_filter(&self, fi: &Fi, filter: &dyn Fn(&JFile, &str) -> bool) -> Vec<Fi> {
        fi.base_list_filename_filter(filter)
    }
    fn list_suffix(&self, fi: &Fi, suffix: &str) -> Vec<Fi> {
        fi.base_list_suffix(suffix)
    }
    fn is_directory(&self, fi: &Fi) -> bool {
        fi.base_is_directory()
    }
    fn child(&self, fi: &Fi, name: &str) -> Fi {
        fi.base_child(name)
    }
    fn sibling(&self, fi: &Fi, name: &str) -> Fi {
        fi.base_sibling(name)
    }
    fn parent(&self, fi: &Fi) -> Option<Fi> {
        Some(fi.base_parent())
    }
    fn mkdirs(&self, fi: &Fi) -> bool {
        fi.base_mkdirs()
    }
    fn exists(&self, fi: &Fi) -> bool {
        fi.base_exists()
    }
    fn delete(&self, fi: &Fi) -> bool {
        fi.base_delete()
    }
    fn delete_directory(&self, fi: &Fi) -> bool {
        fi.base_delete_directory()
    }
    fn empty_directory_tree(&self, fi: &Fi, preserve_tree: bool) {
        fi.base_empty_directory_tree(preserve_tree)
    }
    fn copy_to(&self, fi: &Fi, dest: &Fi) {
        fi.base_copy_to(dest)
    }
    fn move_to(&self, fi: &Fi, dest: &Fi) {
        fi.base_move_to(dest)
    }
    fn length(&self, fi: &Fi) -> i64 {
        fi.base_length()
    }
    fn last_modified(&self, fi: &Fi) -> i64 {
        fi.base_last_modified()
    }
    fn to_string(&self, fi: &Fi) -> String {
        fi.base_to_string()
    }
}

#[derive(Clone)]
pub struct Fi {
    /// `protected File file`
    pub file: JFile,
    /// `protected FileType type`
    pub type_: FileType,
    /// Subclass overrides; `None` is a plain `Fi`.
    pub imp: Option<Arc<dyn FiImpl>>,
}

impl Fi {
    /// `this instanceof ZipFi`
    pub fn is_zip(&self) -> bool {
        self.imp.as_ref().is_some_and(|i| i.is_zip())
    }
}

macro_rules! dispatch {
    ($self:ident . $m:ident ( $($a:expr),* ) else $base:ident) => {
        match &$self.imp {
            Some(i) => i.$m($self $(, $a)*),
            None => $self.$base($($a),*),
        }
    };
}

/// `String.equalsIgnoreCase`: same UTF-16 length, and each unit pair equal after upper- then lower-casing.
fn equals_ignore_case(a: &str, b: &str) -> bool {
    let (ua, ub): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
    if ua.len() != ub.len() {
        return false;
    }
    fn fold(c: u16, upper: bool) -> u16 {
        match char::from_u32(c as u32) {
            Some(ch) => {
                let mut it: Box<dyn Iterator<Item = char>> = if upper { Box::new(ch.to_uppercase()) } else { Box::new(ch.to_lowercase()) };
                match (it.next(), it.next()) {
                    (Some(m), None) if (m as u32) < 0x10000 => m as u16,
                    _ => c,
                }
            }
            None => c,
        }
    }
    ua.iter().zip(ub.iter()).all(|(&x, &y)| {
        x == y || {
            let (ux, uy) = (fold(x, true), fold(y, true));
            ux == uy || fold(ux, false) == fold(uy, false)
        }
    })
}

/// `String.substring(0, lastIndexOf('.'))` helpers.
fn rsplit_dot(s: &str) -> Option<usize> {
    s.rfind('.')
}

impl Fi {
    /// `new Fi(String fileName)`: an absolute handle. Use this for tools on the desktop that don't need any of the
    /// backends; cross-platform code should use the `Files` interface instead.
    pub fn new(file_name: &str) -> Fi {
        Fi { file: JFile::new(file_name), type_: FileType::absolute, imp: None }
    }

    /// `new Fi(File file)`: an absolute handle for the file.
    pub fn from_file(file: JFile) -> Fi {
        Fi { file, type_: FileType::absolute, imp: None }
    }

    /// `new Fi(String fileName, FileType type)`
    pub fn with_type(file_name: &str, type_: FileType) -> Fi {
        Fi { file: JFile::new(file_name), type_, imp: None }
    }

    /// `new Fi(File file, FileType type)`
    pub fn from_file_type(file: JFile, type_: FileType) -> Fi {
        Fi { file, type_, imp: None }
    }

    /// A subclass instance: `file`/`type` plus its overrides.
    pub fn with_impl(file: JFile, type_: FileType, imp: Arc<dyn FiImpl>) -> Fi {
        Fi { file, type_, imp: Some(imp) }
    }

    pub fn get(path: &str) -> Fi {
        Fi::new(path)
    }

    pub fn temp_file(prefix: &str) -> Fi {
        match JFile::create_temp_file(prefix, None) {
            Ok(f) => Fi::from_file(f),
            Err(_) => panic!("ArcRuntimeException: Unable to create temp file."),
        }
    }

    pub fn temp_directory(prefix: &str) -> Fi {
        let file = match JFile::create_temp_file(prefix, None) {
            Ok(f) => f,
            Err(_) => panic!("ArcRuntimeException: Unable to create temp file."),
        };
        if !file.delete() || !file.mkdir() {
            panic!("ArcRuntimeException: Unable to create temp file.");
        }
        Fi::from_file(file)
    }

    fn empty_directory_file(file: &JFile, preserve_tree: bool) {
        if file.exists() {
            if let Some(files) = file.list_files() {
                for value in files {
                    if !value.is_directory() {
                        value.delete();
                    } else if preserve_tree {
                        Self::empty_directory_file(&value, true);
                    } else {
                        Self::delete_directory_file(&value);
                    }
                }
            }
        }
    }

    fn delete_directory_file(file: &JFile) -> bool {
        Self::empty_directory_file(file, false);
        file.delete()
    }

    fn copy_file(source: &Fi, dest: &Fi) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dest.write_stream(source.read(), false)));
        if result.is_err() {
            panic!(
                "ArcRuntimeException: Error copying source file: {} ({})\nTo destination: {} ({})",
                source.file, source.type_, dest.file, dest.type_
            );
        }
    }

    fn copy_directory(source_dir: &Fi, dest_dir: &Fi) {
        dest_dir.mkdirs();
        let files = source_dir.list();
        for src_file in &files {
            let dest_file = dest_dir.child(&src_file.name());
            if src_file.is_directory() {
                Self::copy_directory(src_file, &dest_file);
            } else {
                Self::copy_file(src_file, &dest_file);
            }
        }
    }

    /// The path of the file as specified on construction. Backward slashes will be replaced by forward slashes.
    pub fn path(&self) -> String {
        dispatch!(self.path() else base_path)
    }

    pub fn base_path(&self) -> String {
        self.file.get_path().replace('\\', "/")
    }

    /// The absolute path to this file without backslashes.
    pub fn absolute_path(&self) -> String {
        self.file.get_absolute_path().replace('\\', "/")
    }

    /// The name of the file, without any parent paths.
    pub fn name(&self) -> String {
        dispatch!(self.name() else base_name)
    }

    pub fn base_name(&self) -> String {
        if self.file.get_name().is_empty() { self.file.get_path().to_string() } else { self.file.get_name().to_string() }
    }

    /// Whether this file's extension is equal to the specified string (ignoring case).
    pub fn ext_equals(&self, ext: &str) -> bool {
        equals_ignore_case(&self.extension(), ext)
    }

    /// Returns the file extension (without the dot) or an empty string if the file name doesn't contain a dot.
    pub fn extension(&self) -> String {
        let name = self.file.get_name();
        match rsplit_dot(name) {
            None => String::new(),
            Some(i) => name[i + 1..].to_string(),
        }
    }

    /// The name of the file, without parent paths or the extension.
    pub fn name_without_extension(&self) -> String {
        let name = self.file.get_name();
        match rsplit_dot(name) {
            None => name.to_string(),
            Some(i) => name[..i].to_string(),
        }
    }

    /// The path and filename without the extension, e.g. dir/dir2/file.png -> dir/dir2/file. backward slashes will be
    /// returned as forward slashes.
    pub fn path_without_extension(&self) -> String {
        let path = self.file.get_path().replace('\\', "/");
        match rsplit_dot(&path) {
            None => path,
            Some(i) => path[..i].to_string(),
        }
    }

    pub fn type_(&self) -> FileType {
        self.type_
    }

    /// Returns a `java.io.File` that represents this file handle. Note the returned file will only be usable for
    /// absolute and external file handles.
    pub fn file(&self) -> JFile {
        dispatch!(self.file() else base_file)
    }

    pub fn base_file(&self) -> JFile {
        if self.type_ == FileType::external {
            return JFile::with_parent_str(Some(&Core::files().get_external_storage_path()), self.file.get_path());
        }
        self.file.clone()
    }

    /// The sha256 hash of this file.
    pub fn sha256(&self) -> Vec<u8> {
        let mut digest = Sha256::new();
        let mut input = self.read();
        let mut buffer = [0u8; 8192];
        loop {
            match input.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => digest.update(&buffer[..n]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => panic!("ArcRuntimeException: java.io.IOException: {e}"),
            }
        }
        digest.finalize().to_vec()
    }

    fn resource_path(&self) -> String {
        format!("/{}", self.file.get_path().replace('\\', "/"))
    }

    /// Returns a stream for reading this file as bytes.
    /// Panics (ArcRuntimeException) if the file handle represents a directory, doesn't exist, or could not be read.
    pub fn read(&self) -> Box<dyn Read + Send> {
        dispatch!(self.read() else base_read)
    }

    pub fn base_read(&self) -> Box<dyn Read + Send> {
        if self.type_ == FileType::classpath
            || (self.type_ == FileType::internal && !self.file().exists())
            || (self.type_ == FileType::local && !self.file().exists())
        {
            return match jfile::get_resource_as_stream(&self.resource_path()) {
                Some(input) => Box::new(input),
                None => match jfile::get_embedded_resource(&self.resource_path()) {
                    Some(bytes) => Box::new(std::io::Cursor::new(bytes)),
                    None => panic!("ArcRuntimeException: File not found: {} ({})", self.file, self.type_),
                },
            };
        }
        let file = self.file();
        match fs::File::open(file.to_path_buf()) {
            Ok(f) if !file.is_directory() => Box::new(f),
            _ => {
                if file.is_directory() {
                    panic!("ArcRuntimeException: Cannot open a stream to a directory: {} ({})", self.file, self.type_);
                }
                panic!("ArcRuntimeException: Error reading file: {} ({})", self.file, self.type_);
            }
        }
    }

    /// `read(int bufferSize)`: a buffered stream for reading this file as bytes.
    pub fn read_buffered(&self, buffer_size: i32) -> BufReader<Box<dyn Read + Send>> {
        BufReader::with_capacity(buffer_size.max(1) as usize, self.read())
    }

    /// Returns a reader for reading this file as characters (UTF-8).
    pub fn reader(&self) -> Box<dyn BufRead + Send> {
        self.reader_charset("UTF-8")
    }

    /// `reader(String charset)`: the characters are re-encoded as UTF-8 for Rust consumers.
    pub fn reader_charset(&self, charset: &str) -> Box<dyn BufRead + Send> {
        let cs = match Charset::for_name(charset) {
            Ok(c) => c,
            Err(_) => panic!("ArcRuntimeException: Error reading file: {self}"),
        };
        if cs == Charset::Utf8 {
            return Box::new(BufReader::new(self.read()));
        }
        let mut bytes = Vec::new();
        if self.read().read_to_end(&mut bytes).is_err() {
            panic!("ArcRuntimeException: Error reading file: {self}");
        }
        Box::new(Cursor::new(cs.decode(&bytes).into_bytes()))
    }

    /// `reader(int bufferSize)`
    pub fn reader_buffered(&self, buffer_size: i32) -> Box<dyn BufRead + Send> {
        self.reader_buffered_charset(buffer_size, "UTF-8")
    }

    /// `reader(int bufferSize, String charset)`
    pub fn reader_buffered_charset(&self, buffer_size: i32, charset: &str) -> Box<dyn BufRead + Send> {
        let cs = match Charset::for_name(charset) {
            Ok(c) => c,
            Err(_) => panic!("ArcRuntimeException: Error reading file: {self}"),
        };
        if cs == Charset::Utf8 {
            return Box::new(BufReader::with_capacity(buffer_size.max(1) as usize, self.read()));
        }
        self.reader_charset(charset)
    }

    /// Reads the entire file into a string using UTF-8.
    pub fn read_string(&self) -> String {
        self.read_string_charset(Some("UTF-8"))
    }

    /// `readString(String charset)`: `None` uses the default charset (UTF-8).
    pub fn read_string_charset(&self, charset: Option<&str>) -> String {
        let cs = match charset {
            None => Charset::Utf8,
            Some(c) => match Charset::for_name(c) {
                Ok(c) => c,
                Err(_) => panic!("ArcRuntimeException: Error reading layout file: {self}"),
            },
        };
        let mut bytes = Vec::with_capacity(self.estimate_length() as usize);
        if self.read().read_to_end(&mut bytes).is_err() {
            panic!("ArcRuntimeException: Error reading layout file: {self}");
        }
        cs.decode(&bytes)
    }

    /// Reads the entire file into a byte array.
    pub fn read_bytes(&self) -> Vec<u8> {
        let mut input = self.read();
        match Streams::copy_bytes_estimated(&mut input, self.estimate_length()) {
            Ok(b) => b,
            Err(_) => panic!("ArcRuntimeException: Error reading file: {self}"),
        }
    }

    /// A new ByteArrayInputStream containing all the bytes in this file.
    pub fn read_byte_stream(&self) -> crate::rt::jio::ByteArrayInputStream {
        crate::rt::jio::ByteArrayInputStream::new(self.read_bytes())
    }

    fn estimate_length(&self) -> i32 {
        let length = self.length() as i32;
        if length != 0 { length } else { 512 }
    }

    /// `readBytes(byte[] bytes, int offset, int size)`: reads the file into the array, which must be big enough.
    /// Returns `position - offset`, like the Java code.
    pub fn read_bytes_into(&self, bytes: &mut [u8], offset: i32, size: i32) -> i32 {
        let mut input = self.read();
        let mut position = 0i32;
        loop {
            let start = (offset + position) as usize;
            let end = (offset + size) as usize;
            if start >= end {
                break;
            }
            match input.read(&mut bytes[start..end]) {
                Ok(0) => break,
                Ok(count) => position += count as i32,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => panic!("ArcRuntimeException: Error reading file: {self}"),
            }
        }
        position - offset
    }

    /// Reads this file into a buffer in READ_ONLY mode.
    pub fn map(&self) -> ByteBuffer {
        self.map_mode(MapMode::READ_ONLY)
    }

    /// `map(FileChannel.MapMode mode)`
    pub fn map_mode(&self, mode: MapMode) -> ByteBuffer {
        dispatch!(self.map(mode) else base_map)
    }

    pub fn base_map(&self, _mode: MapMode) -> ByteBuffer {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot map a classpath file: {self}");
        }
        match fs::read(self.file.to_path_buf()) {
            Ok(bytes) => {
                let mut map = ByteBuffer::wrap(bytes);
                map.set_order(ByteOrder::native_order());
                map
            }
            Err(_) => panic!("ArcRuntimeException: Error memory mapping file: {self} ({})", self.type_),
        }
    }

    /// `writes(boolean append)`
    pub fn writes_append(&self, append: bool) -> Writes<'static> {
        Writes::new(DataOutputStream::new(self.write_buffered(append, DEFAULT_BUFFER_SIZE as i32)))
    }

    pub fn writes(&self) -> Writes<'static> {
        self.writes_append(false)
    }

    pub fn reads(&self) -> Reads<'static> {
        Reads::new(DataInputStream::new(self.read_buffered(DEFAULT_BUFFER_SIZE as i32)))
    }

    pub fn writes_deflate(&self) -> Writes<'static> {
        Writes::new(DataOutputStream::new(DeflaterOutputStream::new(self.write_buffered(false, DEFAULT_BUFFER_SIZE as i32))))
    }

    pub fn reads_deflate(&self) -> Reads<'static> {
        Reads::new(DataInputStream::new(InflaterInputStream::new(self.read_buffered(DEFAULT_BUFFER_SIZE as i32))))
    }

    /// `write()`: overwrites the file.
    pub fn write(&self) -> Box<dyn Write + Send> {
        self.write_append(false)
    }

    /// `write(boolean append)`: a stream for writing to this file. Parent directories will be created if necessary.
    /// Panics if this handle is a directory, a classpath or internal file, or could not be written.
    pub fn write_append(&self, append: bool) -> Box<dyn Write + Send> {
        dispatch!(self.write(append) else base_write)
    }

    pub fn base_write(&self, append: bool) -> Box<dyn Write + Send> {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot write to a classpath file: {}", self.file);
        }
        if self.type_ == FileType::internal {
            panic!("ArcRuntimeException: Cannot write to an internal file: {}", self.file);
        }
        self.parent().mkdirs();
        match self.open_output(append) {
            Ok(f) => Box::new(f),
            Err(_) => {
                if self.file().is_directory() {
                    panic!("ArcRuntimeException: Cannot open a stream to a directory: {} ({})", self.file, self.type_);
                }
                panic!("ArcRuntimeException: Error writing file: {} ({})", self.file, self.type_);
            }
        }
    }

    /// `new FileOutputStream(file(), append)`
    fn open_output(&self, append: bool) -> io::Result<fs::File> {
        let mut options = fs::OpenOptions::new();
        options.create(true);
        if append {
            options.append(true);
        } else {
            options.write(true).truncate(true);
        }
        options.open(self.file().to_path_buf())
    }

    /// `write(boolean append, int bufferSize)`
    pub fn write_buffered(&self, append: bool, buffer_size: i32) -> BufWriter<Box<dyn Write + Send>> {
        BufWriter::with_capacity(buffer_size.max(1) as usize, self.write_append(append))
    }

    /// `write(InputStream input, boolean append)`: reads the remaining bytes from the stream and writes them to this
    /// file. Parent directories will be created if necessary.
    pub fn write_stream(&self, mut input: impl Read, append: bool) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut output = self.write_append(append);
            Streams::copy(&mut input, &mut output).and_then(|_| output.flush())
        }));
        if !matches!(result, Ok(Ok(()))) {
            panic!("ArcRuntimeException: Error stream writing to file: {} ({})", self.file, self.type_);
        }
    }

    /// `writer(boolean append)`: UTF-8.
    pub fn writer(&self, append: bool) -> FiWriter {
        self.writer_charset(append, Some("UTF-8"))
    }

    /// `writer(boolean append, String charset)`: `None` uses the default charset (UTF-8).
    pub fn writer_charset(&self, append: bool, charset: Option<&str>) -> FiWriter {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot write to a classpath file: {}", self.file);
        }
        if self.type_ == FileType::internal {
            panic!("ArcRuntimeException: Cannot write to an internal file: {}", self.file);
        }
        self.parent().mkdirs();
        let output = self.open_output(append);
        let cs = charset.map(Charset::for_name).unwrap_or(Ok(Charset::Utf8));
        match (output, cs) {
            (Ok(f), Ok(cs)) => FiWriter { out: BufWriter::new(Box::new(f)), charset: cs },
            _ => {
                if self.file().is_directory() {
                    panic!("ArcRuntimeException: Cannot open a stream to a directory: {} ({})", self.file, self.type_);
                }
                panic!("ArcRuntimeException: Error writing file: {} ({})", self.file, self.type_);
            }
        }
    }

    /// Writes a string without appending it.
    pub fn write_string(&self, string: &str) {
        self.write_string_append(string, false);
    }

    /// `writeString(String, boolean append)`: UTF-8.
    pub fn write_string_append(&self, string: &str, append: bool) {
        self.write_string_charset(string, append, Some("UTF-8"));
    }

    /// `writeString(String, boolean append, String charset)`
    pub fn write_string_charset(&self, string: &str, append: bool, charset: Option<&str>) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut writer = self.writer_charset(append, charset);
            writer.write_str(string).and_then(|_| writer.close())
        }));
        if !matches!(result, Ok(Ok(()))) {
            panic!("ArcRuntimeException: Error writing file: {} ({})", self.file, self.type_);
        }
    }

    pub fn write_bytes(&self, bytes: &[u8]) {
        self.write_bytes_append(bytes, false);
    }

    /// `writeBytes(byte[], boolean append)`. Parent directories will be created if necessary.
    pub fn write_bytes_append(&self, bytes: &[u8], append: bool) {
        let mut output = self.write_append(append);
        if output.write_all(bytes).and_then(|_| output.flush()).is_err() {
            panic!("ArcRuntimeException: Error writing file: {} ({})", self.file, self.type_);
        }
    }

    /// `writeBytes(byte[], int offset, int length, boolean append)`
    pub fn write_bytes_range(&self, bytes: &[u8], offset: i32, length: i32, append: bool) {
        self.write_bytes_append(&bytes[offset as usize..(offset + length) as usize], append);
    }

    /// Recursively iterates through all files in this directory. Directories are not handled.
    pub fn walk(&self, cons: &mut dyn FnMut(Fi)) {
        if self.is_directory() {
            for file in self.list() {
                file.walk(cons);
            }
        } else {
            cons(self.clone());
        }
    }

    /// `findAll(Boolf<Fi>)`: recursively iterates through all files in this directory and adds the matching ones to an
    /// array. Directories are not handled.
    pub fn find_all_by(&self, test: impl Fn(&Fi) -> bool) -> Seq<Fi> {
        let mut out = Seq::new();
        self.walk(&mut |f| {
            if test(&f) {
                out.add(f);
            }
        });
        out
    }

    /// Recursively iterates through all files in this directory and adds them to a newly allocated array.
    pub fn find_all(&self) -> Seq<Fi> {
        let mut out = Seq::new();
        self.walk(&mut |f| {
            out.add(f);
        });
        out
    }

    /// Equivalent to `list()`, but returns a Seq.
    pub fn seq(&self) -> Seq<Fi> {
        Seq::with(self.list())
    }

    /// Returns the paths to the children of this directory. Returns an empty list if this file handle represents a file and not a
    /// directory. On the desktop, an internal handle to a directory on the classpath will return a zero length array.
    /// Panics if this file is a classpath file.
    pub fn list(&self) -> Vec<Fi> {
        dispatch!(self.list() else base_list)
    }

    pub fn base_list(&self) -> Vec<Fi> {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot list a classpath directory: {}", self.file);
        }
        match self.file().list() {
            None => Vec::new(),
            Some(relative_paths) => relative_paths.iter().map(|p| self.child(p)).collect(),
        }
    }

    /// `list(FileFilter filter)`: children that satisfy the filter.
    pub fn list_file_filter(&self, filter: &dyn Fn(&JFile) -> bool) -> Vec<Fi> {
        dispatch!(self.list_file_filter(filter) else base_list_file_filter)
    }

    pub fn base_list_file_filter(&self, filter: &dyn Fn(&JFile) -> bool) -> Vec<Fi> {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot list a classpath directory: {}", self.file);
        }
        let Some(relative_paths) = self.file().list() else { return Vec::new() };
        let mut handles = Vec::with_capacity(relative_paths.len());
        for path in &relative_paths {
            let child = self.child(path);
            if !filter(&child.file()) {
                continue;
            }
            handles.push(child);
        }
        handles
    }

    /// `list(FilenameFilter filter)`: children whose (directory, name) satisfy the filter.
    pub fn list_filename_filter(&self, filter: &dyn Fn(&JFile, &str) -> bool) -> Vec<Fi> {
        dispatch!(self.list_filename_filter(filter) else base_list_filename_filter)
    }

    pub fn base_list_filename_filter(&self, filter: &dyn Fn(&JFile, &str) -> bool) -> Vec<Fi> {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot list a classpath directory: {}", self.file);
        }
        let file = self.file();
        let Some(relative_paths) = file.list() else { return Vec::new() };
        let mut handles = Vec::with_capacity(relative_paths.len());
        for path in &relative_paths {
            if !filter(&file, path) {
                continue;
            }
            handles.push(self.child(path));
        }
        handles
    }

    /// `list(String suffix)`: children whose name ends with the suffix.
    pub fn list_suffix(&self, suffix: &str) -> Vec<Fi> {
        dispatch!(self.list_suffix(suffix) else base_list_suffix)
    }

    pub fn base_list_suffix(&self, suffix: &str) -> Vec<Fi> {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot list a classpath directory: {}", self.file);
        }
        let Some(relative_paths) = self.file().list() else { return Vec::new() };
        let mut handles = Vec::with_capacity(relative_paths.len());
        for path in &relative_paths {
            if !path.ends_with(suffix) {
                continue;
            }
            handles.push(self.child(path));
        }
        handles
    }

    /// Returns true if this file is a directory. Always returns false for classpath files.
    pub fn is_directory(&self) -> bool {
        dispatch!(self.is_directory() else base_is_directory)
    }

    pub fn base_is_directory(&self) -> bool {
        if self.type_ == FileType::classpath {
            return false;
        }
        self.file().is_directory()
    }

    /// Returns a handle to the child with the specified name.
    pub fn child(&self, name: &str) -> Fi {
        dispatch!(self.child(name) else base_child)
    }

    pub fn base_child(&self, name: &str) -> Fi {
        if self.file.get_path().is_empty() {
            return Fi::from_file_type(JFile::new(name), self.type_);
        }
        Fi::from_file_type(JFile::with_parent(&self.file, name), self.type_)
    }

    /// Returns a handle to the sibling with the specified name. Panics if this file is the root.
    pub fn sibling(&self, name: &str) -> Fi {
        dispatch!(self.sibling(name) else base_sibling)
    }

    pub fn base_sibling(&self, name: &str) -> Fi {
        if self.file.get_path().is_empty() {
            panic!("ArcRuntimeException: Cannot get the sibling of the root.");
        }
        Fi::from_file_type(JFile::with_parent_str(self.file.get_parent().as_deref(), name), self.type_)
    }

    /// `parent()`, which is null only for the root of a zip file.
    pub fn parent_opt(&self) -> Option<Fi> {
        dispatch!(self.parent() else base_parent_opt)
    }

    fn base_parent_opt(&self) -> Option<Fi> {
        Some(self.base_parent())
    }

    /// `parent()`; panics like a `NullPointerException` use if there is no parent (zip root).
    pub fn parent(&self) -> Fi {
        self.parent_opt().unwrap_or_else(|| panic!("NullPointerException: {self} has no parent"))
    }

    pub fn base_parent(&self) -> Fi {
        let parent = match self.file.get_parent_file() {
            Some(p) => p,
            None => {
                if OS::get().is_windows {
                    let children = JFile::list_roots().into_iter().map(Fi::from_file).collect();
                    return Fi::with_impl(JFile::new(""), self.type_, Arc::new(WindowsRootFi { children }));
                } else if self.type_ == FileType::absolute {
                    JFile::new("/")
                } else {
                    JFile::new("")
                }
            }
        };
        Fi::from_file_type(parent, self.type_)
    }

    /// Panics if this file handle is a classpath or internal file.
    pub fn mkdirs(&self) -> bool {
        dispatch!(self.mkdirs() else base_mkdirs)
    }

    pub fn base_mkdirs(&self) -> bool {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot mkdirs with a classpath file: {}", self.file);
        }
        if self.type_ == FileType::internal {
            panic!("ArcRuntimeException: Cannot mkdirs with an internal file: {}", self.file);
        }
        self.file().mkdirs()
    }

    /// Returns true if the file exists.
    pub fn exists(&self) -> bool {
        dispatch!(self.exists() else base_exists)
    }

    pub fn base_exists(&self) -> bool {
        match self.type_ {
            FileType::internal => {
                if self.file().exists() {
                    return true;
                }
                jfile::resource_exists(&self.resource_path())
            }
            FileType::classpath => jfile::resource_exists(&self.resource_path()),
            _ => self.file().exists(),
        }
    }

    /// Deletes this file or empty directory and returns success. Will not delete a directory that has children.
    /// Panics if this file handle is a classpath or internal file.
    pub fn delete(&self) -> bool {
        dispatch!(self.delete() else base_delete)
    }

    pub fn base_delete(&self) -> bool {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot delete a classpath file: {}", self.file);
        }
        if self.type_ == FileType::internal {
            panic!("ArcRuntimeException: Cannot delete an internal file: {}", self.file);
        }
        self.file().delete()
    }

    /// Deletes this file or directory and all children, recursively.
    pub fn delete_directory(&self) -> bool {
        dispatch!(self.delete_directory() else base_delete_directory)
    }

    pub fn base_delete_directory(&self) -> bool {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot delete a classpath file: {}", self.file);
        }
        if self.type_ == FileType::internal {
            panic!("ArcRuntimeException: Cannot delete an internal file: {}", self.file);
        }
        Self::delete_directory_file(&self.file())
    }

    /// Deletes all children of this directory, recursively.
    pub fn empty_directory(&self) {
        self.empty_directory_tree(false);
    }

    /// `emptyDirectory(boolean preserveTree)`: deletes all children of this directory, recursively, optionally
    /// preserving the folder structure.
    pub fn empty_directory_tree(&self, preserve_tree: bool) {
        dispatch!(self.empty_directory_tree(preserve_tree) else base_empty_directory_tree)
    }

    pub fn base_empty_directory_tree(&self, preserve_tree: bool) {
        if self.type_ == FileType::classpath {
            panic!("ArcRuntimeException: Cannot delete a classpath file: {}", self.file);
        }
        if self.type_ == FileType::internal {
            panic!("ArcRuntimeException: Cannot delete an internal file: {}", self.file);
        }
        Self::empty_directory_file(&self.file(), preserve_tree);
    }

    /// Copies this file or directory to the specified file or directory. If this handle is a file, then 1) if the destination is a
    /// file, it is overwritten, or 2) if the destination is a directory, this file is copied into it, or 3) if the destination
    /// doesn't exist, `mkdirs()` is called on the destination's parent and this file is copied into it with a new name. If
    /// this handle is a directory, then 1) if the destination is a file, ArcRuntimeException is thrown, or 2) if the destination is
    /// a directory, this directory is copied into it recursively, overwriting existing files, or 3) if the destination doesn't
    /// exist, `mkdirs()` is called on the destination and this directory is copied into it recursively.
    pub fn copy_to(&self, dest: &Fi) {
        dispatch!(self.copy_to(dest) else base_copy_to)
    }

    pub fn base_copy_to(&self, dest: &Fi) {
        if !self.is_directory() {
            if dest.is_directory() {
                Self::copy_file(self, &dest.child(&self.name()));
            } else {
                Self::copy_file(self, dest);
            }
            return;
        }
        if dest.exists() {
            if !dest.is_directory() {
                panic!("ArcRuntimeException: Destination exists but is not a directory: {dest}");
            }
        } else {
            dest.mkdirs();
            if !dest.is_directory() {
                panic!("ArcRuntimeException: Destination directory cannot be created: {dest}");
            }
        }
        Self::copy_directory(self, &dest.child(&self.name()));
    }

    /// Copies the contents of this folder into another folder. Unlike copyTo, this only copies the *contents*, not this folder itself.
    pub fn copy_files_to(&self, dest: &Fi) {
        if !self.is_directory() {
            panic!("ArcRuntimeException: Source folder must be a directory: {self}");
        }
        if dest.exists() && !dest.is_directory() {
            panic!("ArcRuntimeException: Destination folder must be a directory: {dest}");
        }
        dest.mkdirs();
        Self::copy_directory(self, dest);
    }

    /// Moves this file to the specified file, overwriting the file if it already exists.
    /// Panics if the source or destination file handle is a classpath or internal file.
    pub fn move_to(&self, dest: &Fi) {
        dispatch!(self.move_to(dest) else base_move_to)
    }

    pub fn base_move_to(&self, dest: &Fi) {
        match self.type_ {
            FileType::classpath => panic!("ArcRuntimeException: Cannot move a classpath file: {}", self.file),
            FileType::internal => panic!("ArcRuntimeException: Cannot move an internal file: {}", self.file),
            FileType::absolute | FileType::external => {
                // Try rename for efficiency and to change case on case-insensitive file systems.
                if self.file().rename_to(&dest.file()) {
                    return;
                }
            }
            FileType::local => {}
        }
        self.copy_to(dest);
        self.delete();
        if self.exists() && self.is_directory() {
            self.delete_directory();
        }
    }

    /// Returns the length in bytes of this file, or 0 if this file is a directory, does not exist, or the size cannot otherwise be
    /// determined.
    /// `writePng(Pixmap pixmap)`
    pub fn write_png(&self, pixmap: &crate::graphics::pixmap::Pixmap) {
        crate::graphics::pixmap_io::PixmapIO::write_png(self, pixmap);
    }

    pub fn length(&self) -> i64 {
        dispatch!(self.length() else base_length)
    }

    pub fn base_length(&self) -> i64 {
        if self.type_ == FileType::classpath || (self.type_ == FileType::internal && !self.file.exists()) {
            // read().available(): the whole resource for a file stream
            return match jfile::get_resource(&self.resource_path()) {
                Some(p) => fs::metadata(p).map(|m| m.len().min(i32::MAX as u64) as i64).unwrap_or(0),
                None => match jfile::get_embedded_resource(&self.resource_path()) {
                    Some(bytes) => bytes.len().min(i32::MAX as usize) as i64,
                    None => panic!("ArcRuntimeException: File not found: {} ({})", self.file, self.type_),
                },
            };
        }
        self.file().length()
    }

    /// Returns the last modified time in milliseconds for this file. Zero is returned if the file doesn't exist.
    pub fn last_modified(&self) -> i64 {
        dispatch!(self.last_modified() else base_last_modified)
    }

    pub fn base_last_modified(&self) -> i64 {
        self.file().last_modified()
    }

    /// `compareTo(Fi)`
    pub fn compare_to(&self, fi: &Fi) -> i32 {
        self.file.compare_to(&fi.file)
    }

    pub fn base_to_string(&self) -> String {
        self.file.get_path().replace('\\', "/")
    }
}

impl PartialEq for Fi {
    /// `equals`: same type and same `path()`.
    fn eq(&self, other: &Fi) -> bool {
        self.type_ == other.type_ && self.path() == other.path()
    }
}

impl Eq for Fi {}

impl JavaHash for Fi {
    /// `hashCode()`. Java hashes the enum by identity (varies between runs); the ordinal stands in for it.
    fn java_hash(&self) -> i32 {
        let mut hash = 1i32;
        hash = hash.wrapping_mul(37).wrapping_add(self.type_.ordinal());
        hash = hash.wrapping_mul(67).wrapping_add(string_hash(&self.path()));
        hash
    }
}

impl std::hash::Hash for Fi {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.type_.hash(state);
        self.path().hash(state);
    }
}

impl PartialOrd for Fi {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.compare_to(other).cmp(&0))
    }
}

impl fmt::Display for Fi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = dispatch!(self.to_string() else base_to_string);
        f.write_str(&s)
    }
}

impl fmt::Debug for Fi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Fi({self}, {})", self.type_)
    }
}

/// `java.io.Writer` returned by `Fi.writer`: encodes strings with the requested charset.
pub struct FiWriter {
    out: BufWriter<Box<dyn Write + Send>>,
    charset: Charset,
}

impl FiWriter {
    /// `write(String)`
    pub fn write_str(&mut self, s: &str) -> io::Result<()> {
        let bytes = self.charset.encode(s);
        self.out.write_all(&bytes)
    }

    /// `flush()`
    pub fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }

    /// `close()`: flushes; the file is closed when dropped.
    pub fn close(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

impl fmt::Write for FiWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        FiWriter::write_str(self, s).map_err(|_| fmt::Error)
    }
}

/// The anonymous `Fi` subclass returned by `parent()` for a root on Windows: lists the drive roots.
struct WindowsRootFi {
    children: Vec<Fi>,
}

impl FiImpl for WindowsRootFi {
    fn parent(&self, fi: &Fi) -> Option<Fi> {
        Some(fi.clone())
    }

    fn is_directory(&self, _fi: &Fi) -> bool {
        true
    }

    fn exists(&self, _fi: &Fi) -> bool {
        true
    }

    fn child(&self, _fi: &Fi, name: &str) -> Fi {
        Fi::new(name)
    }

    fn list(&self, _fi: &Fi) -> Vec<Fi> {
        self.children.clone()
    }

    fn list_file_filter(&self, _fi: &Fi, filter: &dyn Fn(&JFile) -> bool) -> Vec<Fi> {
        self.children.iter().filter(|f| filter(&f.file)).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        let f = Fi::new("dir/dir2/file.tar.png");
        assert_eq!(f.name(), "file.tar.png");
        assert_eq!(f.extension(), "png");
        assert_eq!(f.name_without_extension(), "file.tar");
        assert_eq!(f.path_without_extension(), "dir/dir2/file.tar");
        assert_eq!(f.parent().path(), "dir/dir2");
        assert_eq!(Fi::new("a").parent().path(), "/");
        assert_eq!(Fi::with_type("a", FileType::local).parent().path(), "");
        assert_eq!(Fi::with_type("", FileType::local).child("x").path(), "x");
    }
}
