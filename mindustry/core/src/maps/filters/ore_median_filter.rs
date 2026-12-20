// port of: Mindustry-160.8/core/src/mindustry/maps/filters/OreMedianFilter.java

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

/// `OreMedianFilter`
#[derive(Clone)]
pub struct OreMedianFilter {
    pub base: GenerateFilterBase,
    pub radius: Cell<f32>,
    pub percentile: Cell<f32>,
}

impl Default for OreMedianFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl OreMedianFilter {
    /// `OreMedianFilter()`
    pub fn new() -> OreMedianFilter {
        OreMedianFilter {
            base: GenerateFilterBase::default(),
            radius: Cell::new(2.0),
            percentile: Cell::new(0.5),
        }
    }
}

impl GenerateFilterT for OreMedianFilter {
    crate::generate_filter_base!(OreMedianFilter);
    crate::filter_json_fields!("radius" => radius: f32, "percentile" => percentile: f32);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("radius", move || a.radius.get(), move |v| b.radius.set(v), 1.0, 12.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("percentile", move || a.percentile.get(), move |v| b.percentile.set(v), 0.0, 1.0)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockOreLead
    }

    fn is_buffered(&self) -> bool {
        true
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let spawn = Blocks::spawn();
        if same(input.overlay, spawn) {
            return;
        }

        let cx = (input.x / 2) * 2;
        let cy = (input.y / 2) * 2;
        if !same(input.overlay, Blocks::air()) {
            let t = |x: i32, y: i32| input.tile(x as f32, y as f32);
            let o = input.overlay;
            if !(same(t(cx + 1, cy).overlay.get(), o)
                && same(t(cx, cy).overlay.get(), o)
                && same(t(cx + 1, cy + 1).overlay.get(), o)
                && same(t(cx, cy + 1).overlay.get(), o)
                && !t(cx + 1, cy).block().is_static()
                && !t(cx, cy).block().is_static()
                && !t(cx + 1, cy + 1).block().is_static()
                && !t(cx, cy + 1).block().is_static())
            {
                input.overlay = Blocks::air();
            }
        }

        let rad = self.radius.get() as i32;
        let mut blocks: Vec<i32> = Vec::new();
        for x in -rad..=rad {
            for y in -rad..=rad {
                if arc_core::math::mathf::Mathf::dst2_origin(x as f32, y as f32) > (rad * rad) as f32 {
                    continue;
                }

                let tile = input.tile((input.x + x) as f32, (input.y + y) as f32);
                if !same(tile.overlay.get(), spawn) {
                    blocks.push(tile.overlay.get().id.get() as i32);
                }
            }
        }

        blocks.sort_unstable();

        let index = ((blocks.len() as f32 * self.percentile.get()) as i32).min(blocks.len() as i32 - 1);
        let overlay = *blocks.get(index as usize).unwrap_or_else(|| panic!("IndexOutOfBoundsException: index {index}"));
        input.overlay = crate::vars::Vars::content().block(overlay);
    }
}
