// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemExplode.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::mathf::Mathf;

use crate::content::fx::Fx;
use crate::entities::effect_class::EffectT;
use crate::game::event_type::Trigger;
use crate::gen_::Buildingc;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{leak, ConsumeT};
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};
use crate::world::meta::stats::Stats;

/// Causes a block to explode when explosive items are moved into it.
pub struct ConsumeItemExplode {
    pub consume_item_filter: ConsumeItemFilter,
    pub damage: Cell<f32>,
    pub threshold: Cell<f32>,
    pub base_chance: Cell<f32>,
    pub explode_effect: Cell<&'static dyn EffectT>,
}

impl ConsumeItemExplode {
    /// `ConsumeItemExplode(float threshold)`: the filter reads the field, so the consumer is created leaked.
    pub fn new(threshold: f32) -> &'static ConsumeItemExplode {
        let this = leak(ConsumeItemExplode {
            consume_item_filter: ConsumeItemFilter::new_default(),
            damage: Cell::new(4.0),
            threshold: Cell::new(0.0),
            base_chance: Cell::new(0.06),
            explode_effect: Cell::new(Fx::generatespark().this()),
        });
        *this.consume_item_filter.filter.borrow_mut() = Rc::new(move |item: &'static Item| item.explosiveness.get() >= this.threshold.get());
        this.threshold.set(threshold);
        this
    }

    /// `ConsumeItemExplode()`
    pub fn new_default() -> &'static ConsumeItemExplode {
        Self::new(0.5)
    }
}

impl ConsumeT for ConsumeItemExplode {
    crate::consume_base!(consume_item_filter.consume);

    fn update(&self, build: &dyn Buildingc) {
        if let Some(item) = self.consume_item_filter.get_consumed(build) {
            if Vars::state().rules.reactor_explosions
                && Mathf::chance((build.delta() * self.base_chance.get() * Mathf::clamp01(item.explosiveness.get() - self.threshold.get())) as f64)
            {
                build.damage(self.damage.get());
                let r = (build.block().size.get() * Vars::tilesize) as f32 / 2.0;
                self.explode_effect.get().at(build.x() + Mathf::range(r), build.y() + Mathf::range(r));
                Events::fire_enum(Trigger::blastGenerator);
            }
        }
    }

    // as this consumer doesn't actually consume anything, all methods below are empty

    fn build(&self, _build: &std::rc::Rc<dyn Buildingc>, _table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {}

    fn trigger(&self, _build: &dyn Buildingc) {}

    fn display(&self, _stats: &mut Stats) {}

    fn apply(&'static self, _block: &'static dyn BlockT) {}

    fn efficiency(&self, _build: &dyn Buildingc) -> f32 {
        1.0
    }

    fn efficiency_multiplier(&self, build: &dyn Buildingc) -> f32 {
        ConsumeItemFilter::efficiency_multiplier_base(self, build)
    }
}

impl ConsumeItemFilterT for ConsumeItemExplode {
    fn filter_part(&self) -> &ConsumeItemFilter {
        &self.consume_item_filter
    }
}
