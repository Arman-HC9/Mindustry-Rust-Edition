// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save2.java

use std::io;

use arc_core::rt::jio::DataInput;
use arc_core::rt::jio::DataOutput;

use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_options::SaveOptions;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::io::versions::legacy_region_save_version::LegacyRegionSaveVersion;
use crate::io::versions::legacy_save_version::LegacySaveVersion;
use crate::io::versions::short_chunk_save_version::ShortChunkSaveVersion;

/// `Save2`
pub struct Save2;

impl SaveFileReaderT for Save2 {}

impl SaveVersionT for Save2 {
    fn version(&self) -> i32 {
        2
    }

    fn read(&self, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        LegacyRegionSaveVersion::read(self, stream, save_state)
    }

    fn read_world_entities(&self, stream: &mut dyn DataInput, mapping: &[Option<crate::gen_::entity_mapping::EntityProv>], state: &mut SaveReadState) -> io::Result<()> {
        ShortChunkSaveVersion::read_world_entities(self, stream, mapping, state)
    }

    fn read_map(&self, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
        LegacySaveVersion::read_map(self, stream, state)
    }

    fn read_entities(&self, stream: &mut dyn DataInput, _state: &mut SaveReadState) -> io::Result<()> {
        LegacySaveVersion::read_legacy_entities(self, stream)
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn DataOutput, _: &SaveOptions) {}
