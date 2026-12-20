// port of: Mindustry-160.8/core/src/mindustry/maps/filters/TerrainFilter.java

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

/// `TerrainFilter`
#[derive(Clone)]
pub struct TerrainFilter {
    pub base: GenerateFilterBase,
    pub scl: Cell<f32>,
    pub threshold: Cell<f32>,
    pub octaves: Cell<f32>,
    pub falloff: Cell<f32>,
    pub magnitude: Cell<f32>,
    pub circle_scl: Cell<f32>,
    pub tilt: Cell<f32>,
    pub floor: Cell<&'static dyn crate::world::block::BlockT>,
    pub block: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for TerrainFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TerrainFilter {
    /// `TerrainFilter()`
    pub fn new() -> TerrainFilter {
        TerrainFilter {
            base: GenerateFilterBase::default(),
            scl: Cell::new(40.0),
            threshold: Cell::new(0.9),
            octaves: Cell::new(3.0),
            falloff: Cell::new(0.5),
            magnitude: Cell::new(1.0),
            circle_scl: Cell::new(2.1),
            tilt: Cell::new(0.0),
            floor: Cell::new(Blocks::air()),
            block: Cell::new(Blocks::stone_wall()),
        }
    }
}

impl GenerateFilterT for TerrainFilter {
    crate::generate_filter_base!(TerrainFilter);
    crate::filter_json_fields!("scl" => scl: f32, "threshold" => threshold: f32, "octaves" => octaves: f32, "falloff" => falloff: f32, "magnitude" => magnitude: f32, "circleScl" => circle_scl: f32, "tilt" => tilt: f32, "floor" => floor: block, "block" => block: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("scale", move || a.scl.get(), move |v| b.scl.set(v), 1.0, 500.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("mag", move || a.magnitude.get(), move |v| b.magnitude.set(v), 0.0, 2.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("threshold", move || a.threshold.get(), move |v| b.threshold.set(v), 0.0, 1.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("circle-scale", move || a.circle_scl.get(), move |v| b.circle_scl.set(v), 0.0, 3.0)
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
                FilterOption::block("floor", move || a.floor.get(), move |v| b.floor.set(v), filter_option::floors_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("wall", move || a.block.get(), move |v| b.block.set(v), filter_option::walls_only)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockStoneWall
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let noise = noise_xy(self.base.seed.get(), input.x as f32, input.y as f32 + input.x as f32 * self.tilt.get(), self.scl.get(), self.magnitude.get(), self.octaves.get(), self.falloff.get())
            + arc_core::math::mathf::Mathf::dst(input.x as f32 / input.width as f32, input.y as f32 / input.height as f32, 0.5, 0.5) * self.circle_scl.get();

        if !same(self.floor.get(), Blocks::air()) {
            input.floor = self.floor.get();
        }

        if noise >= self.threshold.get() {
            input.block = self.block.get();
        }
    }
}
