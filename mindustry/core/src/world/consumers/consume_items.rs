// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItems.java

use crate::gen_::Buildingc;
use crate::type_::item_stack::ItemStack;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `ConsumeItems`
pub struct ConsumeItems {
    pub consume: Consume,
    pub items: std::cell::RefCell<Vec<ItemStack>>,
}

impl ConsumeItems {
    /// `ConsumeItems(ItemStack[] items)`
    pub fn new(items: Vec<ItemStack>) -> ConsumeItems {
        ConsumeItems { consume: Consume::new(), items: std::cell::RefCell::new(items) }
    }

    /// Mods.
    pub fn new_default() -> ConsumeItems {
        Self::new(ItemStack::empty.to_vec())
    }
}

impl ConsumeT for ConsumeItems {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        use crate::world::meta::stat_values::StatValues;
        let me = crate::world::consumers::consume::static_ref(self);
        let items = self.items.borrow().clone();
        let build = build.clone();
        table
            .table_cons(move |c| {
                let mut i = 0;
                for stack in items {
                    let (b2, item, amount) = (build.clone(), stack.item, stack.amount);
                    let m = me.consume.mult(&*build);
                    c.add(ReqImage::new(
                        StatValues::stack_content(item, arc_core::rt::java::math_round_f(amount as f32 * m)),
                        std::rc::Rc::new(move || b2.items().as_ref().is_some_and(|it| it.has_amount(item, arc_core::rt::java::math_round_f(amount as f32 * me.consume.mult(&*b2))))),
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
        let booster = self.consume.booster.get();
        let v = if stats.time_period < 0.0 { StatValues::items_stacks(self.items.borrow().clone()) } else { StatValues::items_period(stats.time_period, self.items.borrow().clone()) };
        stats.add(if booster { Stat::booster() } else { Stat::input() }, v);
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        block.has_items.set(true);
        block.accepts_items.set(true);
        let mut filter = block.item_filter.borrow_mut();
        for stack in self.items.borrow().iter() {
            if (stack.item.id.get() as usize) < filter.len() {
                filter[stack.item.id.get() as usize] = true;
            }
        }
    }

    fn trigger(&self, build: &dyn Buildingc) {
        let mult = self.consume.mult(build);
        for stack in self.items.borrow().iter() {
            build.items().as_mut().expect("NullPointerException: items").remove(stack.item, arc_core::rt::java::math_round_f(stack.amount as f32 * mult));
        }
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let mult = self.consume.mult(build);
        if build.consume_trigger_valid() || build.items().as_ref().expect("NullPointerException: items").has_stacks_mult(&self.items.borrow(), mult) {
            1.0
        } else {
            0.0
        }
    }
}
