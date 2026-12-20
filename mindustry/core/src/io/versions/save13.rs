// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save13.java

use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_version::SaveVersionT;

/// New asset-based data patch system.
/// `Save13`
pub struct Save13;

impl SaveFileReaderT for Save13 {}

impl SaveVersionT for Save13 {
    fn version(&self) -> i32 {
        13
    }
}
