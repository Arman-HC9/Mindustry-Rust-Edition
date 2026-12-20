// port of: Mindustry-160.8/core/src/mindustry/maps/filters/CoreSpawnFilter.java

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

/// `CoreSpawnFilter`
#[derive(Clone)]
pub struct CoreSpawnFilter {
    pub base: GenerateFilterBase,
    pub amount: Cell<i32>,
}

impl Default for CoreSpawnFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl CoreSpawnFilter {
    /// `CoreSpawnFilter()`
    pub fn new() -> CoreSpawnFilter {
        CoreSpawnFilter {
            base: GenerateFilterBase::default(),
            amount: Cell::new(1),
        }
    }
}

impl GenerateFilterT for CoreSpawnFilter {
    crate::generate_filter_base!(CoreSpawnFilter);
    crate::filter_json_fields!("amount" => amount: i32);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let _this = self;
        vec![

        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockCoreShard
    }

    fn is_post(&self) -> bool {
        true
    }

    fn apply(&self, tiles: &crate::world::tiles::Tiles, _input: &mut GenerateInput) {
        let mut spawns = arc_core::struct_::int_seq::IntSeq::new();
        let default_team = crate::vars::Vars::state().rules.default_team;
        for tile in tiles.iter() {
            if std::ptr::eq(tile.team(), default_team) && is::<crate::world::blocks::storage::core_block::CoreBlock>(tile.block()) && tile.is_center() {
                spawns.add(tile.pos());
            }
        }

        spawns.shuffle();

        let used = spawns.size.min(self.amount.get());
        for i in used..spawns.size {
            tiles.getp(spawns.get(i)).unwrap().remove();
        }
    }
}
