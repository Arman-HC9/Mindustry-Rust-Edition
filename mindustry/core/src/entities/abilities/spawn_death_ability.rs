// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/SpawnDeathAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use crate::vars::Vars;
use std::cell::Cell;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `SpawnDeathAbility`
#[derive(Clone)]
pub struct SpawnDeathAbility {
    pub ability: Ability,
    pub unit: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    pub amount: Cell<i32>,
    pub rand_amount: Cell<i32>,
    /// Random spread of units away from the spawned.
    pub spread: Cell<f32>,
    /// If true, units spawned face outwards from the middle.
    pub face_outwards: Cell<bool>,
}

impl std::ops::Deref for SpawnDeathAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(SpawnDeathAbility, ability);

impl SpawnDeathAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 death: Self::death, ..Ability::AVT };

    /// The fields and the constructor body of `SpawnDeathAbility(UnitType unit, int amount, float spread)`.
    pub fn new_part_unit_amount_spread(unit: &'static dyn crate::type_::unit_type::UnitTypeT, amount: i32, spread: f32) -> SpawnDeathAbility {
        let this = SpawnDeathAbility {
            ability: Ability::new_part(),
            unit: Cell::new(None),
            amount: Cell::new(1),
            rand_amount: Cell::new(0),
            spread: Cell::new(8.0),
            face_outwards: Cell::new(true),
        };
        this.unit.set(Some(unit));
        this.amount.set(amount);
        this.spread.set(spread);
        this
    }

    /// `SpawnDeathAbility(UnitType unit, int amount, float spread)`
    pub fn new_unit_amount_spread(unit: &'static dyn crate::type_::unit_type::UnitTypeT, amount: i32, spread: f32) -> &'static SpawnDeathAbility {
        leak(Self::new_part_unit_amount_spread(unit, amount, spread))
    }

    /// The fields and the constructor body of `SpawnDeathAbility()`.
    pub fn new_part() -> SpawnDeathAbility {
        SpawnDeathAbility {
            ability: Ability::new_part(),
            unit: Cell::new(None),
            amount: Cell::new(1),
            rand_amount: Cell::new(0),
            spread: Cell::new(8.0),
            face_outwards: Cell::new(true),
        }
    }

    /// `SpawnDeathAbility()`
    pub fn new() -> &'static SpawnDeathAbility {
        leak(Self::new_part())
    }
}

impl SpawnDeathAbility {
    /// `death(Unit unit)`
    pub fn death(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<SpawnDeathAbility>();
        if !Vars::net().client() {
            let spawned = me.amount.get() + Mathf::random_int(me.rand_amount.get());
            let ty = me.unit.get().unwrap_or_else(|| panic!("NullPointerException: unit"));
            for _ in 0..spawned {
                let mut v1 = Vec2::default();
                v1.rnd(Mathf::random_f(me.spread.get()));
                let u = ty.spawn(unit.team(), unit.x() + v1.x, unit.y() + v1.y);
                u.set_rotation(if me.face_outwards.get() { v1.angle() } else { unit.rotation() + Mathf::range(5.0) });
            }
        }
    }
}

#[allow(unused_variables)]
impl SpawnDeathAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<SpawnDeathAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        use crate::ctype::unlockable_content::UnlockableExt;
        let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = a.unit.get().expect("unit");
        let amt = if a.rand_amount.get() > 0 { format!("{}x-{}", a.amount.get(), a.amount.get() + a.rand_amount.get()) } else { a.amount.get().to_string() };
        t.add_str(&format!("[stat]{}x[] {}[stat]{}", amt, if u.has_emoji() { u.emoji() } else { String::new() }, u.unlockable_part().localized_name.borrow()));
    }
}
