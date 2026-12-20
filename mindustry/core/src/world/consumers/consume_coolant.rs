// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeCoolant.java

use std::cell::Cell;
use std::rc::Rc;

use crate::type_::liquid::LiquidT;
use crate::world::consumers::consume::{leak, ConsumeT};
use crate::world::consumers::consume_liquid_filter::{ConsumeLiquidFilter, ConsumeLiquidFilterT};

/// A ConsumeLiquidFilter that consumes specific coolant, selected based on stats.
pub struct ConsumeCoolant {
    pub consume_liquid_filter: ConsumeLiquidFilter,
    pub max_temp: Cell<f32>,
    pub max_flammability: Cell<f32>,
    pub allow_liquid: Cell<bool>,
    pub allow_gas: Cell<bool>,
}

impl ConsumeCoolant {
    /// `ConsumeCoolant(float amount, boolean allowLiquid, boolean allowGas)`: the filter reads the fields, so the
    /// consumer is created leaked.
    pub fn new_with(amount: f32, allow_liquid: bool, allow_gas: bool) -> &'static ConsumeCoolant {
        let this = leak(ConsumeCoolant {
            consume_liquid_filter: ConsumeLiquidFilter::new_default(),
            max_temp: Cell::new(0.5),
            max_flammability: Cell::new(0.1),
            allow_liquid: Cell::new(true),
            allow_gas: Cell::new(false),
        });
        this.allow_liquid.set(allow_liquid);
        this.allow_gas.set(allow_gas);
        *this.consume_liquid_filter.filter.borrow_mut() = Rc::new(move |liquid: &'static dyn LiquidT| {
            liquid.coolant.get()
                && (this.allow_liquid.get() && !liquid.gas.get() || this.allow_gas.get() && liquid.gas.get())
                && liquid.temperature.get() <= this.max_temp.get()
                && liquid.flammability.get() < this.max_flammability.get()
        });
        this.consume_liquid_filter.consume_liquid_base.amount.set(amount);
        this
    }

    /// `ConsumeCoolant(float amount)`
    pub fn new(amount: f32) -> &'static ConsumeCoolant {
        Self::new_with(amount, true, false)
    }

    /// `ConsumeCoolant()`
    pub fn new_default() -> &'static ConsumeCoolant {
        Self::new(1.0)
    }
}

impl ConsumeT for ConsumeCoolant {
    crate::consume_liquid_filter_methods!();
}

crate::consume_liquid_filter_base!(ConsumeCoolant);

impl ConsumeLiquidFilterT for ConsumeCoolant {
    fn liquid_filter_part(&self) -> &ConsumeLiquidFilter {
        &self.consume_liquid_filter
    }
}
