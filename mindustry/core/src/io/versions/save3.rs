// port of: Mindustry-160.8/core/src/mindustry/io/versions/Save3.java

use std::io;

use arc_core::rt::jio::DataInput;

use crate::game::team::Team;
use crate::game::teams::BlockPlan;
use crate::io::save_file_reader::SaveFileReaderT;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::io::type_io::JObj;
use crate::io::versions::legacy_region_save_version::LegacyRegionSaveVersion;
use crate::io::versions::legacy_save_version::LegacySaveVersion;
use crate::io::versions::short_chunk_save_version::ShortChunkSaveVersion;
use crate::vars::Vars;

/// `Save3`
pub struct Save3;

impl SaveFileReaderT for Save3 {}

impl SaveVersionT for Save3 {
    fn version(&self) -> i32 {
        3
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
        let teamc = stream.read_int()?;
        for _ in 0..teamc {
            let team = Team::get(stream.read_int()?);
            let data = team.data();
            let blocks = stream.read_int()?;
            for _ in 0..blocks {
                let (x, y, rot, bid) = (stream.read_short()?, stream.read_short()?, stream.read_short()?, stream.read_short()?);
                let config = stream.read_int()?;
                if let Some(block) = Vars::content().block_by_id(bid as i32) {
                    data.plans.borrow_mut().push_back(BlockPlan::new(x as i32, y as i32, rot, block, Some(JObj::Int(config))));
                }
            }
        }

        LegacySaveVersion::read_legacy_entities(self, stream)
    }
}
