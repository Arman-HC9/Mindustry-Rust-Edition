// port of: Mindustry-160.8/core/src/mindustry/maps/filters/ClearFilter.java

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

/// `ClearFilter`
#[derive(Clone)]
pub struct ClearFilter {
    pub base: GenerateFilterBase,
    pub target: Cell<&'static dyn crate::world::block::BlockT>,
    pub replace: Cell<&'static dyn crate::world::block::BlockT>,
    pub ignore: Cell<&'static dyn crate::world::block::BlockT>,
}

impl Default for ClearFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl ClearFilter {
    /// `ClearFilter()`
    pub fn new() -> ClearFilter {
        ClearFilter {
            base: GenerateFilterBase::default(),
            target: Cell::new(Blocks::stone()),
            replace: Cell::new(Blocks::air()),
            ignore: Cell::new(Blocks::air()),
        }
    }
}

impl GenerateFilterT for ClearFilter {
    crate::generate_filter_base!(ClearFilter);
    crate::filter_json_fields!("target" => target: block, "replace" => replace: block, "ignore" => ignore: block);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("target", move || a.target.get(), move |v| b.target.set(v), filter_option::any_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("replacement", move || a.replace.get(), move |v| b.replace.set(v), filter_option::any_optional)
            },
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::block("ignore", move || a.ignore.get(), move |v| b.ignore.set(v), filter_option::any_optional)
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockSnow
    }

    fn apply_input(&self, input: &mut GenerateInput) {
        let air = Blocks::air();
        let (target, replace, ignore) = (self.target.get(), self.replace.get(), self.ignore.get());
        if !same(ignore, air) && (same(input.block, ignore) || same(input.floor, ignore) || same(input.overlay, ignore)) {
            return;
        }

        if same(input.block, target) || same(input.floor, target) || (target.is_overlay() && same(input.overlay, target)) {
            // special case: when air is the result, replace only the overlay or wall
            if same(replace, air) {
                if same(input.overlay, target) {
                    input.overlay = air;
                } else {
                    input.block = air;
                }
            } else if replace.is_overlay() {
                // replace the best match based on type
                input.overlay = replace;
            } else if replace.is_floor() {
                input.floor = replace;
            } else {
                input.block = replace;
            }
        }
    }
}
