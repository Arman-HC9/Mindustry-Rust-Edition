// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumePayloads.java

use crate::gen_::Buildingc;
use crate::type_::payload_stack::PayloadStack;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `ConsumePayloads`
pub struct ConsumePayloads {
    pub consume: Consume,
    pub payloads: std::cell::RefCell<Vec<PayloadStack>>,
}

impl ConsumePayloads {
    /// `ConsumePayloads(Seq<PayloadStack> payloads)`
    pub fn new(payloads: Vec<PayloadStack>) -> ConsumePayloads {
        ConsumePayloads { consume: Consume::new(), payloads: std::cell::RefCell::new(payloads) }
    }

    /// Mods.
    pub fn new_default() -> ConsumePayloads {
        Self::new(Vec::new())
    }
}

impl ConsumeT for ConsumePayloads {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        use crate::world::meta::stat_values::StatValues;
        let me = crate::world::consumers::consume::static_ref(self);
        let payloads = self.payloads.borrow().clone();
        let build = build.clone();
        table
            .table_cons(move |c| {
                let mut i = 0;
                for stack in payloads {
                    let (b2, item, amount) = (build.clone(), stack.item, stack.amount);
                    let m = me.consume.mult(&*build);
                    c.add(ReqImage::new(
                        StatValues::stack_content(item, arc_core::rt::java::math_round_f(amount as f32 * m)),
                        std::rc::Rc::new(move || b2.get_payloads().is_some_and(|inv| inv.contains_amount(item, arc_core::rt::java::math_round_f(amount as f32 * me.consume.mult(&*b2))))),
                    ))
                    .pad_right(8.0);
                    i += 1;
                    if i % 4 == 0 {
                        c.row();
                    }
                }
            })
            .left();
    }

    fn display(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        for stack in self.payloads.borrow().iter() {
            let stack = *stack;
            stats.add(Stat::input(), std::rc::Rc::new(move |t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                t.add(StatValues::stack_content(stack.item, stack.amount));
                t.add_str(&crate::ctype::unlockable_content::UnlockableExt::unlockable_part(stack.item).localized_name.borrow()).pad_left(4.0).pad_right(4.0);
            }));
        }
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let mult = self.consume.mult(build);
        let pays = build.get_payloads().expect("NullPointerException: payloads");
        for stack in self.payloads.borrow().iter() {
            if !pays.contains_amount(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * mult)) {
                return 0.0;
            }
        }
        1.0
    }

    fn trigger(&self, build: &dyn Buildingc) {
        let mult = self.consume.mult(build);
        let pays = build.get_payloads().expect("NullPointerException: payloads");
        for stack in self.payloads.borrow().iter() {
            pays.remove_amount(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * mult));
        }
    }
}
