// port of: Mindustry-160.8/core/src/mindustry/maps/filters/DistortFilter.java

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

/// `DistortFilter`
#[derive(Clone)]
pub struct DistortFilter {
    pub base: GenerateFilterBase,
    pub scl: Cell<f32>,
    pub mag: Cell<f32>,
}

impl Default for DistortFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl DistortFilter {
    /// `DistortFilter()`
    pub fn new() -> DistortFilter {
        DistortFilter {
            base: GenerateFilterBase::default(),
            scl: Cell::new(40.0),
            mag: Cell::new(5.0),
        }
    }
}

impl GenerateFilterT for DistortFilter {
    crate::generate_filter_base!(DistortFilter);
    crate::filter_json_fields!("scl" => scl: f32, "mag" => mag: f32);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("scale", move || a.scl.get(), move |v| b.scl.set(v), 1.0, 200.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("mag", move || a.mag.get(), move |v| b.mag.set(v), 0.5, 100.0)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockTendrils
    }

    fn is_buffered(&self) -> bool {
        true
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let seed = self.base.seed.get();
        let (scl, mag) = (self.scl.get(), self.mag.get());
        let tile = input.tile(input.x as f32 + noise_in(seed, input, scl, mag) - mag / 2.0, input.y as f32 + noise_offset(seed, 1, input, scl, mag) - mag / 2.0);

        input.floor = tile.floor.get();
        if !tile.block().synthetic() && !input.block.synthetic() {
            input.block = tile.block();
        }
        input.overlay = tile.overlay.get();
    }
}
