// port of: Mindustry-160.8/core/src/mindustry/io/versions/ShortChunkSaveVersion.java

use std::io;

use arc_core::rt::jio::DataInput;

use crate::content::blocks::Blocks;
use crate::entities::entity_group::EntityGroup;
use crate::gen_::entity_mapping::EntityProv;
use crate::gen_::{Entityc, Groups};
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::vars::Vars;

/// `ShortChunkSaveVersion` (its overridden methods, reused by the versions that extend it)
pub struct ShortChunkSaveVersion {
    pub version: i32,
}

impl ShortChunkSaveVersion {
    /// `ShortChunkSaveVersion(int version)`
    pub fn new(version: i32) -> ShortChunkSaveVersion {
        ShortChunkSaveVersion { version }
    }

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

                let id = in_.i();

                let entity = prov();
                EntityGroup::<dyn Entityc>::check_next_id(id);
                entity.set_id(id);
                entity.read(in_);
                entity.add();
                Ok(())
            })?;
        }

        Groups::all().each(|e| e.after_read_all());
        Groups::unit().each(|e| e.after_read_all());
        Groups::build().each(|e| e.after_read_all());
        Ok(())
    }

    /// `readMap(DataInput stream, SaveReadState state)`
    pub fn read_map(this: &dyn SaveVersionT, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
        let context = state.context.clone();
        let width = stream.read_unsigned_short()?;
        let height = stream.read_unsigned_short()?;

        let generating = context.is_generating();

        if !generating {
            context.begin();
        }
        let result = (|| -> io::Result<()> {
            context.resize(width, height);

            // read floor and create tiles first
            let mut i = 0;
            while i < width * height {
                let (x, y) = (i % width, i / width);
                let mut floorid = stream.read_short()? as i32;
                let oreid = stream.read_short()? as i32;
                let consecutives = stream.read_unsigned_byte()?;
                if Vars::content().block_by_id(floorid).is_some_and(|b| std::ptr::addr_eq(b, Blocks::air())) {
                    floorid = Blocks::stone().id.get() as i32;
                }

                context.create(x, y, floorid, oreid, 0);

                for j in i + 1..i + 1 + consecutives {
                    let (newx, newy) = (j % width, j / width);
                    context.create(newx, newy, floorid, oreid, 0);
                }

                i += consecutives + 1;
            }

            // read blocks
            let mut i = 0;
            while i < width * height {
                let block = Vars::content().block_by_id(stream.read_short()? as i32).unwrap_or_else(Blocks::air);
                let tile = context.tile(i);
                let mut is_center = true;
                let packed_check = stream.read_byte()?;
                let had_entity = (packed_check & 1) != 0;
                // old data format (bit 2): 1 byte only if no building is present
                // new data format (bit 3): 7 bytes (3x block-specific bytes + 1x 4-byte extra data int)
                let had_data_old = (packed_check & 2) != 0;
                let had_data_new = (packed_check & 4) != 0;

                let (mut data, mut floor_data, mut overlay_data, mut extra_data) = (0i8, 0i8, 0i8, 0i32);

                if had_data_new {
                    data = stream.read_byte()?;
                    floor_data = stream.read_byte()?;
                    overlay_data = stream.read_byte()?;
                    extra_data = stream.read_int()?;
                }

                if had_entity {
                    is_center = stream.read_boolean()?;
                }

                // set block only if this is the center; otherwise, it's handled elsewhere
                if is_center {
                    tile.set_block(block);
                    if let Some(build) = tile.build() {
                        if !state.preview {
                            state.all_buildings.push(build.clone());
                        }
                        build.set_enabled(true);
                    }
                }

                // must be assigned after setBlock, because that can reset data
                if had_data_new {
                    tile.data.set(data);
                    tile.floor_data.set(floor_data);
                    tile.overlay_data.set(overlay_data);
                    tile.extra_data.set(extra_data);
                    context.on_read_tile_data();
                }

                if had_entity {
                    if is_center {
                        // only read entity for center blocks
                        if block.has_building() {
                            let build = tile.build().expect("building");
                            this.read_legacy_short_chunk(stream, &mut |in_, _len| {
                                let revision = in_.b();
                                build.read_all(in_, revision);
                                Ok(())
                            })
                            .map_err(|e| io::Error::other(format!("Failed to read tile entity of block: {}: {e}", block.block().name)))?;
                        } else {
                            // skip the entity region, as the entity and its IO code are now gone
                            this.skip_legacy_short_chunk(stream)?;
                        }

                        context.on_read_building();
                    }
                } else if had_data_old || had_data_new {
                    // never read consecutive blocks if there's any kind of data
                    if had_data_old {
                        tile.set_block(block);
                        // the old data format was only read in the case where there is no building, and only contained a single byte
                        tile.data.set(stream.read_byte()?);
                    }
                } else {
                    let consecutives = stream.read_unsigned_byte()?;

                    for j in i + 1..i + 1 + consecutives {
                        context.tile(j).set_block(block);
                    }

                    i += consecutives;
                }
                i += 1;
            }
            Ok(())
        })();
        if !generating {
            context.end();
        }
        result
    }
}
