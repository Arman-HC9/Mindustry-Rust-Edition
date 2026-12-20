// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumePayloadDynamic.java

use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::type_::payload_stack::PayloadStack;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `Func<Building, Seq<PayloadStack>>`
pub type BuildingPayloadStacks = Rc<dyn Fn(&dyn Buildingc) -> Vec<PayloadStack>>;

/// `ConsumePayloadDynamic`
pub struct ConsumePayloadDynamic {
    pub consume: Consume,
    pub payloads: BuildingPayloadStacks,
}

impl ConsumePayloadDynamic {
    /// `ConsumePayloadDynamic(Func<T, Seq<PayloadStack>> payloads)`
    pub fn new(payloads: BuildingPayloadStacks) -> ConsumePayloadDynamic {
        ConsumePayloadDynamic { consume: Consume::new(), payloads }
    }
}

impl ConsumeT for ConsumePayloadDynamic {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        use crate::world::meta::stat_values::StatValues;
        use arc_core::scene::element::ElementExt;
        let me = crate::world::consumers::consume::static_ref(self);
        let (b1, tw) = (build.clone(), std::rc::Rc::downgrade(table));
        let cur: std::rc::Rc<std::cell::RefCell<Vec<crate::type_::payload_stack::PayloadStack>>> = std::rc::Rc::new(std::cell::RefCell::new((me.payloads)(&**build)));
        table.table_cons(move |cont| {
            let b2 = b1.clone();
            let rebuild = move |cont: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                let pay = (me.payloads)(&*b2);
                cont.clear_children();
                let b3 = b2.clone();
                cont.table_cons(move |c| {
                    for (i, stack) in pay.iter().enumerate() {
                        let (b4, item, amount) = (b3.clone(), stack.item, stack.amount);
                        let m = me.consume.mult(&*b3);
                        c.add(ReqImage::new(
                            StatValues::stack_content(item, arc_core::rt::java::math_round_f(amount as f32 * m)),
                            std::rc::Rc::new(move || b4.get_payloads().is_some_and(|inv| inv.contains_amount(item, arc_core::rt::java::math_round_f(amount as f32 * me.consume.mult(&*b4))))),
                        ))
                        .pad_right(8.0);
                        if (i + 1) % 4 == 0 {
                            c.row();
                        }
                    }
                })
                .left();
            };
            if let Some(t) = tw.upgrade() {
                let (b4, cur2, cw2) = (b1.clone(), cur.clone(), std::rc::Rc::downgrade(cont));
                let rebuild2 = std::rc::Rc::new(rebuild.clone());
                t.update(std::rc::Rc::new(move || {
                    let now = (me.payloads)(&*b4);
                    let changed = {
                        let c = cur2.borrow();
                        c.len() != now.len() || c.iter().zip(now.iter()).any(|(a, b)| !std::ptr::addr_eq(a.item as *const dyn crate::ctype::unlockable_content::UnlockableT, b.item as *const dyn crate::ctype::unlockable_content::UnlockableT) || a.amount != b.amount)
                    };
                    if changed {
                        if let Some(cont) = cw2.upgrade() {
                            rebuild2(&cont);
                        }
                        *cur2.borrow_mut() = now;
                    }
                }));
            }
            rebuild(cont);
        });
    }

    fn display(&self, _stats: &mut crate::world::meta::stats::Stats) {
        // needs to be implemented by the block itself, not enough info to display here
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let mult = self.consume.mult(build);
        let pay = (self.payloads)(build);
        let pays = build.get_payloads().expect("NullPointerException: payloads");
        for stack in pay.iter() {
            if !pays.contains_amount(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * mult)) {
                return 0.0;
            }
        }
        1.0
    }

    fn trigger(&self, build: &dyn Buildingc) {
        let mult = self.consume.mult(build);
        let pay = (self.payloads)(build);
        let pays = build.get_payloads().expect("NullPointerException: payloads");
        for stack in pay.iter() {
            pays.remove_amount(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * mult));
        }
    }
}
