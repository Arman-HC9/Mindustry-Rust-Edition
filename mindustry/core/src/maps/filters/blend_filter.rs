// port of: Mindustry-160.8/core/src/mindustry/maps/filters/BlendFilter.java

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

/// `BlendFilter`
#[derive(Clone)]
pub struct BlendFilter {
    pub base: GenerateFilterBase,
    pub radius: Cell<f32>,
    pub block: Cell<&'static dyn crate::world::block::BlockT>,
    pub floor: Cell<&'static dyn crate::world::block::BlockT>,
    pub ignore: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for BlendFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl BlendFilter {
    /// `BlendFilter()`
    pub fn new() -> BlendFilter {
        BlendFilter {
            base: GenerateFilterBase::default(),
            radius: Cell::new(2.0),
            block: Cell::new(Blocks::sand()),
            floor: Cell::new(Blocks::sand_water()),
            ignore: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for BlendFilter {
    crate::generate_filter_base!(BlendFilter);
    crate::filter_json_fields!("radius" => radius: f32, "block" => block: block, "floor" => floor: block, "ignore" => ignore: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::slider("radius", move || a.radius.get(), move |v| b.radius.set(v), 1.0, 10.0)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("block", move || a.block.get(), move |v| b.block.set(v), filter_option::any_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("floor", move || a.floor.get(), move |v| b.floor.set(v), filter_option::any_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("ignore", move || a.ignore.get(), move |v| b.ignore.set(v), filter_option::any_optional)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockSandFloor
    }

    fn is_buffered(&self) -> bool {
        true
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let (block, floor, ignore) = (self.block.get(), self.floor.get(), self.ignore.get());
        if same(input.floor, block) || same(block, Blocks::air()) || same(input.floor, ignore) || (!floor.is_floor() && (same(input.block, block) || same(input.block, ignore))) {
            return;
        }

        let rad = self.radius.get() as i32;
        let mut found = false;

        'outer: for x in -rad..=rad {
            for y in -rad..=rad {
                if x * x + y * y > rad * rad {
                    continue;
                }
                let tile = input.tile((input.x + x) as f32, (input.y + y) as f32);

                if same(tile.floor.get(), block) || same(tile.block(), block) || same(tile.overlay.get(), block) {
                    found = true;
                    break 'outer;
                }
            }
        }

        if found {
            if !floor.is_floor() {
                input.block = floor;
            } else {
                input.floor = floor;
            }
        }
    }
}
