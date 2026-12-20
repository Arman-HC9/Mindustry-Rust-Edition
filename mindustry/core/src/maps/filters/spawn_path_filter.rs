// port of: Mindustry-160.8/core/src/mindustry/maps/filters/SpawnPathFilter.java

#![allow(unused_imports)]

use std::cell::Cell;
use std::rc::Rc;

use crate::content::blocks::Blocks;
use crate::maps::filters::filter_option::{self, FilterOption};
use crate::maps::filters::generate_filter::*;
use crate::world::block::BlockT;

fn same(a: &'static dyn BlockT, b: &'static dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

/// `SpawnPathFilter`
#[derive(Clone)]
pub struct SpawnPathFilter {
    pub base: GenerateFilterBase,
    pub radius: Cell<i32>,
    pub block: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for SpawnPathFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl SpawnPathFilter {
    /// `SpawnPathFilter()`
    pub fn new() -> SpawnPathFilter {
        SpawnPathFilter {
            base: GenerateFilterBase::default(),
            radius: Cell::new(3),
            block: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for SpawnPathFilter {
    crate::generate_filter_base!(SpawnPathFilter);
    crate::filter_json_fields!("radius" => radius: i32, "block" => block: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider_step("radius", move || a.radius.get() as f32, move |v| b.radius.set(v as i32), 1.0, 20.0, 1.0).display()
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("wall", move || a.block.get(), move |v| b.block.set(v), filter_option::walls_only)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockCoreZone
    }

    fn is_post(&self) -> bool {
        true
    }

    fn apply(&self, tiles: &crate::world::tiles::Tiles, _input: &mut GenerateInput) {
        use crate::ai::astar::{manhattan, Astar};
        use crate::world::tile::Tile;

        let mut cores = Vec::new();
        let mut spawns = Vec::new();
        let wave_team = crate::vars::Vars::state().rules.wave_team;

        for tile in tiles.iter() {
            if same(tile.overlay.get(), Blocks::spawn()) {
                spawns.push(tile.clone());
            }
            if is::<crate::world::blocks::storage::core_block::CoreBlock>(tile.block()) && !std::ptr::eq(tile.team(), wave_team) {
                cores.push(tile);
            }
        }

        let world = crate::vars::Vars::world();
        let radius = self.radius.get();
        for core in &cores {
            for spawn in &spawns {
                let path = Astar::pathfind_dh(
                    core.x.get() as i32,
                    core.y.get() as i32,
                    spawn.x.get() as i32,
                    spawn.y.get() as i32,
                    &|t: &Tile| if t.solid() { 100.0 } else { 1.0 },
                    manhattan,
                    &|tile: &Tile| !tile.floor().is_deep(),
                );
                for tile in path {
                    for x in -radius..=radius {
                        for y in -radius..=radius {
                            let wx = tile.x.get() as i32 + x;
                            let wy = tile.y.get() as i32 + y;
                            if arc_core::util::structs::Structs::in_bounds(wx, wy, world.width(), world.height())
                                && arc_core::math::mathf::Mathf::within_origin(x as f32, y as f32, radius as f32)
                            {
                                let other = tiles.getn(wx, wy);
                                if !other.synthetic() {
                                    other.set_block(self.block.get());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
