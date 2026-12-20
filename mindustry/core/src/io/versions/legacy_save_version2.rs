// port of: Mindustry-160.8/core/src/mindustry/io/versions/LegacySaveVersion2.java

use std::io;

use arc_core::rt::jio::DataInput;

use crate::gen_::entity_mapping::EntityProv;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;

/// `LegacySaveVersion2` (this version did not read/write entity IDs to the save): its `readWorldEntities`
pub struct LegacySaveVersion2;

impl LegacySaveVersion2 {
    /// `readWorldEntities(DataInput stream, Prov[] mapping, SaveReadState state)`
    pub fn read_world_entities(this: &dyn SaveVersionT, stream: &mut dyn DataInput, mapping: &[Option<EntityProv>], _state: &mut SaveReadState) -> io::Result<()> {
        let amount = stream.read_int()?;
        for _ in 0..amount {
            this.read_legacy_short_chunk(stream, &mut |in_, len| {
                let typeid = in_.ub();
                let Some(prov) = mapping.get(typeid as usize).copied().flatten() else {
                    in_.skip(len - 1);
                    return Ok(());
                };

                let entity = prov();
                entity.read(in_);
                entity.add();
                Ok(())
            })?;
        }
        Ok(())
    }
}
