// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/SdlFiles.java

//! Files of the SDL backend: external paths are under the user's home, local paths under the working directory.

use std::sync::{Arc, LazyLock};

use arc_core::files::fi::{Fi, FiImpl};
use arc_core::files_class::{FileType, Files};
use arc_core::rt::jfile::{JFile, SEPARATOR};
use arc_core::util::os::OS;

/// `SdlFiles.externalPath`
pub static EXTERNAL_PATH: LazyLock<String> = LazyLock::new(|| format!("{}{}", OS::get().user_home.as_deref().unwrap_or("null"), SEPARATOR));
/// `SdlFiles.localPath`
pub static LOCAL_PATH: LazyLock<String> = LazyLock::new(|| format!("{}{}", JFile::new("").get_absolute_path(), SEPARATOR));

#[derive(Default)]
pub struct SdlFiles;

impl SdlFiles {
    pub fn new() -> Self {
        SdlFiles
    }
}

impl Files for SdlFiles {
    fn get(&self, file_name: &str, type_: FileType) -> Fi {
        SdlFi::new(file_name, type_)
    }

    fn get_external_storage_path(&self) -> String {
        EXTERNAL_PATH.clone()
    }

    fn is_external_storage_available(&self) -> bool {
        true
    }

    fn get_local_storage_path(&self) -> String {
        LOCAL_PATH.clone()
    }

    fn is_local_storage_available(&self) -> bool {
        true
    }
}

/// `SdlFiles.SdlFi`: resolves external and local paths against the storage roots.
pub struct SdlFi;

impl SdlFi {
    /// `new SdlFi(String fileName, FileType type)`
    #[allow(clippy::new_ret_no_self)]
    pub fn new(file_name: &str, type_: FileType) -> Fi {
        Fi::with_impl(JFile::new(file_name), type_, Arc::new(SdlFi))
    }

    /// `new SdlFi(File file, FileType type)`
    pub fn from_file(file: JFile, type_: FileType) -> Fi {
        Fi::with_impl(file, type_, Arc::new(SdlFi))
    }
}

impl FiImpl for SdlFi {
    fn child(&self, fi: &Fi, name: &str) -> Fi {
        if fi.file.get_path().is_empty() {
            return SdlFi::from_file(JFile::new(name), fi.type_);
        }
        SdlFi::from_file(JFile::with_parent(&fi.file, name), fi.type_)
    }

    fn sibling(&self, fi: &Fi, name: &str) -> Fi {
        if fi.file.get_path().is_empty() {
            panic!("ArcRuntimeException: Cannot get the sibling of the root.");
        }
        SdlFi::from_file(JFile::with_parent_str(fi.file.get_parent().as_deref(), name), fi.type_)
    }

    fn file(&self, fi: &Fi) -> JFile {
        if fi.type_ == FileType::external {
            return JFile::with_parent_str(Some(&EXTERNAL_PATH), fi.file.get_path());
        }
        if fi.type_ == FileType::local {
            return JFile::with_parent_str(Some(&LOCAL_PATH), fi.file.get_path());
        }
        fi.file.clone()
    }
}
