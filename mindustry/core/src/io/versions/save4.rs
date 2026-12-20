// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save4.java

use std::io;

use arc_core::rt::jio::DataInput;

use crate::io::save_version::SaveVersionT;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::versions::legacy_region_save_version::LegacyRegionSaveVersion;
use crate::io::versions::legacy_save_version::LegacySaveVersion;
use crate::io::versions::legacy_save_version2::LegacySaveVersion2;
use crate::io::versions::short_chunk_save_version::ShortChunkSaveVersion;

/// `Save4`
pub struct Save4;

impl SaveFileReaderT for Save4 {}

/// This version only reads entities, no entity ID mappings.
impl SaveVersionT for Save4 {
    fn version(&self) -> i32 {
        4
    }

    fn read(&self, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        LegacyRegionSaveVersion::read(self, stream, save_state)
    }

    fn read_world_entities(&self, stream: &mut dyn DataInput, mapping: &[Option<crate::gen_::entity_mapping::EntityProv>], state: &mut SaveReadState) -> io::Result<()> {
        LegacySaveVersion2::read_world_entities(self, stream, mapping, state)
    }

    fn read_map(&self, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
        ShortChunkSaveVersion::read_map(self, stream, state)
    }

    fn read_entities(&self, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
        self.read_team_blocks(stream)?;
        self.read_world_entities(stream, &crate::gen_::EntityMapping::id_map_copy(), state)
    }
}

#[allow(dead_code)]
fn _unused(_: LegacySaveVersion) {}
