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
}

impl ConsumeT for ConsumeItemEfficiency {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemEfficiency {
    fn filter_part(&self) -> &ConsumeItemFilter {
        &self.consume_item_filter
    }

    fn display_filter(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let booster = self.consume_item_filter.consume.booster.get();
        let me: &'static ConsumeItemEfficiency = unsafe { std::mem::transmute::<&ConsumeItemEfficiency, &'static ConsumeItemEfficiency>(self) };
        stats.add(
            if booster { Stat::booster() } else { Stat::input() },
            StatValues::item_eff_multiplier_durations(
                std::rc::Rc::new(move |i| ConsumeItemFilterT::item_efficiency_multiplier(me, i)),
                stats.time_period,
                self.consume_item_filter.filter.borrow().clone(),
                self.item_duration_multipliers.borrow().clone(),
            ),
        );
    }
}
