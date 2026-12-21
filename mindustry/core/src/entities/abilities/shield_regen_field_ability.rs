// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/ShieldRegenFieldAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::math::mathf::{java_fmin, Mathf};
use arc_core::util::time::Time;
use crate::entities::units_class::Units;
use std::cell::{Cell, RefCell};

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `ShieldRegenFieldAbility`
#[derive(Clone)]
pub struct ShieldRegenFieldAbility {
    pub ability: Ability,
    pub amount: Cell<f32>,
    pub max: Cell<f32>,
    pub reload: Cell<f32>,
    pub range: Cell<f32>,
    pub apply_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub active_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub sound_volume: Cell<f32>,
    pub parentize_effects: Cell<bool>,
    pub timer: Cell<f32>,
    pub applied: Cell<bool>,
}

impl std::ops::Deref for ShieldRegenFieldAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(ShieldRegenFieldAbility, ability);

impl ShieldRegenFieldAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, ..Ability::AVT };

    /// The fields and the constructor body of `ShieldRegenFieldAbility(float amount, float max, float reload, float range)`.
    pub fn new_part(amount: f32, max: f32, reload: f32, range: f32) -> ShieldRegenFieldAbility {
        let this = ShieldRegenFieldAbility {
            ability: Ability::new_part(),
            amount: Cell::new(1.0),
            max: Cell::new(100.0),
            reload: Cell::new(100.0),
            range: Cell::new(60.0),
            apply_effect: Cell::new(crate::content::fx::Fx::shield_apply().this()),
            active_effect: Cell::new(crate::content::fx::Fx::shield_wave().this()),
            sound: RefCell::new(crate::gen_::Sounds::shieldWave()),
            sound_volume: Cell::new(0.7),
            parentize_effects: Cell::new(false),
            timer: Cell::new(0.0),
            applied: Cell::new(false),
        };
        this.amount.set(amount);
        this.max.set(max);
        this.reload.set(reload);
        this.range.set(range);
        this
    }

    /// `ShieldRegenFieldAbility()`: the default values of the fields (JSON content).
    pub fn new_default() -> &'static ShieldRegenFieldAbility {
        Self::new(1.0, 100.0, 100.0, 60.0)
    }

    /// `ShieldRegenFieldAbility(float amount, float max, float reload, float range)`
    pub fn new(amount: f32, max: f32, reload: f32, range: f32) -> &'static ShieldRegenFieldAbility {
        leak(Self::new_part(amount, max, reload, range))
    }
}

impl ShieldRegenFieldAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ShieldRegenFieldAbility>();
        me.timer.set(me.timer.get() + Time::get().delta);

        if me.timer.get() >= me.reload.get() {
            me.applied.set(false);

            Units::nearby_team(Some(unit.team()), unit.x(), unit.y(), me.range.get(), &mut |other| {
                if other.shield() < me.max.get() {
                    other.set_shield(java_fmin(other.shield() + me.amount.get(), me.max.get()));
                    other.set_shield_alpha(1.0); // TODO may not be necessary
                    me.apply_effect.get().at_full(other.x(), other.y(), 0.0, other.type_().shield_color(&**other), if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(other.clone())) } else { None });
                    me.applied.set(true);
                }
            });

            if me.applied.get() {
                me.active_effect.get().at_color(unit.x(), unit.y(), unit.type_().shield_color(&**unit));
                me.sound.borrow().at_pos_volume(&**unit, 1.0 + Mathf::range(0.1), me.sound_volume.get());
            }

            me.timer.set(0.0);
        }
    }
}

#[allow(unused_variables)]
impl ShieldRegenFieldAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<ShieldRegenFieldAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&arc_core::core::Core::bundle().format("bullet.range", &[fx(a.range.get() / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&this.ability_stat("firingrate", &[fx(60.0 / a.reload.get(), 2)]));
        t.row();
        t.add_str(&format!("{}[lightgray] ~ []{}", this.ability_stat("pulseregen", &[fx(a.amount.get(), 2)]), this.ability_stat("regen", &[fx(a.amount.get() * 60.0 / a.reload.get(), 2)])));
        t.row();
        t.add_str(&this.ability_stat("shield", &[fx(a.max.get(), 2)]));
    }
}
