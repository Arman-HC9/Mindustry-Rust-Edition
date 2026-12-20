// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeLiquidFlammable.java

use std::cell::Cell;
use std::rc::Rc;

use crate::type_::liquid::LiquidT;
use crate::world::consumers::consume::{leak, ConsumeT};
use crate::world::consumers::consume_liquid_filter::{ConsumeLiquidFilter, ConsumeLiquidFilterT};

/// `ConsumeLiquidFlammable`
pub struct ConsumeLiquidFlammable {
    pub consume_liquid_filter: ConsumeLiquidFilter,
    pub min_flammability: Cell<f32>,
}

impl ConsumeLiquidFlammable {
    /// `ConsumeLiquidFlammable(float minFlammability, float amount)`: the filter reads the field, so the consumer is
    /// created leaked.
    pub fn new(min_flammability: f32, amount: f32) -> &'static ConsumeLiquidFlammable {
        let this = leak(ConsumeLiquidFlammable { consume_liquid_filter: ConsumeLiquidFilter::new_default(), min_flammability: Cell::new(0.0) });
        this.consume_liquid_filter.consume_liquid_base.amount.set(amount);
        this.min_flammability.set(min_flammability);
        *this.consume_liquid_filter.filter.borrow_mut() =
            Rc::new(move |liquid: &'static dyn LiquidT| liquid.flammability.get() >= this.min_flammability.get());
        this
    }

    /// `ConsumeLiquidFlammable(float amount)`
    pub fn new_amount(amount: f32) -> &'static ConsumeLiquidFlammable {
        Self::new(0.2, amount)
    }

    /// `ConsumeLiquidFlammable()`
    pub fn new_default() -> &'static ConsumeLiquidFlammable {
        Self::new_amount(0.2)
    }
}

impl ConsumeT for ConsumeLiquidFlammable {
    crate::consume_liquid_filter_methods!();
}

crate::consume_liquid_filter_base!(ConsumeLiquidFlammable);

impl ConsumeLiquidFilterT for ConsumeLiquidFlammable {
    fn liquid_filter_part(&self) -> &ConsumeLiquidFilter {
        &self.consume_liquid_filter
    }

    fn liquid_efficiency_multiplier(&self, liquid: &'static dyn LiquidT) -> f32 {
        liquid.flammability.get()
    }

    fn display_filter(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let p = &self.consume_liquid_filter;
        let booster = p.consume_liquid_base.consume.booster.get();
        stats.add(
            if booster { Stat::booster() } else { Stat::input() },
            StatValues::liquid_eff_multiplier(std::rc::Rc::new(|l: &'static dyn LiquidT| l.flammability.get()), p.consume_liquid_base.amount.get() * 60.0, p.filter.borrow().clone()),
        );
    }
}
