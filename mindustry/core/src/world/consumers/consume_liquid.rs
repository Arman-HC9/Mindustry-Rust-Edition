// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeLiquid.java

use crate::ctype::content::same;
use crate::gen_::Buildingc;
use crate::type_::liquid::LiquidT;
use crate::world::block::BlockT;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_liquid_base::{ConsumeLiquidBase, ConsumeLiquidBaseT};

/// `ConsumeLiquid`
pub struct ConsumeLiquid {
    pub consume_liquid_base: ConsumeLiquidBase,
    pub liquid: std::cell::Cell<Option<&'static dyn LiquidT>>,
}

impl ConsumeLiquid {
    /// `ConsumeLiquid(Liquid liquid, float amount)`
    pub fn new(liquid: &'static dyn LiquidT, amount: f32) -> ConsumeLiquid {
        ConsumeLiquid { consume_liquid_base: ConsumeLiquidBase::new(amount), liquid: std::cell::Cell::new(Some(liquid)) }
    }

    /// `ConsumeLiquid()`: mods. The liquid is null until the fields are read.
    pub fn new_default() -> ConsumeLiquid {
        ConsumeLiquid { consume_liquid_base: ConsumeLiquidBase::new_default(), liquid: std::cell::Cell::new(None) }
    }

    /// `liquid`
    pub fn liquid(&self) -> &'static dyn LiquidT {
        self.liquid.get().expect("NullPointerException: liquid")
    }
}

impl ConsumeT for ConsumeLiquid {
    crate::consume_base!(consume_liquid_base.consume);

    fn as_liquid(&self) -> Option<&ConsumeLiquid> {
        Some(self)
    }

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        let (b2, liquid) = (build.clone(), self.liquid());
        table
            .add(ReqImage::new_region(&crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liquid).ui_icon.borrow().clone().unwrap_or_default(), std::rc::Rc::new(move || b2.liquids().as_ref().is_some_and(|l| l.get(liquid) > 0.0))))
            .size(crate::vars::Vars::iconMed)
            .top()
            .left();
    }

    fn display(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let booster = self.consume_liquid_base.consume.booster.get();
        stats.add(if booster { Stat::booster() } else { Stat::input() }, StatValues::liquid(self.liquid(), self.consume_liquid_base.amount.get() * 60.0, true));
    }

    fn as_liquid_base(&self) -> Option<&dyn ConsumeLiquidBaseT> {
        Some(self)
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        self.consume_liquid_base.apply_base(block);
        let mut filter = block.liquid_filter.borrow_mut();
        if (self.liquid().id.get() as usize) < filter.len() {
            filter[self.liquid().id.get() as usize] = true;
        }
    }

    fn update(&self, build: &dyn Buildingc) {
        let amount = self.consume_liquid_base.amount.get() * build.edelta() * self.consume_liquid_base.consume.mult(build);
        build.liquids().as_mut().expect("NullPointerException: liquids").remove(self.liquid(), amount);
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let ed = build.edelta() * build.efficiency_scale();
        if ed <= 0.00000001 {
            return 0.0;
        }
        // there can be more liquid than necessary, so cap at 1
        let have = build.liquids().as_ref().expect("NullPointerException: liquids").get(self.liquid());
        arc_core::math::mathf::java_fmin(have / (self.consume_liquid_base.amount.get() * ed * self.consume_liquid_base.consume.mult(build)), 1.0)
    }
}

impl ConsumeLiquidBaseT for ConsumeLiquid {
    fn liquid_base(&self) -> &ConsumeLiquidBase {
        &self.consume_liquid_base
    }

    fn consumes(&self, liquid: &'static dyn LiquidT) -> bool {
        same(liquid, self.liquid())
    }
}
