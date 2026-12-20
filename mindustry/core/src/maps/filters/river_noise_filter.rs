// port of: Mindustry-160.8/core/src/mindustry/maps/filters/RiverNoiseFilter.java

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

/// `RiverNoiseFilter`
#[derive(Clone)]
pub struct RiverNoiseFilter {
    pub base: GenerateFilterBase,
    pub scl: Cell<f32>,
    pub threshold: Cell<f32>,
    pub threshold2: Cell<f32>,
    pub octaves: Cell<f32>,
    pub falloff: Cell<f32>,
    pub floor: Cell<&'static dyn crate::world::block::BlockT>,
    pub floor2: Cell<&'static dyn crate::world::block::BlockT>,
    pub block: Cell<&'static dyn crate::world::block::BlockT>,
    pub target: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for RiverNoiseFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl RiverNoiseFilter {
    /// `RiverNoiseFilter()`
    pub fn new() -> RiverNoiseFilter {
        RiverNoiseFilter {
            base: GenerateFilterBase::default(),
            scl: Cell::new(40.0),
            threshold: Cell::new(0.0),
            threshold2: Cell::new(0.1),
            octaves: Cell::new(1.0),
            falloff: Cell::new(0.5),
            floor: Cell::new(Blocks::water()),
            floor2: Cell::new(Blocks::deepwater()),
            block: Cell::new(Blocks::sand_wall()),
            target: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for RiverNoiseFilter {
    crate::generate_filter_base!(RiverNoiseFilter);
    crate::filter_json_fields!("scl" => scl: f32, "threshold" => threshold: f32, "threshold2" => threshold2: f32, "octaves" => octaves: f32, "falloff" => falloff: f32, "floor" => floor: block, "floor2" => floor2: block, "block" => block: block, "target" => target: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("scale", move || a.scl.get(), move |v| b.scl.set(v), 1.0, 500.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("threshold", move || a.threshold.get(), move |v| b.threshold.set(v), -1.0, 1.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("threshold2", move || a.threshold2.get(), move |v| b.threshold2.set(v), -1.0, 1.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("octaves", move || a.octaves.get(), move |v| b.octaves.set(v), 1.0, 10.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("falloff", move || a.falloff.get(), move |v| b.falloff.set(v), 0.0, 1.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("target", move || a.target.get(), move |v| b.target.set(v), filter_option::any_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("block", move || a.block.get(), move |v| b.block.set(v), filter_option::walls_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("floor", move || a.floor.get(), move |v| b.floor.set(v), filter_option::floors_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("floor2", move || a.floor2.get(), move |v| b.floor2.set(v), filter_option::floors_optional)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockShallowWater
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let noise = rnoise_octaves(self.base.seed.get(), input.x as f32, input.y as f32, self.octaves.get() as i32, self.scl.get(), self.falloff.get(), 1.0);
        let air = Blocks::air();
        let target = self.target.get();

        if noise >= self.threshold.get() && (same(target, air) || same(input.floor, target) || same(input.block, target)) {
            if !same(self.floor.get(), air) {
                input.floor = self.floor.get();
            }

            if input.block.solid.get() && !same(self.block.get(), air) && !same(input.block, air) {
                input.block = self.block.get();
            }

            if noise >= self.threshold2.get() && !same(self.floor2.get(), air) {
                input.floor = self.floor2.get();
            }
        }
    }
}
