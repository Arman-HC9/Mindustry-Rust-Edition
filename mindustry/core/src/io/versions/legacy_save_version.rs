// port of: Mindustry-160.8/core/src/mindustry/io/versions/LegacySaveVersion.java

use std::io;

use arc_core::rt::jio::DataInput;
use arc_core::util::pack::Pack;

use crate::content::blocks::Blocks;
use crate::game::team::Team;
use crate::io::save_read_state::SaveReadState;
use crate::io::save_version::SaveVersionT;
use crate::vars::Vars;
use crate::world::modules::block_module::BlockModule;

/// `LegacySaveVersion` (its overridden/added methods, reused by `Save1`, `Save2` and `Save3`)
pub struct LegacySaveVersion;

impl LegacySaveVersion {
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

                // occupied by multiblock part
                let occupied = tile.build().is_some_and(|b| !tile.is_center() && (std::ptr::addr_eq(b.block(), block) || std::ptr::addr_eq(block, Blocks::air())));

                // do not override occupied cells
                if !occupied {
                    tile.set_block(block);
                    if let Some(build) = tile.build() {
                        if !state.preview {
                            state.all_buildings.push(build.clone());
                        }
                        build.set_enabled(true);
                    }
                }

                if block.has_building() {
                    let build = tile.build().expect("building");
                    // the stream is also read directly inside the chunk, as in Java (`stream.readUnsignedShort()`): `Reads.input`
                    let inner = this.read_legacy_short_chunk(stream, &mut |in_, _len| {
                        let version = in_.b();
                        // legacy impl of Building#read()
                        build.set_health(in_.input.read_unsigned_short()? as f32);
                        let packedrot = in_.input.read_byte()?;
                        let team = if Pack::left_byte(packedrot) == 8 { in_.input.read_byte()? } else { Pack::left_byte(packedrot) };
                        let rotation = Pack::right_byte(packedrot);

                        tile.set_team(Team::get(team as i32));
                        build.set_rotation(rotation as i32);

                        if let Some(items) = build.items().as_mut() {
                            items.read_legacy(in_, true);
                        }
                        if let Some(power) = build.power().as_mut() {
                            power.read_legacy(in_, true);
                        }
                        if let Some(liquids) = build.liquids().as_mut() {
                            liquids.read_legacy(in_, true);
                        }
                        // skip cons.valid boolean, it's not very important here
                        in_.input.read_byte()?;

                        // read only from subclasses!
                        build.read_revision(in_, version);
                        Ok(())
                    });
                    inner.map_err(|e| io::Error::other(format!("Failed to read tile entity of block: {}: {e}", block.block().name)))?;

                    context.on_read_building();
                } else {
                    let consecutives = stream.read_unsigned_byte()?;

                    // air is a waste of time and may mess up multiblocks
                    if !std::ptr::addr_eq(block, Blocks::air()) {
                        for j in i + 1..i + 1 + consecutives {
                            context.tile(j).set_block(block);
                        }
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

    /// `readLegacyEntities(DataInput stream)`
    pub fn read_legacy_entities(this: &dyn SaveVersionT, stream: &mut dyn DataInput) -> io::Result<()> {
        let groups = stream.read_byte()?;

        for _ in 0..groups {
            let amount = stream.read_int()?;
            for _ in 0..amount {
                // simply skip all the entities
                this.skip_legacy_short_chunk(stream)?;
            }
        }
        Ok(())
    }
}
