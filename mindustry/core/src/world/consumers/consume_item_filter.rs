// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumeItemFilter.java

//! Port notes: the subclasses (ConsumeItemEfficiency, ConsumeItemFlammable...) implement `ConsumeItemFilterT` and
//! get the Java methods they inherit from `consume_item_filter_methods!`. `filter` is replaced by the subclasses'
//! constructors with closures reading their own fields: those constructors return the leaked consumer.

use std::cell::RefCell;
use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `Boolf<Item>`
pub type ItemBoolf = Rc<dyn Fn(&'static Item) -> bool>;

/// `ConsumeItemFilter`
pub struct ConsumeItemFilter {
    pub consume: Consume,
    pub filter: RefCell<ItemBoolf>,
}

/// The item filter consumers.
pub trait ConsumeItemFilterT: ConsumeT {
    fn filter_part(&self) -> &ConsumeItemFilter;

    /// `instanceof ConsumeItemEfficiency`
    fn as_item_efficiency(&self) -> Option<&crate::world::consumers::consume_item_efficiency::ConsumeItemEfficiency> {
        None
    }

    /// `itemEfficiencyMultiplier(Item item)`
    fn item_efficiency_multiplier(&self, _item: &'static Item) -> f32 {
        1.0
    }

    /// `build(Building build, Table table)`
    fn build_filter(&self, build: &Rc<dyn Buildingc>, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::{multi_req_image::MultiReqImage, req_image::ReqImage};
        use crate::world::meta::stat_values::StatValues;
        let image = MultiReqImage::new();
        let filter = self.filter_part().filter.borrow().clone();
        for item in Vars::content().items() {
            if filter(item) && crate::ctype::unlockable_content::UnlockableExt::unlocked_now(item) && !crate::ctype::unlockable_content::UnlockableExt::is_hidden(item) {
                let b2 = build.clone();
                image.add_display(ReqImage::new(StatValues::stack_content(item, 1), Rc::new(move || b2.items().as_ref().is_some_and(|it| it.has(item)))));
            }
        }

        table.add(image).size(8.0 * 4.0);
    }

    /// `display(Stats stats)`
    fn display_filter(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let booster = self.filter_part().consume.booster.get();
        stats.add(if booster { Stat::booster() } else { Stat::input() }, StatValues::items_period_filter(stats.time_period, self.filter_part().filter.borrow().clone()));
    }
}

impl ConsumeItemFilter {
    /// `ConsumeItemFilter(Boolf<Item> item)`
    pub fn new(item: ItemBoolf) -> ConsumeItemFilter {
        ConsumeItemFilter { consume: Consume::new(), filter: RefCell::new(item) }
    }

    /// `ConsumeItemFilter()`
    pub fn new_default() -> ConsumeItemFilter {
        Self::new(Rc::new(|_| false))
    }

    /// `filter.get(item)`
    pub fn test(&self, item: &'static Item) -> bool {
        let f = self.filter.borrow().clone();
        f(item)
    }

    /// `apply(Block block)`
    pub fn apply_base(&self, block: &'static dyn BlockT) {
        block.has_items.set(true);
        block.accepts_items.set(true);
        for item in Vars::content().items() {
            if self.test(item) {
                let mut filter = block.item_filter.borrow_mut();
                if (item.id.get() as usize) < filter.len() {
                    filter[item.id.get() as usize] = true;
                }
            }
        }
    }

    /// `trigger(Building build)`
    pub fn trigger_base(&self, build: &dyn Buildingc) {
        if let Some(item) = self.get_consumed(build) {
            build.items().as_mut().expect("NullPointerException: items").remove(item, 1);
        }
    }

    /// `efficiency(Building build)`
    pub fn efficiency_base(&self, build: &dyn Buildingc) -> f32 {
        if build.consume_trigger_valid() || self.get_consumed(build).is_some() {
            1.0
        } else {
            0.0
        }
    }

    /// `getConsumed(Building build)`
    pub fn get_consumed(&self, build: &dyn Buildingc) -> Option<&'static Item> {
        let items = Vars::content().items();
        for &item in items.iter() {
            let has = build.items().as_ref().expect("NullPointerException: items").has(item);
            if has && self.test(item) {
                return Some(item);
            }
        }
        None
    }

    /// `efficiencyMultiplier(Building build)`
    pub fn efficiency_multiplier_base(this: &dyn ConsumeItemFilterT, build: &dyn Buildingc) -> f32 {
        match this.filter_part().get_consumed(build) {
            None => 0.0,
            Some(item) => this.item_efficiency_multiplier(item),
        }
    }
}

/// The `ConsumeT` methods inherited from `ConsumeItemFilter` (through `ConsumeItemFilterT::filter_part`).
#[macro_export]
macro_rules! consume_item_filter_methods {
    () => {
        fn consume(&self) -> &$crate::world::consumers::consume::Consume {
            &$crate::world::consumers::consume_item_filter::ConsumeItemFilterT::filter_part(self).consume
        }

        fn display(&self, stats: &mut $crate::world::meta::stats::Stats) {
            $crate::world::consumers::consume_item_filter::ConsumeItemFilterT::display_filter(self, stats);
        }

        fn build(&self, build: &std::rc::Rc<dyn $crate::gen_::Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
            $crate::world::consumers::consume_item_filter::ConsumeItemFilterT::build_filter(self, build, table);
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn as_item_filter(&self) -> Option<&dyn $crate::world::consumers::consume_item_filter::ConsumeItemFilterT> {
            Some(self)
        }

        fn apply(&'static self, block: &'static dyn $crate::world::block::BlockT) {
            $crate::world::consumers::consume_item_filter::ConsumeItemFilterT::filter_part(self).apply_base(block);
        }

        fn trigger(&self, build: &dyn $crate::gen_::Buildingc) {
            $crate::world::consumers::consume_item_filter::ConsumeItemFilterT::filter_part(self).trigger_base(build);
        }

        fn efficiency(&self, build: &dyn $crate::gen_::Buildingc) -> f32 {
            $crate::world::consumers::consume_item_filter::ConsumeItemFilterT::filter_part(self).efficiency_base(build)
        }

        fn efficiency_multiplier(&self, build: &dyn $crate::gen_::Buildingc) -> f32 {
            $crate::world::consumers::consume_item_filter::ConsumeItemFilter::efficiency_multiplier_base(self, build)
        }
    };
}

impl ConsumeT for ConsumeItemFilter {
    crate::consume_item_filter_methods!();
}

impl ConsumeItemFilterT for ConsumeItemFilter {
    fn filter_part(&self) -> &ConsumeItemFilter {
        self
    }
}
