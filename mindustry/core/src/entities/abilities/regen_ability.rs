// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/RegenAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::util::time::Time;
use std::cell::Cell;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `RegenAbility`
#[derive(Clone)]
pub struct RegenAbility {
    pub ability: Ability,
    /// Amount healed as percent per tick.
    pub percent_amount: Cell<f32>,
    /// Amount healed as a flat amount per tick.
    pub amount: Cell<f32>,
}

impl std::ops::Deref for RegenAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(RegenAbility, ability);

impl RegenAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, ..Ability::AVT };

    /// The fields and the constructor body of `RegenAbility()`.
    pub fn new_part() -> RegenAbility {
        RegenAbility {
            ability: Ability::new_part(),
            percent_amount: Cell::new(0.0),
            amount: Cell::new(0.0),
        }
    }

    /// `RegenAbility()`
    pub fn new() -> &'static RegenAbility {
        leak(Self::new_part())
    }
}

impl RegenAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<RegenAbility>();
        unit.heal_amount((unit.max_health() * me.percent_amount.get() / 100.0 + me.amount.get()) * Time::get().delta);
    }
}

#[allow(unused_variables)]
impl RegenAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<RegenAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        let flat = a.amount.get() >= 0.001;
        let percent = a.percent_amount.get() >= 0.001;

        if flat || percent {
            t.add_str(&this.ability_stat("regen", &[FmtArg::Str(format!(
                "{}{}",
                if flat { format!("{}{}", Strings::auto_fixed(a.amount.get() * 60.0, 2), if percent { " [lightgray]+[stat] " } else { "" }) } else { String::new() },
                if percent { format!("{}%", Strings::auto_fixed(a.percent_amount.get() * 60.0, 2)) } else { String::new() }
            ))]));
        }
    }
}
