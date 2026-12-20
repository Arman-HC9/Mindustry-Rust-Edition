// port of: Mindustry-160.8/core/src/mindustry/maps/filters/ScatterFilter.java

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

/// `ScatterFilter`
#[derive(Clone)]
pub struct ScatterFilter {
    pub base: GenerateFilterBase,
    pub chance: Cell<f32>,
    pub flooronto: Cell<&'static dyn crate::world::block::BlockT>,
    pub floor: Cell<&'static dyn crate::world::block::BlockT>,
    pub block: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for ScatterFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl ScatterFilter {
    /// `ScatterFilter()`
    pub fn new() -> ScatterFilter {
        ScatterFilter {
            base: GenerateFilterBase::default(),
            chance: Cell::new(0.013),
            flooronto: Cell::new(Blocks::air()),
            floor: Cell::new(Blocks::air()),
            block: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for ScatterFilter {
    crate::generate_filter_base!(ScatterFilter);
    crate::filter_json_fields!("chance" => chance: f32, "flooronto" => flooronto: block, "floor" => floor: block, "block" => block: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("chance", move || a.chance.get(), move |v| b.chance.set(v), 0.0, 1.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("flooronto", move || a.flooronto.get(), move |v| b.flooronto.set(v), filter_option::floors_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("floor", move || a.floor.get(), move |v| b.floor.set(v), filter_option::floors_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("block", move || a.block.get(), move |v| b.block.set(v), filter_option::walls_ores_optional)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockBoulder
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let air = Blocks::air();
        let seed = self.base.seed.get();
        let (block, floor, onto) = (self.block.get(), self.floor.get(), self.flooronto.get());
        if !same(block, air) && (same(input.floor, onto) || same(onto, air)) && same(input.block, air) && chance(seed, input.x, input.y) <= self.chance.get() {
            if !block.is_overlay() {
                input.block = block;
            } else {
                input.overlay = block;
            }
        }

        if !same(floor, air) && (same(input.floor, onto) || same(onto, air)) && chance(seed, input.x, input.y) <= self.chance.get() {
            input.floor = floor;
        }
    }
}
