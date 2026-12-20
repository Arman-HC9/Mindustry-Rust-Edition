// port of: Arc-160.8/arc-core/src/arc/mock/MockFiles.java

//! Plain filesystem access: external paths are relative to the user's home, local paths to the working directory.

use crate::files::fi::Fi;
use crate::files_class::{FileType, Files};
use crate::rt::jfile::{JFile, SEPARATOR};
use crate::util::os::OS;

#[derive(Default)]
pub struct MockFiles;

impl MockFiles {
    pub fn new() -> Self {
        MockFiles
    }
}

impl Files for MockFiles {
    fn get(&self, file_name: &str, type_: FileType) -> Fi {
        Fi::with_type(file_name, type_)
    }

    fn get_external_storage_path(&self) -> String {
        format!("{}{}", OS::get().user_home.as_deref().unwrap_or("null"), SEPARATOR)
    }

    fn is_external_storage_available(&self) -> bool {
        true
    }

    fn get_local_storage_path(&self) -> String {
        format!("{}{}", JFile::new("").get_absolute_path(), SEPARATOR)
    }

    fn is_local_storage_available(&self) -> bool {
        true
    }
}
