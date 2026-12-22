// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemFlammable.java

use std::cell::Cell;
use std::rc::Rc;

use crate::world::consumers::consume::leak;
use crate::type_::item::Item;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_item_efficiency::ConsumeItemEfficiency;
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};

/// `ConsumeItemFlammable`
pub struct ConsumeItemFlammable {
    pub consume_item_efficiency: ConsumeItemEfficiency,
    pub min_flammability: Cell<f32>,
}

impl ConsumeItemFlammable {
    /// `ConsumeItemFlammable(float minFlammability)`: the filter reads the field, so the consumer is created leaked.
    pub fn new(min_flammability: f32) -> &'static ConsumeItemFlammable {
        let this = leak(ConsumeItemFlammable { consume_item_efficiency: ConsumeItemEfficiency::new_default(), min_flammability: Cell::new(min_flammability) });
        *this.consume_item_efficiency.consume_item_filter.filter.borrow_mut() = Rc::new(move |item: &'static Item| item.flammability.get() >= this.min_flammability.get());
        this
    }

    /// `ConsumeItemFlammable()`
    pub fn new_default() -> &'static ConsumeItemFlammable {
        Self::new(0.2f32)
    }
}

impl ConsumeT for ConsumeItemFlammable {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemFlammable {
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
        item.flammability.get()
    }
}
