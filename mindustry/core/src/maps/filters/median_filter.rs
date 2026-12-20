// port of: Mindustry-160.8/core/src/mindustry/maps/filters/MedianFilter.java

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

/// `MedianFilter`
#[derive(Clone)]
pub struct MedianFilter {
    pub base: GenerateFilterBase,
    pub radius: Cell<f32>,
    pub percentile: Cell<f32>,
}

impl Default for MedianFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl MedianFilter {
    /// `MedianFilter()`
    pub fn new() -> MedianFilter {
        MedianFilter {
            base: GenerateFilterBase::default(),
            radius: Cell::new(2.0),
            percentile: Cell::new(0.5),
        }
    }
}

impl GenerateFilterT for MedianFilter {
    crate::generate_filter_base!(MedianFilter);
    crate::filter_json_fields!("radius" => radius: f32, "percentile" => percentile: f32);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("radius", move || a.radius.get(), move |v| b.radius.set(v), 1.0, 10.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("percentile", move || a.percentile.get(), move |v| b.percentile.set(v), 0.0, 1.0)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockSporePine
    }

    fn is_buffered(&self) -> bool {
        true
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let rad = self.radius.get() as i32;
        let mut blocks: Vec<i32> = Vec::new();
        let mut floors: Vec<i32> = Vec::new();

        for x in -rad..=rad {
            for y in -rad..=rad {
                if arc_core::math::mathf::Mathf::dst2_origin(x as f32, y as f32) > (rad * rad) as f32 {
                    continue;
                }

                let tile = input.tile((input.x + x) as f32, (input.y + y) as f32);
                blocks.push(tile.block().id.get() as i32);
                floors.push(tile.floor.get().id.get() as i32);
            }
        }

        floors.sort_unstable();
        blocks.sort_unstable();

        let percentile = self.percentile.get();
        let content = crate::vars::Vars::content();
        let floor = floors[((floors.len() as f32 * percentile) as i32).min(floors.len() as i32 - 1) as usize];
        let block = blocks[((blocks.len() as f32 * percentile) as i32).min(blocks.len() as i32 - 1) as usize];

        input.floor = content.block(floor);
        if !content.block(block).synthetic() && !input.block.synthetic() {
            input.block = content.block(block);
        }
    }
}
