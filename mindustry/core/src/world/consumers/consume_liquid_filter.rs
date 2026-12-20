// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeLiquidFilter.java

//! Port notes: like `ConsumeItemFilter`, the subclasses implement `ConsumeLiquidFilterT` and inherit the methods
//! through `consume_liquid_filter_methods!`.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::mathf::java_fmin;

use crate::gen_::Buildingc;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_liquid_base::{ConsumeLiquidBase, ConsumeLiquidBaseT};

/// `Boolf<Liquid>`
pub type LiquidBoolf = Rc<dyn Fn(&'static dyn LiquidT) -> bool>;

/// `ConsumeLiquidFilter`
pub struct ConsumeLiquidFilter {
    pub consume_liquid_base: ConsumeLiquidBase,
    pub filter: RefCell<LiquidBoolf>,
}

/// The liquid filter consumers.
pub trait ConsumeLiquidFilterT: ConsumeLiquidBaseT {
    fn liquid_filter_part(&self) -> &ConsumeLiquidFilter;

    /// `liquidEfficiencyMultiplier(Liquid liquid)`
    fn liquid_efficiency_multiplier(&self, _liquid: &'static dyn LiquidT) -> f32 {
        1.0
    }

    /// `build(Building build, Table table)`
    fn build_filter(&self, build: &Rc<dyn Buildingc>, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::{multi_req_image::MultiReqImage, req_image::ReqImage};
        let image = MultiReqImage::new();
        let filter = self.liquid_filter_part().filter.borrow().clone();
        for liquid in Vars::content().liquids() {
            if !crate::ctype::unlockable_content::UnlockableExt::is_hidden(liquid) && filter(liquid) {
                let b2 = build.clone();
                let me = crate::world::consumers::consume::static_ref(self).liquid_filter_part() as *const ConsumeLiquidFilter;
                let _ = me;
                let region = crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liquid).ui_icon.borrow().clone().unwrap_or_default();
                let part = crate::world::consumers::consume::static_ref(self.liquid_filter_part());
                image.add_display(ReqImage::new_region(&region, Rc::new(move || part.get_consumed(&*b2).is_some_and(|l| std::ptr::addr_eq(l as *const dyn LiquidT, liquid as *const dyn LiquidT)))));
            }
        }

        table.add(image).size(8.0 * 4.0);
    }

    /// `display(Stats stats)`
    fn display_filter(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let p = self.liquid_filter_part();
        let booster = p.consume_liquid_base.consume.booster.get();
        stats.add(if booster { Stat::booster() } else { Stat::input() }, StatValues::liquids_filter(p.filter.borrow().clone(), p.consume_liquid_base.amount.get() * 60.0, true));
    }
}

impl ConsumeLiquidFilter {
    /// `ConsumeLiquidFilter(Boolf<Liquid> liquid, float amount)`
    pub fn new(liquid: LiquidBoolf, amount: f32) -> ConsumeLiquidFilter {
        ConsumeLiquidFilter { consume_liquid_base: ConsumeLiquidBase::new(amount), filter: RefCell::new(liquid) }
    }

    /// `ConsumeLiquidFilter()`
    pub fn new_default() -> ConsumeLiquidFilter {
        ConsumeLiquidFilter { consume_liquid_base: ConsumeLiquidBase::new_default(), filter: RefCell::new(Rc::new(|_| false)) }
    }

    /// `filter.get(liquid)`
    pub fn test(&self, liquid: &'static dyn LiquidT) -> bool {
        let f = self.filter.borrow().clone();
        f(liquid)
    }

    /// `apply(Block block)`
    pub fn apply_base(&self, block: &'static dyn BlockT) {
        block.has_liquids.set(true);
        for item in Vars::content().liquids() {
            if self.test(item) {
                let mut filter = block.liquid_filter.borrow_mut();
                if (item.id.get() as usize) < filter.len() {
                    filter[item.id.get() as usize] = true;
                }
            }
        }
    }

    /// `update(Building build)`
    pub fn update_base(&self, build: &dyn Buildingc) {
        if let Some(liq) = self.get_consumed(build) {
            let amount = self.consume_liquid_base.amount.get() * build.edelta() * self.consume_liquid_base.consume.mult(build);
            build.liquids().as_mut().expect("NullPointerException: liquids").remove(liq, amount);
        }
    }

    /// `efficiency(Building build)`
    pub fn efficiency_base(&self, build: &dyn Buildingc) -> f32 {
        let liq = self.get_consumed(build);
        let ed = build.edelta();
        if ed <= 0.00000001 {
            return 0.0;
        }
        match liq {
            Some(liq) => {
                let have = build.liquids().as_ref().expect("NullPointerException: liquids").get(liq);
                java_fmin(have / (self.consume_liquid_base.amount.get() * ed * self.consume_liquid_base.consume.mult(build)), 1.0)
            }
            None => 0.0,
        }
    }

    /// `efficiencyMultiplier(Building build)`
    pub fn efficiency_multiplier_base(this: &dyn ConsumeLiquidFilterT, build: &dyn Buildingc) -> f32 {
        match this.liquid_filter_part().get_consumed(build) {
            None => 0.0,
            Some(liq) => this.liquid_efficiency_multiplier(liq),
        }
    }

    /// `getConsumed(Building build)`
    pub fn get_consumed(&self, build: &dyn Buildingc) -> Option<&'static dyn LiquidT> {
        let (current, current_amount) = {
            let l = build.liquids();
            let l = l.as_ref().expect("NullPointerException: liquids");
            (l.current(), l.current_amount())
        };
        if self.test(current) && current_amount > 0.0 {
            return Some(current);
        }

        let liqs = Vars::content().liquids();
        liqs.iter().copied().find(|&liq| self.test(liq) && build.liquids().as_ref().unwrap().get(liq) > 0.0)
    }
}

/// The `ConsumeT` and `ConsumeLiquidBaseT` methods inherited from `ConsumeLiquidFilter`.
#[macro_export]
macro_rules! consume_liquid_filter_methods_core {
    () => {
        fn consume(&self) -> &$crate::world::consumers::consume::Consume {
            &$crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::liquid_filter_part(self).consume_liquid_base.consume
        }

        fn build(&self, build: &std::rc::Rc<dyn $crate::gen_::Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
            $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::build_filter(self, build, table);
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn as_liquid_base(&self) -> Option<&dyn $crate::world::consumers::consume_liquid_base::ConsumeLiquidBaseT> {
            Some(self)
        }

        fn as_liquid_filter(&self) -> Option<&dyn $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT> {
            Some(self)
        }

        fn apply(&'static self, block: &'static dyn $crate::world::block::BlockT) {
            $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::liquid_filter_part(self).apply_base(block);
        }

        fn update(&self, build: &dyn $crate::gen_::Buildingc) {
            $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::liquid_filter_part(self).update_base(build);
        }

        fn efficiency(&self, build: &dyn $crate::gen_::Buildingc) -> f32 {
            $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::liquid_filter_part(self).efficiency_base(build)
        }

        fn efficiency_multiplier(&self, build: &dyn $crate::gen_::Buildingc) -> f32 {
            $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilter::efficiency_multiplier_base(self, build)
        }
    };
}

/// The `ConsumeT` methods inherited from `ConsumeLiquidFilter`, with `display(Stats)` (`consume_liquid_filter_methods!(no_display)` leaves it to the impl).
#[macro_export]
macro_rules! consume_liquid_filter_methods {
    () => {
        fn display(&self, stats: &mut $crate::world::meta::stats::Stats) {
            $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::display_filter(self, stats);
        }

        $crate::consume_liquid_filter_methods_core!();
    };
    (no_display) => {
        $crate::consume_liquid_filter_methods_core!();
    };
}

/// `ConsumeLiquidBaseT` of a liquid filter class.
#[macro_export]
macro_rules! consume_liquid_filter_base {
    ($t:ty) => {
        impl $crate::world::consumers::consume_liquid_base::ConsumeLiquidBaseT for $t {
            fn liquid_base(&self) -> &$crate::world::consumers::consume_liquid_base::ConsumeLiquidBase {
                &$crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::liquid_filter_part(self).consume_liquid_base
            }

            fn consumes(&self, liquid: &'static dyn $crate::type_::liquid::LiquidT) -> bool {
                $crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT::liquid_filter_part(self).test(liquid)
            }
        }
    };
}

impl ConsumeT for ConsumeLiquidFilter {
    crate::consume_liquid_filter_methods!();
}

crate::consume_liquid_filter_base!(ConsumeLiquidFilter);

impl ConsumeLiquidFilterT for ConsumeLiquidFilter {
    fn liquid_filter_part(&self) -> &ConsumeLiquidFilter {
        self
    }
}
