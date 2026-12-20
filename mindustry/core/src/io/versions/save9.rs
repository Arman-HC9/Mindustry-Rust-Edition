// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save9.java

use std::io;

use arc_core::rt::jio::DataInput;

use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::io::versions::short_chunk_save_version::ShortChunkSaveVersion;

/// `Save9`
pub struct Save9;

impl SaveFileReaderT for Save9 {}

impl SaveVersionT for Save9 {
    fn version(&self) -> i32 {
        9
    }

    fn read_world_entities(&self, stream: &mut dyn DataInput, mapping: &[Option<crate::gen_::entity_mapping::EntityProv>], state: &mut SaveReadState) -> io::Result<()> {
        ShortChunkSaveVersion::read_world_entities(self, stream, mapping, state)
    }

    fn read_map(&self, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
        ShortChunkSaveVersion::read_map(self, stream, state)
    }
}
