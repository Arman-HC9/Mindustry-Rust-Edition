// port of: Mindustry-160.8/core/src/mindustry/world/consumers/Consume.java

//! Port notes: consumers belong to blocks and live as long as them: they are leaked (`&'static dyn ConsumeT`).
//! `ConsumeT` is the class's virtual methods (defaults = `Consume`'s bodies); the `Consume` part holds the fields
//! (`Cell`s: Java code mutates consumers after their creation, e.g. `consumePower(1f).update(false)`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::meta::stats::Stats;

/// `Floatf<Building>`
pub type BuildingFloatf = Rc<dyn Fn(&dyn Buildingc) -> f32>;

/// An abstract class that defines a type of resource that a block can consume.
pub struct Consume {
    /// If true, this consumer will not influence consumer validity.
    pub optional: Cell<bool>,
    /// If true, this consumer will be displayed as a boost input.
    pub booster: Cell<bool>,
    /// If false, this consumer will still be checked, but it will need to updated manually.
    pub update: Cell<bool>,
    /// Multiplier for costs. Does not work for power consumers.
    pub multiplier: RefCell<BuildingFloatf>,
}

impl Default for Consume {
    fn default() -> Self {
        Self::new()
    }
}

impl Consume {
    pub fn new() -> Consume {
        Consume { optional: Cell::new(false), booster: Cell::new(false), update: Cell::new(true), multiplier: RefCell::new(Rc::new(|_| 1.0)) }
    }

    /// `multiplier.get(build)`
    pub fn mult(&self, build: &dyn Buildingc) -> f32 {
        let m = self.multiplier.borrow().clone();
        m(build)
    }
}

/// The virtual methods of a consumer class.
pub trait ConsumeT: Any {
    /// The `Consume` part.
    fn consume(&self) -> &Consume;

    fn as_any(&self) -> &dyn Any;

    /// The power consumer, if this is one (`instanceof ConsumePower`).
    fn as_power(&self) -> Option<&dyn crate::world::consumers::consume_power::ConsumePowerT> {
        None
    }

    /// `instanceof ConsumeItemFilter`
    fn as_item_filter(&self) -> Option<&dyn crate::world::consumers::consume_item_filter::ConsumeItemFilterT> {
        None
    }

    /// `instanceof ConsumeLiquidFilter`
    fn as_liquid_filter(&self) -> Option<&dyn crate::world::consumers::consume_liquid_filter::ConsumeLiquidFilterT> {
        None
    }

    /// `instanceof ConsumeLiquidBase`
    fn as_liquid_base(&self) -> Option<&dyn crate::world::consumers::consume_liquid_base::ConsumeLiquidBaseT> {
        None
    }

    /// Apply extra filters to a block.
    fn apply(&'static self, _block: &'static dyn BlockT) {}

    /// if true, this consumer will be ignored in the consumer list (no updates or valid() checks)
    fn ignore(&self) -> bool {
        false
    }

    /// Called when a consumption is triggered manually.
    fn trigger(&self, _build: &dyn Buildingc) {}

    /// `update(Building build)`
    fn update(&self, _build: &dyn Buildingc) {}

    /// [0, 1] efficiency multiplier based on input. Returns 0 if not valid in subclasses. Should return fraction if
    /// needs are partially met.
    fn efficiency(&self, _build: &dyn Buildingc) -> f32 {
        1.0
    }

    /// multiplier for efficiency - this can be above 1. Will not influence a building's base efficiency value.
    fn efficiency_multiplier(&self, _build: &dyn Buildingc) -> f32 {
        1.0
    }

    /// `instanceof ConsumeLiquid`
    fn as_liquid(&self) -> Option<&crate::world::consumers::consume_liquid::ConsumeLiquid> {
        None
    }

    /// `display(Stats stats)`
    fn display(&self, _stats: &mut Stats) {}

    /// `build(Building build, Table table)`: adds the requirement images of the consumer.
    fn build(&self, _build: &Rc<dyn Buildingc>, _table: &Rc<arc_core::scene::ui::layout::table::Table>) {}
}

/// Consumers are leaked at creation (`&'static dyn ConsumeT`), so the references the trait methods receive live forever;
/// the requirement images keep closures that read the consumer.
pub fn static_ref<T: ?Sized>(r: &T) -> &'static T {
    // SAFETY: only used on consumers, which are created with `leak` and never freed.
    unsafe { &*(r as *const T) }
}

impl dyn ConsumeT {
    /// `optional(boolean optional, boolean boost)`
    pub fn optional(&'static self, optional: bool, boost: bool) -> &'static dyn ConsumeT {
        self.consume().optional.set(optional);
        self.consume().booster.set(boost);
        self
    }

    /// `boost()`
    pub fn boost(&'static self) -> &'static dyn ConsumeT {
        self.optional(true, true)
    }

    /// `update(boolean update)`
    pub fn set_update(&'static self, update: bool) -> &'static dyn ConsumeT {
        self.consume().update.set(update);
        self
    }

    /// `instanceof T` / `(T)consume`
    pub fn find_class<T: Any>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }
}

/// `==` on consumers.
pub fn same_consume(a: &dyn ConsumeT, b: &dyn ConsumeT) -> bool {
    std::ptr::addr_eq(a as *const dyn ConsumeT, b as *const dyn ConsumeT)
}

/// Implements the boilerplate of `ConsumeT` for a class whose `Consume` part is reached through `$($path).+`.
#[macro_export]
macro_rules! consume_base {
    ($($path:ident).+) => {
        fn consume(&self) -> &$crate::world::consumers::consume::Consume {
            &self.$($path).+
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    };
}

/// Leaks a consumer: consumers live as long as their block.
pub fn leak<T: 'static>(c: T) -> &'static T {
    Box::leak(Box::new(c))
}
