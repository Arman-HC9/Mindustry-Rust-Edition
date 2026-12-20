// port of: Mindustry-160.8/core/src/mindustry/maps/filters/OreFilter.java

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

/// `OreFilter`
#[derive(Clone)]
pub struct OreFilter {
    pub base: GenerateFilterBase,
    pub scl: Cell<f32>,
    pub threshold: Cell<f32>,
    pub octaves: Cell<f32>,
    pub falloff: Cell<f32>,
    pub tilt: Cell<f32>,
    pub ore: Cell<&'static dyn crate::world::block::BlockT>,
    pub target: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for OreFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl OreFilter {
    /// `OreFilter()`
    pub fn new() -> OreFilter {
        OreFilter {
            base: GenerateFilterBase::default(),
            scl: Cell::new(23.0),
            threshold: Cell::new(0.81),
            octaves: Cell::new(2.0),
            falloff: Cell::new(0.3),
            tilt: Cell::new(0.0),
            ore: Cell::new(Blocks::ore_copper()),
            target: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for OreFilter {
    crate::generate_filter_base!(OreFilter);
    crate::filter_json_fields!("scl" => scl: f32, "threshold" => threshold: f32, "octaves" => octaves: f32, "falloff" => falloff: f32, "tilt" => tilt: f32, "ore" => ore: block, "target" => target: block);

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
                FilterOption::block("ore", move || a.ore.get(), move |v| b.ore.set(v), filter_option::ores_only)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("target", move || a.target.get(), move |v| b.target.set(v), filter_option::ores_floors_optional)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockOreCopper
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let noise = noise_xy(self.base.seed.get(), input.x as f32, input.y as f32 + input.x as f32 * self.tilt.get(), self.scl.get(), 1.0, self.octaves.get(), self.falloff.get());
        let target = self.target.get();

        if noise > self.threshold.get()
            && !same(input.overlay, Blocks::spawn())
            && (same(target, Blocks::air()) || same(input.floor, target) || same(input.overlay, target))
            && crate::world::blocks::environment::floor::Floor::of_block(input.floor).has_surface()
        {
            input.overlay = self.ore.get();
        }
    }
}
