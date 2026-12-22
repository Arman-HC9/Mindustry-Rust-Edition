// port of: Mindustry-160.8/core/src/mindustry/io/SaveVersion.java

//! Port notes: Java's abstract class `SaveVersion` is the trait `SaveVersionT` (the methods overridden by `Save*` subclasses
//! are default methods that the subclasses replace); streams are `&mut dyn DataInput`/`DataOutput`, IO errors `io::Result`.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::rt::jio::{DataInput, DataOutput};
use arc_core::rt::reflect::{FromValue, ToValue};
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::log::Log;
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::time::Time;

use crate::content::blocks::Blocks;
use crate::content::planets::Planets;
use crate::ctype::content_type::ContentType;
use crate::game::event_type::DataPatchLoadEvent;
use crate::game::rules::Rules;
use crate::game::team::Team;
use crate::game::teams::BlockPlan;
use crate::gen_::{EntityMapping, Entityc, Groups};
use crate::io::save_file_reader::{CustomChunk, SaveFileReader, SaveFileReaderT};
use crate::io::save_meta::SaveMeta;
use crate::io::save_options::SaveOptions;
use crate::io::save_read_state::SaveReadState;
use crate::io::type_io::TypeIO;
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data::image_asset::ImageAsset;
use crate::mod_::data::patch_asset::PatchAsset;
use crate::mod_::data_manager::DataManager;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::meta::env::Env;

thread_local! {
    /// `customChunks`
    static CUSTOM_CHUNKS: RefCell<Vec<(String, Rc<dyn CustomChunk>)>> = const { RefCell::new(Vec::new()) };
}

/// Registers a custom save chunk reader/writer by name. This is mostly used for mods that need to save extra data.
/// @param name a mod-specific, unique name for identifying this chunk. Prefixing is recommended.
/// `addCustomChunk(String name, CustomChunk chunk)`
pub fn add_custom_chunk(name: &str, chunk: Rc<dyn CustomChunk>) {
    CUSTOM_CHUNKS.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(e) = c.iter_mut().find(|(n, _)| n == name) {
            e.1 = chunk;
        } else {
            c.push((name.to_string(), chunk));
        }
    });
}

fn custom_chunk(name: &str) -> Option<Rc<dyn CustomChunk>> {
    CUSTOM_CHUNKS.with(|c| c.borrow().iter().find(|(n, _)| n == name).map(|(_, ch)| ch.clone()))
}

/// `SaveVersion`
pub trait SaveVersionT: SaveFileReaderT {
    /// `version`
    fn version(&self) -> i32;

    /// `getMeta(DataInput stream)`
    fn get_meta(&self, stream: &mut dyn DataInput) -> io::Result<SaveMeta> {
        stream.read_int()?; // length of data, doesn't matter here
        let map = self.read_string_map(stream)?;
        let rules_json = map.get(&"rules".to_string()).cloned().unwrap_or_else(|| "{}".to_string());
        let rules = Rules::from_value(&crate::io::json_io::JsonIO::read(<Rules as arc_core::rt::reflect::HasClass>::class(), &rules_json));
        let mapname = map.get(&"mapname".to_string()).cloned();
        Ok(SaveMeta::new(
            map.get_int("version"),
            map.get_long("saved"),
            map.get_long("playtime"),
            map.get_int("build"),
            mapname.as_deref(),
            map.get_int("wave"),
            rules,
            map,
        ))
    }

    /// `read(DataInputStream stream, CounterInputStream counter, SaveReadState saveState)`
    fn read(&self, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        let version = self.version();
        // the closures below borrow `save_state` one at a time
        let state_cell = RefCell::new(save_state);
        self.read_region("meta", stream, &mut |in_| self.read_meta(in_, &mut state_cell.borrow_mut()))?;
        if version >= 12 {
            self.read_region("patches", stream, &mut |in_| self.read_data_patches(in_, &mut state_cell.borrow_mut()))?;
        }

        let result = (|| -> io::Result<()> {
            self.read_region("content", stream, &mut |in_| self.read_content_header(in_))?;
            self.read_region("map", stream, &mut |in_| self.read_map(in_, &mut state_cell.borrow_mut()))?;
            self.read_region("entities", stream, &mut |in_| self.read_entities(in_, &mut state_cell.borrow_mut()))?;
            if version >= 8 {
                self.read_region("markers", stream, &mut |in_| self.read_markers(in_))?;
            }
            self.read_region("custom", stream, &mut |in_| self.read_custom_chunks(in_))
        })();
        Vars::content().set_temporary_mapper(None);
        result
    }

    /// `write(DataOutputStream stream, SaveOptions options)`
    fn write(&self, stream: &mut dyn DataOutput, options: &SaveOptions) -> io::Result<()> {
        self.write_region("meta", stream, &mut |out| self.write_meta(out, options.extra_tags.as_ref()))?;
        self.write_region("patches", stream, &mut |out| self.write_data_patches(out, options.embed_assets))?;
        self.write_region("content", stream, &mut |out| self.write_content_header(out))?;
        self.write_region("map", stream, &mut |out| self.write_map(out))?;
        self.write_region("entities", stream, &mut |out| self.write_entities(out))?;
        self.write_region("markers", stream, &mut |out| self.write_markers(out))?;
        self.write_region("custom", stream, &mut |out| self.write_custom_chunks(out, false))
    }

    /// `writeCustomChunks(DataOutput stream, boolean net)`
    fn write_custom_chunks(&self, stream: &mut dyn DataOutput, net: bool) -> io::Result<()> {
        let chunks: Vec<(String, Rc<dyn CustomChunk>)> = CUSTOM_CHUNKS
            .with(|c| c.borrow().iter().filter(|(_, ch)| ch.should_write() && (!net || ch.write_net())).cloned().collect());
        stream.write_int(chunks.len() as i32)?;
        for (name, chunk) in chunks {
            stream.write_utf(&name)?;

            self.write_chunk(stream, &mut |writes| chunk.write(&mut *writes.output))?;
        }
        Ok(())
    }

    /// `readCustomChunks(DataInput stream)`
    fn read_custom_chunks(&self, stream: &mut dyn DataInput) -> io::Result<()> {
        let amount = stream.read_int()?;
        for _ in 0..amount {
            let name = stream.read_utf()?;
            match custom_chunk(&name) {
                Some(chunk) => {
                    self.read_chunk(stream, &mut |in_, len| chunk.read_length(in_, len))?;
                }
                None => self.skip_chunk(stream)?,
            }
        }
        Ok(())
    }

    /// `writeMeta(DataOutput stream, StringMap tags)`
    fn write_meta(&self, stream: &mut dyn DataOutput, tags: Option<&StringMap>) -> io::Result<()> {
        let state = Vars::state();
        // prepare campaign data for writing
        if state.is_campaign() {
            if let Some(sector) = state.rules.sector.0.clone() {
                sector.info.borrow_mut().prepare(&sector);
                sector.save_info();
                if let Some(g) = sector.planet.generator.get() {
                    g.before_save_write(&sector);
                }
            }
        }

        // flush tech node progress
        for node in crate::content::tech_tree::TechTree::all() {
            node.save();
        }

        let mut result = StringMap::new();
        if let Some(tags) = tags {
            result.put_all(&tags.map);
        }

        let headless = Vars::headless();
        let player = Vars::player_opt();
        let player_team = if headless { state.rules.default_team.id } else { player.as_ref().map_or(state.rules.default_team.id, |p| p.team().id) };
        let viewpos = {
            let mut v = arc_core::math::geom::vec2::Vec2::new(0.0, 0.0);
            if let Some(p) = &player {
                v.set_xy(crate::gen_::Posc::x(&**p), crate::gen_::Posc::y(&**p));
            }
            v.to_string()
        };
        let controlled_type = if headless { "null".to_string() } else { Vars::control_opt().and_then(|c| c.input_opt()).and_then(|i| i.controlled_type.get()).map_or("null".to_string(), |t| t.name.clone()) };
        let control_groups = match Vars::control_opt().and_then(|c| c.input_opt()) {
            Some(i) if !headless => control_groups_json(&i.control_groups.borrow()),
            _ => "null".to_string(),
        };
        let rules_json = crate::io::json_io::JsonIO::write(&state.rules.to_value());
        let preset = state.rules.sector.as_ref().and_then(|s| s.preset.get()).map_or(String::new(), |p| p.name.clone());
        let map_name = state.map.as_ref().map_or_else(|| "unknown".to_string(), |m| m.name());
        let nocores = state.rules.default_team.cores().is_empty();
        // `JsonIO.write(mods.getModStrings().toArray(String.class))`
        let mods_json = format!("[{}]", Vars::mods_opt().map(|m| m.get_mod_strings()).unwrap_or_default().iter().map(|m| format!("\"{}\"", m.replace('\\', "\\\\").replace('"', "\\\""))).collect::<Vec<_>>().join(","));

        let meta = StringMap::of(&[
            ("saved", &Time::millis()),
            ("playtime", &(if headless { 0 } else { crate::game::saves::Saves::instance().get_total_playtime() })),
            ("build", &crate::core::version::Version::get().build),
            ("mapname", &map_name),
            ("wave", &state.wave),
            ("tick", &arc_core::rt::java::double_to_string(state.tick)),
            ("wavetime", &arc_core::rt::java::float_to_string(state.wavetime)),
            ("stats", &state_stats_json(&state.stats)),
            ("rules", &rules_json),
            ("sectorPreset", &preset), // empty string is a placeholder for null (null is possible but may be finicky)
            ("locales", &state.map_locales.to_json()),
            ("mods", &mods_json),
            ("controlGroups", &control_groups),
            ("width", &Vars::world().width()),
            ("height", &Vars::world().height()),
            ("viewpos", &viewpos),
            ("controlledType", &controlled_type),
            ("nocores", &nocores),
            ("playerteam", &player_team),
            ("hasExternalAssets", &(!state.data.get_all_external_assets().is_empty())),
        ]);
        result.merge(&meta.map);

        self.write_string_map(stream, &result)
    }

    /// `readMeta(DataInput stream, SaveReadState saveState)`
    fn read_meta(&self, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        let map = self.read_string_map(stream)?;
        let state = Vars::state();

        state.wave = map.get_int("wave");
        state.wavetime = map.get_float_or("wavetime", state.rules.wave_spacing);
        state.tick = map.get_float("tick") as f64;
        state_stats_read(&mut state.stats, map.get(&"stats".to_string()).map_or("{}", |s| s.as_str()));
        state.map_locales = crate::type_::map_locales::MapLocales::from_json(map.get(&"locales".to_string()).map_or("{}", |s| s.as_str()));

        save_state.rule_string = Some(map.get(&"rules".to_string()).cloned().unwrap_or_else(|| "{}".to_string()));

        // for versions >= 13, rules are parsed after data patches are loaded
        if self.version() < 13 {
            self.read_rules(save_state);
        }

        if !Vars::headless() {
            let mut v = arc_core::math::geom::vec2::Vec2::new(0.0, 0.0);
            v.try_from_string(map.get(&"viewpos".to_string()).map_or("", |s| s.as_str()));
            arc_core::core::Core::camera().position.set_xy(v.x, v.y);
            if let Some(p) = Vars::player_opt() {
                crate::gen_::Posc::set(&*p, v.x, v.y);
            }

            if let Some(i) = Vars::control_opt().and_then(|c| c.input_opt()) {
                i.controlled_type.set(
                    Vars::content()
                        .get_by_name(crate::ctype::content_type::ContentType::unit, Some(map.get(&"controlledType".to_string()).map_or("<none>", |s| s.as_str())))
                        .and_then(|c| c.find_class::<crate::type_::unit_type::UnitType>())
                        // (the outer object: the types of Erekir are subclasses)
                        .and_then(|u| u.self_unit_type.get()),
                );
            }
            let team = crate::game::team::Team::get(map.get_int_or("playerteam", state.rules.default_team.id));
            if !Vars::net().client() && !std::ptr::eq(team, crate::game::team::Team::derelict()) {
                if let Some(p) = Vars::player_opt() {
                    crate::entities::comp::player_comp::PlayerComp::set_player_team(&*p, team);
                }
            }
            if let Some(i) = Vars::control_opt().and_then(|c| c.input_opt()) {
                let groups = control_groups_read(map.get(&"controlGroups".to_string()).map_or("null", |s| s.as_str()));
                if groups.len() == i.control_groups.borrow().len() {
                    *i.control_groups.borrow_mut() = groups;
                }
            }
        }

        let worldmap = Vars::maps_opt().and_then(|m| m.by_name(map.get(&"mapname".to_string()).map_or("\\\\\\", |s| s.as_str())));
        state.map = Some(match worldmap {
            Some(m) => m,
            None => {
                let name = map.get(&"mapname".to_string()).cloned().unwrap_or_else(|| "Unknown".to_string());
                crate::maps::map::Map::new_tags(StringMap::of(&[("name", &name), ("width", &1), ("height", &1)]))
            }
        });
        Ok(())
    }

    /// `readRules(SaveReadState saveState)`
    fn read_rules(&self, save_state: &mut SaveReadState) {
        let Some(rule_string) = save_state.rule_string.clone() else { return }; // in NetworkIO, rules are null, not read here
        let state = Vars::state();
        state.rules = Rules::from_value(&crate::io::json_io::JsonIO::read(<Rules as arc_core::rt::reflect::HasClass>::class(), &rule_string));

        if state.rules.spawns.is_empty() {
            state.rules.spawns = Vars::waves().get().clone();
        }

        if let Some(sector) = save_state.context.get_sector() {
            state.rules.sector = Some(sector.clone()).into();
            sector.planet.apply_rules(&mut state.rules);
        }

        // replace the default serpulo env with erekir
        if state.rules.planet.is_some_and(|p| std::ptr::eq(p, Planets::serpulo())) && state.rules.has_env(Env::scorching) {
            state.rules.planet = Some(Planets::erekir());
        }
    }

    /// `writeMap(DataOutput stream)`
    fn write_map(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let world = Vars::world();
        // write world size
        stream.write_short(world.width())?;
        stream.write_short(world.height())?;
        let (w, h) = (world.width(), world.height());
        let tiles = world.tiles();

        // floor + overlay
        let mut i = 0;
        while i < w * h {
            let tile = tiles.geti(i).expect("tile");
            stream.write_short(tile.floor_id() as i32)?;
            stream.write_short(tile.overlay_id() as i32)?;
            let mut consecutives = 0;

            let mut j = i + 1;
            while j < w * h && consecutives < 255 {
                let next_tile = world.raw_tile(j % w, j / w);

                if next_tile.floor_id() != tile.floor_id() || next_tile.overlay_id() != tile.overlay_id() {
                    break;
                }

                consecutives += 1;
                j += 1;
            }

            stream.write_byte(consecutives)?;
            i += consecutives + 1;
        }

        // blocks
        let mut i = 0;
        while i < w * h {
            let tile = tiles.geti(i).expect("tile");
            stream.write_short(tile.block_id() as i32)?;

            let savedata = tile.should_save_data();

            // in the old version, the second bit was set to indicate presence of data, but that approach was flawed - it didn't allow buildings + data on the same tile
            // so now the third bit is used instead
            let packed = (if tile.build().is_some() { 1 } else { 0 }) | (if savedata { 4 } else { 0 });

            // make note of whether there was an entity or custom tile data here
            stream.write_byte(packed)?;

            if savedata {
                // the new 'extra data' format writes 7 bytes of data instead of 1
                stream.write_byte(tile.data.get() as i32)?;
                stream.write_byte(tile.floor_data.get() as i32)?;
                stream.write_byte(tile.overlay_data.get() as i32)?;
                stream.write_int(tile.extra_data.get())?;
            }

            // only write the entity for multiblocks once - in the center
            if let Some(build) = tile.build() {
                if tile.is_center() {
                    stream.write_boolean(true)?;
                    self.write_chunk(stream, &mut |out| {
                        out.b(build.version() as i32);
                        build.write_all(out);
                        Ok(())
                    })?;
                } else {
                    stream.write_boolean(false)?;
                }
            } else if !savedata {
                // don't write consecutive blocks when there is custom data
                // write consecutive non-entity blocks
                let mut consecutives = 0;

                let mut j = i + 1;
                while j < w * h && consecutives < 255 {
                    let next_tile = world.raw_tile(j % w, j / w);

                    if next_tile.block_id() != tile.block_id() || savedata != next_tile.should_save_data() {
                        break;
                    }

                    consecutives += 1;
                    j += 1;
                }

                stream.write_byte(consecutives)?;
                i += consecutives;
            }
            i += 1;
        }
        Ok(())
    }

    /// `readMap(DataInput stream, SaveReadState state)`
    fn read_map(&self, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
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
                // data check (bit 3): 7 bytes (3x block-specific bytes + 1x 4-byte extra data int)
                let had_data = (packed_check & 4) != 0;

                let (mut data, mut floor_data, mut overlay_data, mut extra_data) = (0i8, 0i8, 0i8, 0i32);

                if had_data {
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
                if had_data {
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
                            self.read_chunk_reads(stream, &mut |in_, _len| {
                                let revision = in_.b();
                                build.read_all(in_, revision);
                                Ok(())
                            })
                            .map_err(|e| io::Error::other(format!("Failed to read tile entity of block: {}: {e}", block.block().name)))?;
                        } else {
                            // skip the entity region, as the entity and its IO code are now gone
                            self.skip_chunk(stream)?;
                        }

                        context.on_read_building();
                    }
                } else if !had_data {
                    // never read consecutive blocks if there's data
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

    /// `writeTeamBlocks(DataOutput stream)`
    fn write_team_blocks(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        // write team data with entities.
        let mut data = Vars::state().teams.get_active();
        if !data.iter().any(|d| Rc::ptr_eq(d, &Team::sharded().data())) {
            data.push(Team::sharded().data());
        }

        let mut buffer = Vec::new();
        stream.write_int(data.len() as i32)?;
        for team in data {
            stream.write_int(team.team.id)?;
            let plans = team.plans.borrow();
            stream.write_int(plans.len() as i32)?;
            for block in plans.iter() {
                stream.write_short(block.x as i32)?;
                stream.write_short(block.y as i32)?;
                stream.write_short(block.rotation as i32)?;
                stream.write_short(block.block.id.get() as i32)?;
                buffer.clear();
                {
                    let mut writes = Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut buffer));
                    TypeIO::write_object(&mut writes, block.config.as_ref());
                }
                stream.write_bytes(&buffer)?;
            }
        }
        Ok(())
    }

    /// `writeWorldEntities(DataOutput stream)`
    fn write_world_entities(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        self.write_world_entities_filter(stream, None)
    }

    /// `writeWorldEntities(DataOutput stream, Boolf<Unit> unitFilter)`
    fn write_world_entities_filter(&self, stream: &mut dyn DataOutput, unit_filter: Option<&dyn Fn(&Rc<dyn crate::gen_::Unitc>) -> bool>) -> io::Result<()> {
        // units are not included in Groups.all
        let units = Groups::unit();
        let count = Groups::all().count(|e| e.serialize()) + match unit_filter {
            None => units.size(),
            Some(f) => units.count(|u| f(u)),
        };
        stream.write_int(count)?;

        let mut error: Option<io::Error> = None;
        Groups::all().each(|entity| {
            if error.is_some() || !entity.serialize() {
                return;
            }
            if let Err(e) = self.write_entity(&**entity, stream) {
                error = Some(e);
            }
        });
        if let Some(e) = error {
            return Err(e);
        }

        let mut error: Option<io::Error> = None;
        units.each(|entity| {
            if error.is_some() {
                return;
            }
            if let Some(f) = unit_filter {
                if !f(entity) {
                    return;
                }
            }
            if let Err(e) = self.write_entity(&**entity, stream) {
                error = Some(e);
            }
        });
        error.map_or(Ok(()), Err)
    }

    /// `writeEntity(Entityc entity, DataOutput stream)`
    fn write_entity(&self, entity: &dyn Entityc, stream: &mut dyn DataOutput) -> io::Result<()> {
        self.write_chunk(stream, &mut |out| {
            out.b(entity.class_id());
            out.i(entity.id());
            entity.before_write();
            entity.write(out);
            Ok(())
        })
    }

    /// `writeEntityMapping(DataOutput stream)`
    fn write_entity_mapping(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let map = EntityMapping::custom_id_map();
        stream.write_short(map.size())?;
        for (key, value) in map.entries() {
            stream.write_short(key)?;
            stream.write_utf(value)?;
        }
        Ok(())
    }

    /// `writeEntities(DataOutput stream)`
    fn write_entities(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        self.write_entity_mapping(stream)?;
        self.write_team_blocks(stream)?;
        self.write_world_entities(stream)
    }

    /// `writeMarkers(DataOutput stream)`
    fn write_markers(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        Vars::state().markers.write(stream)
    }

    /// `readMarkers(DataInput stream)`
    fn read_markers(&self, stream: &mut dyn DataInput) -> io::Result<()> {
        Vars::state().markers.read(stream)
    }

    /// `readTeamBlocks(DataInput stream)`
    fn read_team_blocks(&self, stream: &mut dyn DataInput) -> io::Result<()> {
        let teamc = stream.read_int()?;

        for _ in 0..teamc {
            let team = Team::get(stream.read_int()?);
            let data = team.data();
            let blocks = stream.read_int()?;
            data.plans.borrow_mut().clear();
            let mut set = IntSet::new();

            for _ in 0..blocks {
                let (x, y, rot, bid) = (stream.read_short()?, stream.read_short()?, stream.read_short()?, stream.read_short()?);
                let obj = {
                    let mut reads = Reads::new(&mut *stream);
                    TypeIO::read_object(&mut reads)
                };
                // cannot have two in the same position
                if set.add(arc_core::math::geom::point2::Point2::pack(x as i32, y as i32)) {
                    if let Some(block) = Vars::content().block_by_id(bid as i32) {
                        data.plans.borrow_mut().push_back(BlockPlan::new(x as i32, y as i32, rot, block, obj));
                    }
                }
            }
        }
        Ok(())
    }

    /// `readWorldEntities(DataInput stream, Prov[] mapping, SaveReadState state)`
    fn read_world_entities(&self, stream: &mut dyn DataInput, mapping: &[Option<crate::gen_::entity_mapping::EntityProv>], state: &mut SaveReadState) -> io::Result<()> {
        let mut used = IntSet::new();
        let mut reassign: Vec<Rc<dyn Entityc>> = Vec::new();

        let amount = stream.read_int()?;
        for _ in 0..amount {
            self.read_chunk_reads(stream, &mut |in_, len| {
                let typeid = in_.ub();
                let Some(prov) = mapping.get(typeid as usize).copied().flatten() else {
                    in_.skip(len - 1);
                    return Ok(());
                };

                let id = in_.i();

                let entity = prov();
                crate::entities::entity_group::EntityGroup::<dyn Entityc>::check_next_id(id);
                entity.set_id(id);
                entity.read(in_);
                if used.add(id) {
                    entity.add();
                } else {
                    Log::warn("Duplicate entity ID in save: @ (@)", &[&id, &entity.class_id()]);
                    reassign.push(entity);
                }
                Ok(())
            })?;
        }

        for ent in reassign {
            ent.set_id(crate::entities::entity_group::EntityGroup::<dyn Entityc>::next_id());
            ent.add();
        }

        Groups::all().each(|e| e.after_read_all());
        Groups::unit().each(|e| e.after_read_all());
        for b in &state.all_buildings {
            b.after_read_all();
        }
        Ok(())
    }

    /// `readEntityMapping(DataInput stream)`
    fn read_entity_mapping(&self, stream: &mut dyn DataInput) -> io::Result<Vec<Option<crate::gen_::entity_mapping::EntityProv>>> {
        // copy entityMapping for further mutation; will be used in readWorldEntities
        let mut entity_mapping = EntityMapping::id_map_copy();

        let amount = stream.read_short()?;
        for _ in 0..amount {
            // everything that corresponded to this ID in this save goes by this name
            // so replace the prov in the current mapping with the one found with this name
            let id = stream.read_short()?;
            let name = stream.read_utf()?;
            entity_mapping[id as usize] = EntityMapping::map_name(&name);
        }

        Ok(entity_mapping)
    }

    /// `readEntities(DataInput stream, SaveReadState state)`
    fn read_entities(&self, stream: &mut dyn DataInput, state: &mut SaveReadState) -> io::Result<()> {
        let mapping = self.read_entity_mapping(stream)?;
        self.read_team_blocks(stream)?;
        self.read_world_entities(stream, &mapping, state)
    }

    /// `readDataPatches(DataInput stream, SaveReadState saveState)`
    fn read_data_patches(&self, stream: &mut dyn DataInput, save_state: &mut SaveReadState) -> io::Result<()> {
        stream.read_int()?; // version - ignored for now

        // the requiredPlanets filter needs this, since the rules aren't read yet
        if Vars::headless() {
            if let Some(rules) = &save_state.rule_string {
                let name = JsonReader::new().parse(rules).get_string_or("planet", Planets::serpulo().name.as_str());
                let planet = name.as_deref().and_then(|n| Vars::content().get_by_name(ContentType::planet, Some(n)));
                Vars::state().rules.planet = Some(planet.and_then(|p| p.find_class::<crate::type_::planet::Planet>()).unwrap_or_else(Planets::serpulo));
            }
        }

        let total = stream.read_int()?;
        let mut assets = Vec::new();

        for _ in 0..total {
            let type_id = stream.read_byte()?;
            if type_id < 0 || type_id as usize >= DataAssetType::all().len() {
                return Err(io::Error::other(format!(
                    "Invalid asset type ID: {type_id}. You are likely loading trying to load a save from a newer version of the game, possibly a beta."
                )));
            }

            let path = stream.read_utf()?;
            let embedded = stream.read_boolean()?;
            let type_ = DataAssetType::all()[type_id as usize];
            let mut asset = type_.create();

            asset.base_mut().set_path(&path);

            if embedded {
                asset.read(stream)?;
            } else {
                let mut hash = [0u8; 32];
                stream.read_fully(&mut hash)?;
                asset.base_mut().set_hash(&hash);

                if !asset.base().is_cached() {
                    // TODO: log this when loading a save
                    Log::warn("Asset @: cache file not found.", &[&asset.base().path]);
                }
            }

            assets.push(DataManager::wrap_boxed(asset));
        }

        let event = DataPatchLoadEvent { assets: std::cell::RefCell::new(assets) };
        Events::fire(&event);

        Vars::state().data.load(event.assets.into_inner());

        // now that patches are loaded, the rules can actually be read
        self.read_rules(save_state);
        Ok(())
    }

    /// `writeDataPatches(DataOutput stream, boolean forceEmbed)`
    fn write_data_patches(&self, stream: &mut dyn DataOutput, force_embed: bool) -> io::Result<()> {
        stream.write_int(crate::mod_::data_patcher::DataPatcher::patchFormatVersion)?;

        let assets = Vars::state().data.get_all_assets();
        stream.write_int(assets.len() as i32)?;

        for asset in assets {
            let asset = asset.borrow();
            let embed = force_embed || asset.is_always_embedded() || asset.base().byte_hash.is_none();

            stream.write_byte(asset.get_type().ordinal())?;
            stream.write_utf(&asset.base().path)?;
            stream.write_boolean(embed)?;

            if embed {
                // most embedded assets (images, audio) write byte[] values directly from their cache file. game patches and content write raw string data.
                asset.write(stream)?;
            } else {
                // if it's cached successfully, just write the 32-byte SHA256
                stream.write_bytes(asset.base().byte_hash.as_ref().unwrap())?;
            }
        }
        Ok(())
    }

    /// `readContentHeader(DataInput stream)`
    fn read_content_header(&self, stream: &mut dyn DataInput) -> io::Result<()> {
        let mapped = stream.read_unsigned_byte()?;

        let mut map: crate::core::content_loader::TemporaryMapper = vec![Vec::new(); ContentType::all.len()];

        for _ in 0..mapped {
            let type_ = ContentType::all[stream.read_byte()? as usize];
            let total = stream.read_short()?;
            let mut list = Vec::with_capacity(total as usize);

            for _ in 0..total {
                let name = stream.read_utf()?;
                // fallback only for blocks
                let lookup = if type_ == ContentType::block { SaveFileReader::fallback(&name).to_string() } else { name };
                list.push(Vars::content().get_by_name(type_, Some(&lookup)));
            }
            map[type_.ordinal() as usize] = list;
        }

        Vars::content().set_temporary_mapper(Some(map));

        // HACK: versions below 11 don't read the patch chunk, which means the event for reading patches is never triggered.
        // manually fire the event here for older versions.
        if self.version() < 11 {
            let event = DataPatchLoadEvent { assets: std::cell::RefCell::new(Vec::new()) };
            Events::fire(&event);

            Vars::state().data.load(event.assets.into_inner());
        }
        Ok(())
    }

    /// `writeContentHeader(DataOutput stream)`
    fn write_content_header(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let map = Vars::content().get_content_map();

        let mut mappable = 0;
        for arr in map.iter() {
            if arr.first().is_some_and(|c| c.as_mappable().is_some()) {
                mappable += 1;
            }
        }

        stream.write_byte(mappable)?;
        for (i, arr) in map.iter().enumerate() {
            if arr.first().is_some_and(|c| c.as_mappable().is_some()) {
                stream.write_byte(i as i32)?;
                stream.write_short(arr.len() as i32)?;
                for c in arr {
                    stream.write_utf(&c.as_mappable().unwrap().name)?;
                }
            }
        }
        Ok(())
    }
}

/// `JsonIO.write(state.stats)`: like `Json`, the fields that still have their default value are left out.
fn state_stats_json(s: &crate::game::game_stats::GameStats) -> String {
    let mut fields: Vec<String> = [
        ("enemyUnitsDestroyed", s.enemy_units_destroyed),
        ("wavesLasted", s.waves_lasted),
        ("buildingsBuilt", s.buildings_built),
        ("buildingsDeconstructed", s.buildings_deconstructed),
        ("buildingsDestroyed", s.buildings_destroyed),
        ("unitsCreated", s.units_created),
    ]
    .iter()
    .filter(|(_, v)| *v != 0)
    .map(|(k, v)| format!("{k}:{v}"))
    .collect();

    // the `ObjectIntMap<Block>`/`<Item>` counters, by content name (in content order: the Java order is by identity hash)
    for (name, map) in [("placedBlockCount", &s.placed_block_count), ("destroyedBlockCount", &s.destroyed_block_count), ("coreItemCount", &s.core_item_count)] {
        let ctype = if name == "coreItemCount" { ContentType::item } else { ContentType::block };
        let entries: std::collections::HashMap<usize, i32> = map.entries().into_iter().collect();
        if entries.is_empty() {
            continue;
        }
        let parts: Vec<String> = Vars::content()
            .get_content_map()[ctype.ordinal() as usize]
            .iter()
            .filter_map(|c| {
                let value = if ctype == ContentType::item {
                    c.find_class::<crate::type_::item::Item>().map(|i| i as *const crate::type_::item::Item as *const () as usize)
                } else {
                    c.find_class::<crate::world::block::Block>().map(|b| b.this() as *const dyn BlockT as *const () as usize)
                }
                .and_then(|key| entries.get(&key))?;
                c.as_mappable().map(|m| format!("{}:{value}", m.name))
            })
            .collect();
        fields.push(format!("{name}:{{{}}}", parts.join(",")));
    }
    format!("{{{}}}", fields.join(","))
}

/// `JsonIO.read(GameStats.class, text)`
fn state_stats_read(s: &mut crate::game::game_stats::GameStats, text: &str) {
    let json = JsonReader::new().parse(text);
    let get = |name: &str| json.get(name).and_then(|v| v.as_string()).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
    *s = crate::game::game_stats::GameStats::default();
    s.enemy_units_destroyed = get("enemyUnitsDestroyed");
    s.waves_lasted = get("wavesLasted");
    s.buildings_built = get("buildingsBuilt");
    s.buildings_deconstructed = get("buildingsDeconstructed");
    s.buildings_destroyed = get("buildingsDestroyed");
    s.units_created = get("unitsCreated");

    for (name, map) in [("placedBlockCount", &mut s.placed_block_count), ("destroyedBlockCount", &mut s.destroyed_block_count), ("coreItemCount", &mut s.core_item_count)] {
        let mut child = json.get(name).and_then(|v| v.child());
        while let Some(c) = child {
            let key = c.name().unwrap_or_default();
            let value = c.as_int();
            if name == "coreItemCount" {
                if let Some(i) = Vars::content().get_by_name(ContentType::item, Some(&key)).and_then(|c| c.find_class::<crate::type_::item::Item>()) {
                    map.put(i, value);
                }
            } else if let Some(b) = Vars::content().get_by_name(ContentType::block, Some(&key)).and_then(|c| c.find_class::<crate::world::block::Block>()) {
                map.put(b.this(), value);
            }
            child = c.next();
        }
    }
}

/// `JsonIO.write(control.input.controlGroups)` (`IntSeq[]`)
fn control_groups_json(groups: &[Option<arc_core::struct_::int_seq::IntSeq>]) -> String {
    let parts: Vec<String> = groups
        .iter()
        .map(|g| match g {
            Some(g) => format!("[{}]", (0..g.size).map(|i| g.get(i).to_string()).collect::<Vec<_>>().join(",")),
            None => "null".to_string(),
        })
        .collect();
    format!("[{}]", parts.join(","))
}

/// `JsonIO.read(IntSeq[].class, text)`
fn control_groups_read(text: &str) -> Vec<Option<arc_core::struct_::int_seq::IntSeq>> {
    let json = JsonReader::new().parse(text);
    let mut groups = Vec::new();
    let mut child = json.child();
    while let Some(c) = child {
        let group = c.is_array().then(|| {
            let mut seq = arc_core::struct_::int_seq::IntSeq::new();
            let mut id = c.child();
            while let Some(v) = id {
                seq.add(v.as_int());
                id = v.next();
            }
            seq
        });
        groups.push(group);
        child = c.next();
    }
    groups
}

#[allow(dead_code)]
fn _unused(_: &dyn BlockT, _: &PatchAsset, _: &ImageAsset) {}
