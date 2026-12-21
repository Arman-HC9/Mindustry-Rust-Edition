// port of: Mindustry-160.8/core/src/mindustry/maps/generators/FileMapGenerator.java

use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;

use crate::content::blocks::Blocks;
use crate::core::world::{Context, FilterContext};
use crate::game::schematics::Schematics;
use crate::io::save_io::SaveIO;
use crate::maps::generators::world_generator::WorldGenerator;
use crate::maps::map::Map;
use crate::type_::sector::Sector;
use crate::type_::sector_preset::SectorPreset;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::{CoreBlock, CoreBuild};
use crate::world::tiles::Tiles;
use crate::world::world_context::WorldContext;
use crate::world::world_params::WorldParams;

pub struct FileMapGenerator {
    pub map: Option<Rc<Map>>,
    pub preset: &'static SectorPreset,
}

/// The `World.FilterContext` subclass of `generate`: reports the given sector and does not call the world load event twice.
struct SectorFilterContext {
    inner: FilterContext,
    sector: Option<Rc<Sector>>,
}

impl WorldContext for SectorFilterContext {
    fn tile(&self, index: i32) -> Rc<crate::world::tile::Tile> {
        self.inner.tile(index)
    }

    fn resize(&self, width: i32, height: i32) {
        self.inner.resize(width, height);
    }

    fn create(&self, x: i32, y: i32, floor_id: i32, overlay_id: i32, wall_id: i32) -> Rc<crate::world::tile::Tile> {
        self.inner.create(x, y, floor_id, overlay_id, wall_id)
    }

    fn is_generating(&self) -> bool {
        self.inner.is_generating()
    }

    fn begin(&self) {
        self.inner.begin();
    }

    fn end(&self) {
        self.inner.apply_filters();
        // no super.end(), don't call world load event twice
    }

    fn get_sector(&self) -> Option<Rc<Sector>> {
        self.sector.clone()
    }

    fn is_map(&self) -> bool {
        true
    }
}

impl FileMapGenerator {
    /// `FileMapGenerator(String mapName, SectorPreset preset)`
    pub fn new_named(map_name: &str, preset: &'static SectorPreset) -> Self {
        let map = if Vars::maps_opt().is_none() {
            None
        } else {
            let mut candidates: Vec<String> = Vec::with_capacity(4);

            // <planetname>/<mapname>.msav
            candidates.push(format!("{}/{}", preset.planet.get().expect("planet").name, map_name));

            // <mapname>.msav (directly in maps folder)
            candidates.push(map_name.to_string());

            // for modded maps, try loading without the mod prefix
            if let Some(m) = preset.unlockable.minfo.borrow().mod_.as_ref() {
                let base_name = &map_name[1 + m.name.len()..];

                // <planetname>/<mapname>.msav
                candidates.push(format!("{}/{}", preset.planet.get().expect("planet").name, base_name));

                // <mapname>.msav (directly in maps folder)
                candidates.push(base_name.to_string());
            }

            // find the first matching candidate to load
            let file_name = candidates.iter().find(|name| Vars::tree().get(&format!("maps/{}.{}", name, Vars::mapExtension)).exists()).cloned();

            Some(Vars::maps().load_internal_map(&file_name.unwrap_or_else(|| candidates[0].clone())))
        };

        Self { map, preset }
    }

    /// `FileMapGenerator(@Nullable Map map, SectorPreset preset)`
    pub fn new_map(map: Option<Rc<Map>>, preset: &'static SectorPreset) -> Self {
        Self { map, preset }
    }

    /// The map of this generator.
    pub fn map(&self) -> Rc<Map> {
        self.map.clone().expect("RuntimeException: Generator has null map, cannot be used.")
    }
}

impl WorldGenerator for FileMapGenerator {
    fn generate(&self, _tiles: &Rc<Tiles>, params: &WorldParams) {
        let Some(map) = self.map.clone() else { panic!("RuntimeException: Generator has null map, cannot be used.") };

        let sector = Vars::state().rules.sector.0.clone();

        Vars::world().set_generating(false);
        let ctx = Rc::new(SectorFilterContext { inner: FilterContext { base: Context::new(), map: map.clone() }, sector: sector.clone() });
        SaveIO::load_context(&map.file, ctx).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        Vars::world().set_generating(true);

        // make sure sector is maintained - don't reset it after map load.
        if sector.is_some() {
            Vars::state().rules.sector = sector.clone().into();
        }

        let tiles = Vars::world().tiles();

        let mut any_cores = false;

        // TODO: unsure if indexer even works at this stage
        let state = Vars::state();
        let planet = self.preset.planet.get().expect("planet");
        let default_team = state.rules.default_team;
        let core_type_to_use: &'static dyn crate::world::block::BlockT =
            if default_team.cores().is_empty() { planet.default_core.get().expect("defaultCore") } else { default_team.core().expect("core").block() };

        for tile in tiles.iter() {
            if std::ptr::eq(tile.overlay() as *const _ as *const (), Blocks::spawn() as *const _ as *const ()) {
                let rad = 10;
                let t = tile.clone();
                Geometry::circle_bounded(tile.x.get() as i32, tile.y.get() as i32, tiles.width, tiles.height, rad, |_wx, _wy| {
                    if t.overlay().item_drop.get().is_some() {
                        t.clear_overlay();
                    }
                });
            }

            if let (true, Some(sec)) = (params.core_position_override != 0, sector.as_ref()) {
                if tile.pos() == params.core_position_override {
                    if sec.allow_launch_loadout() {
                        Schematics::place_launch_loadout(tile.x.get() as i32, tile.y.get() as i32);
                    } else {
                        // if there's an override and no loadout schematic is allowed, try to place a fitting core instead.
                        tile.set_block_rot(core_type_to_use, default_team, 0);
                    }
                    any_cores = true;

                    if self.preset.add_starting_items.get() || !planet.allow_launch_loadout.get() {
                        let b = tile.build().expect("build");
                        let items = b.items(); let items = items.as_ref().expect("items");
                        items.clear();
                        items.add_stacks(&Vars::state().rules.loadout.items);
                    }
                } else if tile.build().is_some_and(|b| b.find_class::<CoreBuild>().is_some()) && std::ptr::eq(tile.team(), default_team) && tile.build().unwrap().pos() != params.core_position_override {
                    // other cores placed must be cleared; they have been overridden
                    tile.remove();
                }
            } else if tile.is_center() && tile.block().as_any().is::<CoreBlock>() && std::ptr::eq(tile.team(), default_team) && !any_cores {
                if sector.as_ref().is_some_and(|s| s.allow_launch_loadout()) {
                    Schematics::place_launch_loadout(tile.x.get() as i32, tile.y.get() as i32);
                }
                any_cores = true;

                if self.preset.add_starting_items.get() || !planet.allow_launch_loadout.get() {
                    let b = tile.build().expect("build");
                    let items = b.items(); let items = items.as_ref().expect("items");
                    items.clear();
                    items.add_stacks(&Vars::state().rules.loadout.items);
                }
            }
        }

        if !any_cores {
            panic!("IllegalArgumentException: All maps must have a core.");
        }

        Vars::state().map = Some(map);
    }
}
