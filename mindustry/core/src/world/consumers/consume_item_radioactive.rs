// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemRadioactive.java

use std::cell::Cell;
use std::rc::Rc;

use crate::world::consumers::consume::leak;
use crate::type_::item::Item;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_item_efficiency::ConsumeItemEfficiency;
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};

/// `ConsumeItemRadioactive`
pub struct ConsumeItemRadioactive {
    pub consume_item_efficiency: ConsumeItemEfficiency,
    pub min_radioactivity: Cell<f32>,
}

impl ConsumeItemRadioactive {
    /// `ConsumeItemRadioactive(float minRadioactivity)`: the filter reads the field, so the consumer is created leaked.
    pub fn new(min_radioactivity: f32) -> &'static ConsumeItemRadioactive {
        let this = leak(ConsumeItemRadioactive { consume_item_efficiency: ConsumeItemEfficiency::new_default(), min_radioactivity: Cell::new(min_radioactivity) });
        *this.consume_item_efficiency.consume_item_filter.filter.borrow_mut() = Rc::new(move |item: &'static Item| item.radioactivity.get() >= this.min_radioactivity.get());
        this
    }

    /// `ConsumeItemRadioactive()`
    pub fn new_default() -> &'static ConsumeItemRadioactive {
        Self::new(0.2f32)
    }
}

impl ConsumeT for ConsumeItemRadioactive {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemRadioactive {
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
        item.radioactivity.get()
    }
}
