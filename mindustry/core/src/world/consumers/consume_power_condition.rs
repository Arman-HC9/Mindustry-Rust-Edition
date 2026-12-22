// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumePowerCondition.java

use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_power::{ConsumePower, ConsumePowerT};
use crate::world::meta::stats::Stats;

/// A power consumer that only activates sometimes.
pub struct ConsumePowerCondition {
    pub consume_power: ConsumePower,
    consume: Rc<dyn Fn(&dyn Buildingc) -> bool>,
}

impl ConsumePowerCondition {
    /// `ConsumePowerCondition(float usage, Boolf<Building> consume)`
    pub fn new(usage: f32, consume: Rc<dyn Fn(&dyn Buildingc) -> bool>) -> ConsumePowerCondition {
        ConsumePowerCondition { consume_power: ConsumePower::new(usage, 0.0, false), consume }
    }
}

impl ConsumeT for ConsumePowerCondition {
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
        self.consume_power.display_power(stats);
    }
}

impl ConsumePowerT for ConsumePowerCondition {
    fn power_part(&self) -> &ConsumePower {
        &self.consume_power
    }

    fn requested_power(&self, entity: &dyn Buildingc) -> f32 {
        if (self.consume)(entity) {
            self.consume_power.usage.get()
        } else {
            0.0
        }
    }
}
