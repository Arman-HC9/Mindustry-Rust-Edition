// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeLiquids.java

use arc_core::math::mathf::java_fmin;

use crate::gen_::Buildingc;
use crate::type_::liquid_stack::LiquidStack;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `ConsumeLiquids`
pub struct ConsumeLiquids {
    pub consume: Consume,
    pub liquids: std::cell::RefCell<Vec<LiquidStack>>,
}

impl ConsumeLiquids {
    /// `ConsumeLiquids(LiquidStack[] liquids)`
    pub fn new(liquids: Vec<LiquidStack>) -> ConsumeLiquids {
        ConsumeLiquids { consume: Consume::new(), liquids: std::cell::RefCell::new(liquids) }
    }

    /// Mods.
    pub fn new_default() -> ConsumeLiquids {
        Self::new(LiquidStack::empty.to_vec())
    }
}

impl ConsumeT for ConsumeLiquids {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        let liquids = self.liquids.borrow().clone();
        let build = build.clone();
        table
            .table_cons(move |c| {
                let mut i = 0;
                for stack in liquids {
                    let (b2, liquid) = (build.clone(), stack.liquid);
                    c.add(ReqImage::new_region(&crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liquid).ui_icon.borrow().clone().unwrap_or_default(), std::rc::Rc::new(move || b2.liquids().as_ref().is_some_and(|l| l.get(liquid) > 0.0))))
                        .size(crate::vars::Vars::iconMed)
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
        stats.add(if booster { Stat::booster() } else { Stat::input() }, StatValues::liquids_per_second(1.0, true, self.liquids.borrow().clone()));
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        block.has_liquids.set(true);
        let mut filter = block.liquid_filter.borrow_mut();
        for stack in self.liquids.borrow().iter() {
            if (stack.liquid.id.get() as usize) < filter.len() {
                filter[stack.liquid.id.get() as usize] = true;
            }
        }
    }

    fn update(&self, build: &dyn Buildingc) {
        let mult = self.consume.mult(build);
        for stack in self.liquids.borrow().iter() {
            let amount = stack.amount * build.edelta() * mult;
            build.liquids().as_mut().expect("NullPointerException: liquids").remove(stack.liquid, amount);
        }
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let mult = self.consume.mult(build);
        let ed = build.edelta() * build.efficiency_scale();
        if ed <= 0.00000001 {
            return 0.0;
        }
        let mut min = 1.0f32;
        for stack in self.liquids.borrow().iter() {
            let have = build.liquids().as_ref().expect("NullPointerException: liquids").get(stack.liquid);
            min = java_fmin(have / (stack.amount * ed * mult), min);
        }
        min
    }
}
