// port of: Mindustry-160.8/core/src/mindustry/maps/filters/EnemySpawnFilter.java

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

/// `EnemySpawnFilter`
#[derive(Clone)]
pub struct EnemySpawnFilter {
    pub base: GenerateFilterBase,
    pub amount: Cell<i32>,
}

impl Default for EnemySpawnFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl EnemySpawnFilter {
    /// `EnemySpawnFilter()`
    pub fn new() -> EnemySpawnFilter {
        EnemySpawnFilter {
            base: GenerateFilterBase::default(),
            amount: Cell::new(1),
        }
    }
}

impl GenerateFilterT for EnemySpawnFilter {
    crate::generate_filter_base!(EnemySpawnFilter);
    crate::filter_json_fields!("amount" => amount: i32);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("amount", move || a.amount.get() as f32, move |v| b.amount.set(v as i32), 1.0, 10.0).display()
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockSpawn
    }

    fn is_post(&self) -> bool {
        true
    }

    fn apply(&self, tiles: &crate::world::tiles::Tiles, _input: &mut GenerateInput) {
        let mut spawns = arc_core::struct_::int_seq::IntSeq::new();
        for tile in tiles.iter() {
            if same(tile.overlay.get(), Blocks::spawn()) {
                spawns.add(tile.pos());
            }
        }

        spawns.shuffle();

        let used = spawns.size.min(self.amount.get());
        for i in used..spawns.size {
            let tile = tiles.getp(spawns.get(i)).unwrap();
            tile.clear_overlay();
        }
    }
}
