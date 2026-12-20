// port of: Mindustry-160.8/core/src/mindustry/maps/filters/NoiseFilter.java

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

/// `NoiseFilter`
#[derive(Clone)]
pub struct NoiseFilter {
    pub base: GenerateFilterBase,
    pub scl: Cell<f32>,
    pub threshold: Cell<f32>,
    pub octaves: Cell<f32>,
    pub falloff: Cell<f32>,
    pub tilt: Cell<f32>,
    pub floor: Cell<&'static dyn crate::world::block::BlockT>,
    pub block: Cell<&'static dyn crate::world::block::BlockT>,
    pub target: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for NoiseFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl NoiseFilter {
    /// `NoiseFilter()`
    pub fn new() -> NoiseFilter {
        NoiseFilter {
            base: GenerateFilterBase::default(),
            scl: Cell::new(40.0),
            threshold: Cell::new(0.5),
            octaves: Cell::new(3.0),
            falloff: Cell::new(0.5),
            tilt: Cell::new(0.0),
            floor: Cell::new(Blocks::stone()),
            block: Cell::new(Blocks::stone_wall()),
            target: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for NoiseFilter {
    crate::generate_filter_base!(NoiseFilter);
    crate::filter_json_fields!("scl" => scl: f32, "threshold" => threshold: f32, "octaves" => octaves: f32, "falloff" => falloff: f32, "tilt" => tilt: f32, "floor" => floor: block, "block" => block: block, "target" => target: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("scale", move || a.scl.get(), move |v| b.scl.set(v), 1.0, 500.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("threshold", move || a.threshold.get(), move |v| b.threshold.set(v), 0.0, 1.0)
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
                FilterOption::slider("tilt", move || a.tilt.get(), move |v| b.tilt.set(v), -4.0, 4.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("target", move || a.target.get(), move |v| b.target.set(v), filter_option::any_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("floor", move || a.floor.get(), move |v| b.floor.set(v), filter_option::floors_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("wall", move || a.block.get(), move |v| b.block.set(v), filter_option::walls_optional)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockPebbles
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let noise = noise_xy(self.base.seed.get(), input.x as f32, input.y as f32 + input.x as f32 * self.tilt.get(), self.scl.get(), 1.0, self.octaves.get(), self.falloff.get());
        let air = Blocks::air();
        let target = self.target.get();

        if noise > self.threshold.get() && (same(target, air) || same(input.floor, target) || same(input.block, target)) {
            if !same(self.floor.get(), air) {
                input.floor = self.floor.get();
            }
            if !same(self.block.get(), air) && !same(input.block, air) && !input.block.synthetic() {
                input.block = self.block.get();
            }
        }
    }
}
