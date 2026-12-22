// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemCharged.java

use std::cell::Cell;
use std::rc::Rc;

use crate::world::consumers::consume::leak;
use crate::type_::item::Item;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_item_efficiency::ConsumeItemEfficiency;
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};

/// `ConsumeItemCharged`
pub struct ConsumeItemCharged {
    pub consume_item_efficiency: ConsumeItemEfficiency,
    pub min_charge: Cell<f32>,
}

impl ConsumeItemCharged {
    /// `ConsumeItemCharged(float minCharge)`: the filter reads the field, so the consumer is created leaked.
    pub fn new(min_charge: f32) -> &'static ConsumeItemCharged {
        let this = leak(ConsumeItemCharged { consume_item_efficiency: ConsumeItemEfficiency::new_default(), min_charge: Cell::new(min_charge) });
        *this.consume_item_efficiency.consume_item_filter.filter.borrow_mut() = Rc::new(move |item: &'static Item| item.charge.get() >= this.min_charge.get());
        this
    }

    /// `ConsumeItemCharged()`
    pub fn new_default() -> &'static ConsumeItemCharged {
        Self::new(0.2f32)
    }
}

impl ConsumeT for ConsumeItemCharged {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemCharged {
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
        item.charge.get()
    }
}
