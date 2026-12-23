// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/Ability.java

//! Port notes: abilities are configuration objects of unit types (leaked, `&'static dyn AbilityT`); `copy()` is
//! `Object.clone()`, every class derives `Clone`. The copies are the per-unit abilities: `Rc<dyn AbilityT>` (freed
//! with the unit).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use crate::gen_::Unitc;
use crate::type_::unit_type::UnitTypeT;

/// The methods subclasses override (`const AVT: AbilityVt = AbilityVt { update: Self::update, ..Parent::AVT }`).
pub struct AbilityVt {
    /// `update(Unit unit)`
    pub update: fn(&dyn AbilityT, &Rc<dyn Unitc>),
    /// `draw(Unit unit)`
    pub draw: fn(&dyn AbilityT, &Rc<dyn Unitc>),
    /// `death(Unit unit)`
    pub death: fn(&dyn AbilityT, &Rc<dyn Unitc>),
    /// `created(Unit unit)`
    pub created: fn(&dyn AbilityT, &Rc<dyn Unitc>),
    /// `init(UnitType type)`
    pub init: fn(&dyn AbilityT, &'static dyn UnitTypeT),
    /// `displayBars(Unit unit, Table bars)`
    pub display_bars: fn(&dyn AbilityT, &Rc<dyn Unitc>, &Rc<arc_core::scene::ui::layout::table::Table>),
    /// `addStats(Table t)`
    pub add_stats: fn(&dyn AbilityT, &Rc<arc_core::scene::ui::layout::table::Table>),
    /// `localized()`
    pub localized: fn(&dyn AbilityT) -> String,
}

/// An ability of any class.
pub trait AbilityT: Any {
    /// The `Ability` part.
    fn ability(&self) -> &Ability;

    fn as_any(&self) -> &dyn Any;

    /// The class table of the class of this object.
    fn avt(&self) -> &'static AbilityVt;

    /// `copy()`
    fn copy(&self) -> std::rc::Rc<dyn AbilityT>;

    /// `getClass().getSimpleName()` (a Rust class is never anonymous)
    fn simple_name(&self) -> &'static str;

    /// `getBundle()`
    fn get_bundle(&self) -> String {
        format!("ability.{}", self.simple_name().replace("Ability", "").to_lowercase())
    }
}

impl std::ops::Deref for dyn AbilityT {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        self.ability()
    }
}

/// Leaks an ability.
pub fn leak<T: AbilityT>(a: T) -> &'static T {
    Box::leak(Box::new(a))
}

/// The `AbilityT` boilerplate of a subclass whose `Ability` part is reached through its parent field.
#[macro_export]
macro_rules! impl_ability {
    ($ty:ident, $parent:ident) => {
        impl $crate::entities::abilities::ability::AbilityT for $ty {
            fn ability(&self) -> &$crate::entities::abilities::ability::Ability {
                $crate::entities::abilities::ability::AbilityT::ability(&self.$parent)
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn avt(&self) -> &'static $crate::entities::abilities::ability::AbilityVt {
                &<$ty>::AVT
            }

            fn copy(&self) -> std::rc::Rc<dyn $crate::entities::abilities::ability::AbilityT> {
                std::rc::Rc::new(self.clone())
            }

            fn simple_name(&self) -> &'static str {
                stringify!($ty)
            }
        }
    };
}

/// `Ability` (abstract)
#[derive(Clone)]
pub struct Ability {
    /// If false, this ability does not show in unit stats.
    pub display: Cell<bool>,
    /// the one and only data variable that is synced.
    pub data: Cell<f32>,
}

impl dyn AbilityT {
    /// `update(Unit unit)`
    pub fn update(&self, unit: &Rc<dyn Unitc>) {
        (self.avt().update)(self, unit)
    }

    /// `draw(Unit unit)`
    pub fn draw(&self, unit: &Rc<dyn Unitc>) {
        (self.avt().draw)(self, unit)
    }

    /// localized ability name; mods should override this.
    pub fn localized(&self) -> String {
        (self.avt().localized)(self)
    }

    /// `death(Unit unit)`
    pub fn death(&self, unit: &Rc<dyn Unitc>) {
        (self.avt().death)(self, unit)
    }

    /// `created(Unit unit)`
    pub fn created(&self, unit: &Rc<dyn Unitc>) {
        (self.avt().created)(self, unit)
    }

    /// `init(UnitType type)`
    pub fn init(&self, type_: &'static dyn UnitTypeT) {
        (self.avt().init)(self, type_)
    }

    /// `displayBars(Unit unit, Table bars)`
    pub fn display_bars(&self, unit: &Rc<dyn Unitc>, bars: &Rc<arc_core::scene::ui::layout::table::Table>) {
        (self.avt().display_bars)(self, unit, bars)
    }

    /// `addStats(Table t)`
    pub fn add_stats(&self, t: &Rc<arc_core::scene::ui::layout::table::Table>) {
        (self.avt().add_stats)(self, t)
    }

    /// `display(Table t)`
    pub fn display(&self, t: &Rc<arc_core::scene::ui::layout::table::Table>) {
        let localized = self.localized();
        let me: &'static dyn AbilityT = unsafe { std::mem::transmute::<&dyn AbilityT, &'static dyn AbilityT>(self) };
        t.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), move |a| {
            a.add_str(&format!("[accent]{localized}")).pad_bottom(4.0).center().top().expand_x();
            a.row();
            a.left().top().defaults().left();
            me.add_stats(a);
        })
        .pad(5.0)
        .margin(10.0)
        .grow_x()
        .top()
        .uniform_x();
    }

    /// `abilityStat(String stat, Object... values)`
    pub fn ability_stat(&self, stat: &str, values: &[arc_core::rt::message_format::FmtArg]) -> String {
        arc_core::core::Core::bundle().format(&format!("ability.stat.{stat}"), values)
    }

    /// The `T` part of this object (`(T)this`).
    pub fn part<T: 'static>(&self) -> &T {
        self.as_any().downcast_ref::<T>().unwrap_or_else(|| panic!("ClassCastException: {}", std::any::type_name::<T>()))
    }
}

impl Ability {
    pub const AVT: AbilityVt = AbilityVt {
        update: |_, _| {},
        draw: |_, _| {},
        death: |_, _| {},
        created: |_, _| {},
        init: |_, _| {},
        display_bars: |_, _, _| {},
        add_stats: |this, t| {
            let key = format!("{}.description", this.get_bundle());
            if arc_core::core::Core::bundle().has(&key) {
                t.add_str(&arc_core::core::Core::bundle().get(&key)).wrap().width(Ability::descriptionWidth);
                t.row();
            }
        },
        localized: |this| arc_core::core::Core::bundle().get(&this.get_bundle()),
    };


    pub const descriptionWidth: f32 = 350.0;

    /// The fields of `Ability()`.
    pub fn new_part() -> Ability {
        Ability { display: Cell::new(true), data: Cell::new(0.0) }
    }

    /// `abilityStat(String stat, Object... values)`
    pub fn ability_stat(stat: &str, values: &[arc_core::rt::message_format::FmtArg]) -> String {
        arc_core::core::Core::bundle().format(&format!("ability.stat.{stat}"), values)
    }
}

/// `Ability` itself (abstract in Java): the base its subclasses delegate to.
impl AbilityT for Ability {
    fn ability(&self) -> &Ability {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn avt(&self) -> &'static AbilityVt {
        &Ability::AVT
    }

    fn copy(&self) -> std::rc::Rc<dyn AbilityT> {
        std::rc::Rc::new(self.clone())
    }

    fn simple_name(&self) -> &'static str {
        "Ability"
    }
}
