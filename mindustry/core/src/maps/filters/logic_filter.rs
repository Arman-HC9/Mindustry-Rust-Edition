// port of: Mindustry-160.8/core/src/mindustry/maps/filters/LogicFilter.java


#![allow(unused_imports)]

use std::cell::{Cell, RefCell};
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
    pub code: RefCell<Option<String>>,
    pub loop_: Cell<bool>,
}

impl Default for LogicFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl LogicFilter {
    /// max available execution for logic filter
    /// `maxInstructionsExecution`
    pub const maxInstructionsExecution: i32 = 500 * 500 * 25;

    /// `LogicFilter()`
    pub fn new() -> LogicFilter {
        LogicFilter {
            base: GenerateFilterBase::default(),
            code: RefCell::new(None),
            loop_: Cell::new(false),
        }
    }
}

impl GenerateFilterT for LogicFilter {
    crate::generate_filter_base!(LogicFilter);
    crate::filter_json_fields!("code" => code: string, "loop" => loop_: bool);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        let this = self;
        vec![
            {
                let a = this.clone();
                FilterOption::custom(move |table| {
                    let a = a.clone();
                    table
                        .button_cons(
                            |b| {
                                b.image(Some(crate::gen_::Icon::pencil())).size(crate::vars::Vars::iconSmall);
                            },
                            Rc::new(move || {
                                let dialog = crate::vars::Vars::ui().logic.borrow().clone();
                                let Some(dialog) = dialog else { return };
                                let code = a.code.borrow().clone().unwrap_or_default();
                                let a = a.clone();
                                dialog.show(&code, Vec::new(), None, true, Rc::new(move |code: String| *a.code.borrow_mut() = Some(code)));
                            }),
                        )
                        .pad(4.0)
                        .margin(12.0);

                    table.add_str("@filter.option.code");
                })
            },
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
        // this updates map width/height global variables
        crate::vars::Vars::logic_vars().update();

        let code = self.code.borrow().clone();
        crate::logic::l_executor::LExecutor::run_logic_script_full(code.as_deref(), Self::maxInstructionsExecution, self.loop_.get());
    }
}
