// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemList.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::rt::java::AnyObj;
use arc_core::struct_::object_float_map::ObjectFloatMap;

use crate::gen_::Buildingc;
use crate::type_::item::Item;
use crate::world::consumers::consume::{leak, ConsumeT};
use crate::world::consumers::consume_item_filter::{ConsumeItemFilter, ConsumeItemFilterT};

/// `ConsumeItemList`
pub struct ConsumeItemList {
    pub consume_item_filter: ConsumeItemFilter,
    pub item_multipliers: RefCell<ObjectFloatMap<&'static Item>>,
}

impl ConsumeItemList {
    /// `ConsumeItemList()`: the filter reads the map, so the consumer is created leaked.
    pub fn new_default() -> &'static ConsumeItemList {
        let this = leak(ConsumeItemList { consume_item_filter: ConsumeItemFilter::new_default(), item_multipliers: RefCell::new(ObjectFloatMap::new()) });
        *this.consume_item_filter.filter.borrow_mut() = Rc::new(move |item: &'static Item| this.item_multipliers.borrow().contains_key(&item));
        this
    }

    /// `ConsumeItemList(Item... items)`
    pub fn new(items: &[&'static Item]) -> &'static ConsumeItemList {
        let this = Self::new_default();
        for &i in items {
            this.item_multipliers.borrow_mut().put(i, 1.0);
        }
        this
    }

    /// Initializes item efficiency multiplier map. Format: [item1, mult1, item2, mult2...]
    pub fn set_multipliers(&self, objects: &[AnyObj]) {
        let mut i = 0;
        while i < objects.len() {
            let item = *objects[i].downcast_ref::<&'static Item>().expect("ClassCastException: not an Item");
            let mult = *objects[i + 1].downcast_ref::<f32>().expect("ClassCastException: not a Float");
            self.item_multipliers.borrow_mut().put(item, mult);
            i += 2;
        }
    }
}

impl ConsumeT for ConsumeItemList {
    crate::consume_base!(consume_item_filter.consume);

    fn apply(&'static self, block: &'static dyn crate::world::block::BlockT) {
        self.consume_item_filter.apply_base(block);
    }

    fn trigger(&self, build: &dyn Buildingc) {
        self.consume_item_filter.trigger_base(build);
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        self.consume_item_filter.efficiency_base(build)
    }

    fn efficiency_multiplier(&self, build: &dyn Buildingc) -> f32 {
        let item = self.consume_item_filter.get_consumed(build);
        match item {
            // ObjectFloatMap.get(null, 1f): a null key is never in the map
            None => 1.0,
            Some(item) => self.item_multipliers.borrow().get_or(&item, 1.0),
        }
    }
}

impl ConsumeItemFilterT for ConsumeItemList {
    fn filter_part(&self) -> &ConsumeItemFilter {
        &self.consume_item_filter
    }
}
