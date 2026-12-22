// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumePowerDynamic.java

use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{BuildingFloatf, ConsumeT};
use crate::world::consumers::consume_power::{ConsumePower, ConsumePowerT};
use crate::world::meta::stat::Stat;
use crate::world::meta::stat_unit::StatUnit;
use crate::world::meta::stats::Stats;

/// A power consumer that uses a dynamic amount of power.
pub struct ConsumePowerDynamic {
    pub consume_power: ConsumePower,
    usage: BuildingFloatf,
    displayed_power_usage: f32,
}

impl ConsumePowerDynamic {
    /// `ConsumePowerDynamic(Floatf<Building> usage)`
    pub fn new(usage: Rc<dyn Fn(&dyn Buildingc) -> f32>) -> ConsumePowerDynamic {
        ConsumePowerDynamic { consume_power: ConsumePower::new(0.0, 0.0, false), usage, displayed_power_usage: 0.0 }
    }

    /// `ConsumePowerDynamic(float displayed, Floatf<Building> usage)`
    pub fn new_displayed(displayed: f32, usage: Rc<dyn Fn(&dyn Buildingc) -> f32>) -> ConsumePowerDynamic {
        ConsumePowerDynamic { consume_power: ConsumePower::new(0.0, 0.0, false), usage, displayed_power_usage: displayed }
    }
}

impl ConsumeT for ConsumePowerDynamic {
    crate::consume_base!(consume_power.consume);

    fn as_power(&self) -> Option<&dyn ConsumePowerT> {
        Some(self)
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        ConsumePower::apply_power(self, block);
    }

    fn ignore(&self) -> bool {
        self.consume_power.buffered.get()
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        build.power().as_ref().expect("NullPointerException: power").status.get()
    }

    fn display(&self, stats: &mut Stats) {
        if self.displayed_power_usage != 0.0 {
            stats.add_float_unit(Stat::powerUse(), self.displayed_power_usage * 60.0, StatUnit::powerSecond());
        }
    }
}

impl ConsumePowerT for ConsumePowerDynamic {
    fn power_part(&self) -> &ConsumePower {
        &self.consume_power
    }

    fn requested_power(&self, entity: &dyn Buildingc) -> f32 {
        (self.usage)(entity)
    }
}
