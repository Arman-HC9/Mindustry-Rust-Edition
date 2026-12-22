// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemExplosive.java

use std::cell::Cell;
use std::rc::Rc;

use crate::world::consumers::consume::leak;
use crate::type_::item::Item;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_item_efficiency::ConsumeItemEfficiency;
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};

/// `ConsumeItemExplosive`
pub struct ConsumeItemExplosive {
    pub consume_item_efficiency: ConsumeItemEfficiency,
    pub min_explosiveness: Cell<f32>,
}

impl ConsumeItemExplosive {
    /// `ConsumeItemExplosive(float minExplosiveness)`: the filter reads the field, so the consumer is created leaked.
    pub fn new(min_explosiveness: f32) -> &'static ConsumeItemExplosive {
        let this = leak(ConsumeItemExplosive { consume_item_efficiency: ConsumeItemEfficiency::new_default(), min_explosiveness: Cell::new(min_explosiveness) });
        *this.consume_item_efficiency.consume_item_filter.filter.borrow_mut() = Rc::new(move |item: &'static Item| item.explosiveness.get() >= this.min_explosiveness.get());
        this
    }

    /// `ConsumeItemExplosive()`
    pub fn new_default() -> &'static ConsumeItemExplosive {
        Self::new(0.2f32)
    }
}

impl ConsumeT for ConsumeItemExplosive {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemExplosive {
    fn as_item_efficiency(&self) -> Option<&ConsumeItemEfficiency> {
        Some(&self.consume_item_efficiency)
    }

    fn display_filter(&self, stats: &mut crate::world::meta::stats::Stats) {
        ConsumeItemEfficiency::display_multipliers(self, &self.consume_item_efficiency, stats);
    }

    fn filter_part(&self) -> &ConsumeItemFilter {
        &self.consume_item_efficiency.consume_item_filter
    }

    fn item_efficiency_multiplier(&self, item: &'static Item) -> f32 {
        item.explosiveness.get()
    }
}
