// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeLiquidsDynamic.java

use std::rc::Rc;

use arc_core::math::mathf::java_fmin;

use crate::gen_::Buildingc;
use crate::type_::liquid_stack::LiquidStack;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `Func<Building, LiquidStack[]>`
pub type BuildingLiquidStacks = Rc<dyn Fn(&dyn Buildingc) -> Vec<LiquidStack>>;

/// `ConsumeLiquidsDynamic`
pub struct ConsumeLiquidsDynamic {
    pub consume: Consume,
    pub liquids: BuildingLiquidStacks,
}

impl ConsumeLiquidsDynamic {
    /// `ConsumeLiquidsDynamic(Func<T, LiquidStack[]> liquids)`
    pub fn new(liquids: BuildingLiquidStacks) -> ConsumeLiquidsDynamic {
        ConsumeLiquidsDynamic { consume: Consume::new(), liquids }
    }
}

impl ConsumeT for ConsumeLiquidsDynamic {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        use arc_core::scene::element::ElementExt;
        let me = crate::world::consumers::consume::static_ref(self);
        let cur: std::rc::Rc<std::cell::RefCell<Vec<crate::type_::liquid_stack::LiquidStack>>> = std::rc::Rc::new(std::cell::RefCell::new((me.liquids)(&**build)));
        let (b1, tw) = (build.clone(), std::rc::Rc::downgrade(table));
        table.table_cons(move |cont| {
            let b2 = b1.clone();
            let rebuild = move |cont: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                cont.clear_children();
                let mut i = 0;
                for stack in (me.liquids)(&*b2) {
                    let (b3, liquid) = (b2.clone(), stack.liquid);
                    cont.add(ReqImage::new_region(&crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liquid).ui_icon.borrow().clone().unwrap_or_default(), std::rc::Rc::new(move || b3.liquids().as_ref().is_some_and(|l| l.get(liquid) > 0.0))))
                        .size(crate::vars::Vars::iconMed)
                        .pad_right(8.0);
                    i += 1;
                    if i % 4 == 0 {
                        cont.row();
                    }
                }
            };
            if let Some(t) = tw.upgrade() {
                let (b4, cur2, cw2) = (b1.clone(), cur.clone(), std::rc::Rc::downgrade(cont));
                let rebuild2 = std::rc::Rc::new(rebuild.clone());
                t.update(std::rc::Rc::new(move || {
                    let now = (me.liquids)(&*b4);
                    let changed = {
                        let c = cur2.borrow();
                        c.len() != now.len() || c.iter().zip(now.iter()).any(|(a, b)| !std::ptr::addr_eq(a.liquid as *const dyn crate::type_::liquid::LiquidT, b.liquid as *const dyn crate::type_::liquid::LiquidT) || a.amount != b.amount)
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
        block.has_liquids.set(true);
    }

    fn update(&self, build: &dyn Buildingc) {
        let mult = self.consume.mult(build);
        for stack in (self.liquids)(build) {
            let amount = stack.amount * build.edelta() * mult;
            build.liquids().as_mut().expect("NullPointerException: liquids").remove(stack.liquid, amount);
        }
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let ed = build.edelta();
        if ed <= 0.00000001 {
            return 0.0;
        }
        let mut min = 1.0f32;
        for stack in (self.liquids)(build) {
            let have = build.liquids().as_ref().expect("NullPointerException: liquids").get(stack.liquid);
            min = java_fmin(have / (stack.amount * ed * self.consume.mult(build)), min);
        }
        min
    }
}
