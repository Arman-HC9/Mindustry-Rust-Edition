// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save10.java

use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_version::SaveVersionT;

/// Removes short entity chunks, switching to 4 byte lengths for all chunks.
/// `Save10`
pub struct Save10;

impl SaveFileReaderT for Save10 {}

impl SaveVersionT for Save10 {
    fn version(&self) -> i32 {
        10
    }
}
