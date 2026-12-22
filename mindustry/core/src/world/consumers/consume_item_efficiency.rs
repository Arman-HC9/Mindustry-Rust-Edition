// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemEfficiency.java

use std::cell::RefCell;

use arc_core::struct_::object_float_map::ObjectFloatMap;

use crate::type_::item::Item;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT, ItemBoolf};

/// `ConsumeItemEfficiency`
pub struct ConsumeItemEfficiency {
    pub consume_item_filter: ConsumeItemFilter,
    /// This has no effect on the consumer itself, but is used for stat display.
    pub item_duration_multipliers: RefCell<Option<ObjectFloatMap<&'static Item>>>,
}

impl ConsumeItemEfficiency {
    /// `ConsumeItemEfficiency(Boolf<Item> item)`
    pub fn new(item: ItemBoolf) -> ConsumeItemEfficiency {
        ConsumeItemEfficiency { consume_item_filter: ConsumeItemFilter::new(item), item_duration_multipliers: RefCell::new(None) }
    }

    /// `ConsumeItemEfficiency()`
    pub fn new_default() -> ConsumeItemEfficiency {
        ConsumeItemEfficiency { consume_item_filter: ConsumeItemFilter::new_default(), item_duration_multipliers: RefCell::new(None) }
    }

    /// `display(Stats stats)`, for this class and those that extend it
    pub(crate) fn display_multipliers<T: ConsumeItemFilterT>(this: &T, part: &ConsumeItemEfficiency, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let booster = part.consume_item_filter.consume.booster.get();
        // SAFETY: the consumers are never freed (they are leaked by their constructor)
        let me: &'static T = unsafe { &*(this as *const T) };
        stats.add(
            if booster { Stat::booster() } else { Stat::input() },
            StatValues::item_eff_multiplier_durations(
                std::rc::Rc::new(move |i| me.item_efficiency_multiplier(i)),
                stats.time_period,
                part.consume_item_filter.filter.borrow().clone(),
                part.item_duration_multipliers.borrow().clone(),
            ),
        );
    }
}

impl ConsumeT for ConsumeItemEfficiency {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemEfficiency {
    fn filter_part(&self) -> &ConsumeItemFilter {
        &self.consume_item_filter
    }

    fn as_item_efficiency(&self) -> Option<&ConsumeItemEfficiency> {
        Some(self)
    }

    fn display_filter(&self, stats: &mut crate::world::meta::stats::Stats) {
        Self::display_multipliers(self, self, stats);
    }
}
