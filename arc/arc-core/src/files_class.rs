// port of: Arc-160.8/arc-core/src/arc/Files.java

//! Provides standard access to the filesystem, classpath, Android SD card, and Android assets directory.
//!
//! Port notes: `Core.files` is shared with worker threads (asset loading, settings backups), so
//! implementations are `Send + Sync` and the global is an `Arc` (see `Core::files()`).

use crate::files::fi::Fi;

/// Provides standard access to the filesystem, classpath, Android SD card, and Android assets directory.
pub trait Files: Send + Sync {
    /// Returns a handle representing a file or directory.
    /// `type_` determines how the path is resolved.
    fn get(&self, path: &str, type_: FileType) -> Fi;

    /// Convenience method that returns a [`FileType::classpath`] file handle.
    fn classpath(&self, path: &str) -> Fi {
        self.get(path, FileType::classpath)
    }

    /// Convenience method that returns a [`FileType::internal`] file handle.
    fn internal(&self, path: &str) -> Fi {
        self.get(path, FileType::internal)
    }

    /// Convenience method that returns a [`FileType::external`] file handle.
    fn external(&self, path: &str) -> Fi {
        self.get(path, FileType::external)
    }

    /// Convenience method that returns a [`FileType::absolute`] file handle.
    fn absolute(&self, path: &str) -> Fi {
        self.get(path, FileType::absolute)
    }

    /// Convenience method that returns a [`FileType::local`] file handle.
    fn local(&self, path: &str) -> Fi {
        self.get(path, FileType::local)
    }

    /// Convenience method that returns a cache file handle.
    fn cache(&self, path: &str) -> Fi {
        self.get(&self.get_cache_path(), FileType::absolute).child(path)
    }

    /// Absolute path to cache directory.
    fn get_cache_path(&self) -> String {
        self.local("cache").absolute_path()
    }

    /// On IOS, the internal path to the assets directory. Not used on other platforms.
    fn get_internal_storage_path(&self) -> String {
        String::new()
    }

    /// The external storage path directory. This is the SD card on Android and the home directory of the current user on
    /// the desktop.
    fn get_external_storage_path(&self) -> String;

    /// True if the external storage is ready for file IO. Eg, on Android, the SD card is not available when mounted for use
    /// with a PC.
    fn is_external_storage_available(&self) -> bool;

    /// The local storage path directory. This is the private files directory on Android and the directory of the jar on the
    /// desktop.
    fn get_local_storage_path(&self) -> String;

    /// True if the local storage is ready for file IO.
    fn is_local_storage_available(&self) -> bool;
}

crate::java_enum! {
    /// Indicates how to resolve a path to a file.
    pub enum FileType {
        /// Path relative to the root of the classpath. Classpath files are always readonly. Note that classpath files are not
        /// compatible with some functionality on Android, such as `Audio.newSound(Fi)` and `Audio.newMusic(Fi)`.
        classpath,
        /// Path relative to the asset directory on Android and to the application's root directory on the desktop. On the desktop,
        /// if the file is not found, then the classpath is checked. This enables files to be found when using JWS or applets.
        /// Internal files are always readonly.
        internal,
        /// Path relative to the root of the SD card on Android and to the home directory of the current user on the desktop.
        external,
        /// Path that is a fully qualified, absolute filesystem path. To ensure portability across platforms use absolute files only
        /// when absolutely (heh) necessary.
        absolute,
        /// Path relative to the private files directory on Android and to the application's root directory on the desktop.
        local,
    }
}
