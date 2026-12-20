// port of: Mindustry-160.8/core/src/mindustry/maps/filters/LogicFilter.java

// PORT-INCOMPLETE: the field `code` (String, edited by the logic dialog: the custom FilterOption), apply
// (LExecutor, GlobalVars).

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

/// `LogicFilter`
#[derive(Clone)]
pub struct LogicFilter {
    pub base: GenerateFilterBase,
    pub loop_: Cell<bool>,
}

impl Default for LogicFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl LogicFilter {
    /// `LogicFilter()`
    pub fn new() -> LogicFilter {
        LogicFilter {
            base: GenerateFilterBase::default(),
            loop_: Cell::new(false),
        }
    }
}

impl GenerateFilterT for LogicFilter {
    crate::generate_filter_base!(LogicFilter);
    crate::filter_json_fields!("loop" => loop_: bool);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let (a, b) = (this.clone(), this.clone());
                FilterOption::toggle("loop", move || a.loop_.get(), move |v| b.loop_.set(v))
            },
        ]
    }

    fn icon(&self) -> u16 {
        crate::gen_::Iconc::blockMicroProcessor
    }

    fn is_post(&self) -> bool {
        true
    }

    fn apply(&self, _tiles: &crate::world::tiles::Tiles, _input: &mut GenerateInput) {
        // PORT-INCOMPLETE: logicVars.update(); LExecutor.runLogicScript(code, maxInstructionsExecution, loop);
    }
}
