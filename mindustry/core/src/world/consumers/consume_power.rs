// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumePower.java

use std::cell::Cell;

use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};
use crate::world::meta::stat::Stat;
use crate::world::meta::stat_unit::StatUnit;
use crate::world::meta::stats::Stats;

/// Consumer class for blocks which consume power while being connected to a power graph.
pub struct ConsumePower {
    pub consume: Consume,
    /// The maximum amount of power which can be processed per tick. This might influence efficiency or load a buffer.
    pub usage: Cell<f32>,
    /// The maximum power capacity in power units.
    pub capacity: Cell<f32>,
    /// True if the module can store power.
    pub buffered: Cell<bool>,
}

/// The power consumers (`ConsumePower` and its subclasses).
pub trait ConsumePowerT: ConsumeT {
    fn power_part(&self) -> &ConsumePower;

    /// Retrieves the amount of power which is requested for the given block and entity.
    /// The amount of power which is requested per tick.
    fn requested_power(&self, entity: &dyn Buildingc) -> f32 {
        ConsumePower::requested_power_base(self.power_part(), entity)
    }
}

impl std::ops::Deref for dyn ConsumePowerT {
    type Target = ConsumePower;
    fn deref(&self) -> &ConsumePower {
        self.power_part()
    }
}

impl ConsumePower {
    /// `ConsumePower(float usage, float capacity, boolean buffered)`
    pub fn new(usage: f32, capacity: f32, buffered: bool) -> ConsumePower {
        ConsumePower { consume: Consume::new(), usage: Cell::new(usage), capacity: Cell::new(capacity), buffered: Cell::new(buffered) }
    }

    /// `ConsumePower()`
    pub fn new_default() -> ConsumePower {
        Self::new(0.0, 0.0, false)
    }

    /// `ConsumePower.requestedPower` (the base implementation)
    pub fn requested_power_base(this: &ConsumePower, entity: &dyn Buildingc) -> f32 {
        if this.buffered.get() {
            let status = entity.power().as_ref().expect("NullPointerException: power").status.get();
            (1.0 - status) * this.capacity.get()
        } else {
            this.usage.get() * if entity.should_consume() { 1.0 } else { 0.0 }
        }
    }

    /// `apply(Block block)` of the power consumers
    pub fn apply_power(this: &'static dyn ConsumePowerT, block: &'static dyn BlockT) {
        block.has_power.set(true);
        block.cons_power.set(Some(this));
    }

    /// `display(Stats stats)` of the power consumers
    pub fn display_power(&self, stats: &mut Stats) {
        if self.buffered.get() {
            stats.add_float_unit(Stat::powerCapacity(), self.capacity.get(), StatUnit::none());
        } else if self.usage.get() > 0.0 {
            stats.add_float_unit(Stat::powerUse(), self.usage.get() * 60.0, StatUnit::powerSecond());
        }
    }
}

impl ConsumeT for ConsumePower {
    crate::consume_base!(consume);

    fn as_power(&self) -> Option<&dyn ConsumePowerT> {
        Some(self)
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        ConsumePower::apply_power(self, block);
    }

    fn ignore(&self) -> bool {
        self.buffered.get()
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        build.power().as_ref().expect("NullPointerException: power").status.get()
    }

    fn display(&self, stats: &mut Stats) {
        self.display_power(stats);
    }
}

impl ConsumePowerT for ConsumePower {
    fn power_part(&self) -> &ConsumePower {
        self
    }
}
