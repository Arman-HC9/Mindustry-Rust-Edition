// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemDynamic.java

use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::type_::item_stack::ItemStack;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `Func<Building, ItemStack[]>`
pub type BuildingItemStacks = Rc<dyn Fn(&dyn Buildingc) -> Vec<ItemStack>>;

/// `ConsumeItemDynamic`
pub struct ConsumeItemDynamic {
    pub consume: Consume,
    pub items: BuildingItemStacks,
}

impl ConsumeItemDynamic {
    /// `ConsumeItemDynamic(Func<T, ItemStack[]> items)`
    pub fn new(items: BuildingItemStacks) -> ConsumeItemDynamic {
        ConsumeItemDynamic { consume: Consume::new(), items }
    }
}

impl ConsumeT for ConsumeItemDynamic {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        use crate::world::meta::stat_values::StatValues;
        use arc_core::scene::element::ElementExt;
        let me = crate::world::consumers::consume::static_ref(self);
        let current: std::rc::Rc<std::cell::RefCell<Vec<crate::type_::item_stack::ItemStack>>> = std::rc::Rc::new(std::cell::RefCell::new((me.items)(&**build)));
        let (b1, cur, tw) = (build.clone(), current.clone(), std::rc::Rc::downgrade(table));
        table.table_cons(move |cont| {
            let cw = std::rc::Rc::downgrade(cont);
            let b2 = b1.clone();
            let rebuild = move |cont: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                cont.clear_children();
                let mut i = 0;
                for stack in (me.items)(&*b2) {
                    let (b3, item, amount) = (b2.clone(), stack.item, stack.amount);
                    let m = me.consume.mult(&*b2);
                    cont.add(ReqImage::new(
                        StatValues::stack_content(item, arc_core::rt::java::math_round_f(amount as f32 * m)),
                        std::rc::Rc::new(move || b3.items().as_ref().is_some_and(|it| it.has_amount(item, arc_core::rt::java::math_round_f(amount as f32 * me.consume.mult(&*b3))))),
                    ))
                    .pad_right(8.0)
                    .left();
                    i += 1;
                    if i % 4 == 0 {
                        cont.row();
                    }
                }
            };
            if let Some(t) = tw.upgrade() {
                let (b4, cur2, cw2) = (b1.clone(), cur.clone(), cw.clone());
                let rebuild2 = std::rc::Rc::new(rebuild.clone());
                t.update(std::rc::Rc::new(move || {
                    let now = (me.items)(&*b4);
                    let changed = {
                        let c = cur2.borrow();
                        c.len() != now.len() || c.iter().zip(now.iter()).any(|(a, b)| !std::ptr::eq(a.item, b.item) || a.amount != b.amount)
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

    fn apply(&'static self, block: &'static dyn BlockT) {
        block.has_items.set(true);
        block.accepts_items.set(true);
    }

    fn trigger(&self, build: &dyn Buildingc) {
        let mult = self.consume.mult(build);
        for stack in (self.items)(build) {
            build.items().as_mut().expect("NullPointerException: items").remove(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * mult));
        }
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let stacks = (self.items)(build);
        let mult = self.consume.mult(build);
        if build.consume_trigger_valid() || build.items().as_ref().expect("NullPointerException: items").has_stacks_mult(&stacks, mult) {
            1.0
        } else {
            0.0
        }
    }
}
