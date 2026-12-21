// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/StatusFieldAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::graphics::color::Color;
use arc_core::math::angles::Angles;
use arc_core::util::time::Time;
use crate::entities::units_class::Units;
use std::cell::Cell;


use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `StatusFieldAbility`
#[derive(Clone)]
pub struct StatusFieldAbility {
    pub ability: Ability,
    pub effect: Cell<Option<&'static crate::type_::status_effect::StatusEffect>>,
    pub duration: Cell<f32>,
    pub reload: Cell<f32>,
    pub range: Cell<f32>,
    pub on_shoot: Cell<bool>,
    pub apply_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub active_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub effect_x: Cell<f32>,
    pub effect_y: Cell<f32>,
    pub parentize_effects: Cell<bool>,
    pub effect_size_param: Cell<bool>,
    pub color: Cell<Color>,
    pub timer: Cell<f32>,
}

impl std::ops::Deref for StatusFieldAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(StatusFieldAbility, ability);

impl StatusFieldAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, ..Ability::AVT };

    /// The fields and the constructor body of `StatusFieldAbility(StatusEffect effect, float duration, float reload, float range)`.
    pub fn new_part(effect: &'static crate::type_::status_effect::StatusEffect, duration: f32, reload: f32, range: f32) -> StatusFieldAbility {
        let this = StatusFieldAbility {
            ability: Ability::new_part(),
            effect: Cell::new(None),
            duration: Cell::new(60.0),
            reload: Cell::new(100.0),
            range: Cell::new(20.0),
            on_shoot: Cell::new(false),
            apply_effect: Cell::new(crate::content::fx::Fx::none().this()),
            active_effect: Cell::new(crate::content::fx::Fx::overdrive_wave().this()),
            effect_x: Cell::new(0.0),
            effect_y: Cell::new(0.0),
            parentize_effects: Cell::new(false),
            effect_size_param: Cell::new(true),
            color: Cell::new(crate::graphics::pal::Pal::accent),
            timer: Cell::new(0.0),
        };
        this.duration.set(duration);
        this.reload.set(reload);
        this.range.set(range);
        this.effect.set(Some(effect));
        this
    }

    /// `StatusFieldAbility()`: the default values of the fields (JSON content).
    pub fn new_default() -> &'static StatusFieldAbility {
        let this = Self::new(crate::content::status_effects::StatusEffects::none(), 60.0, 100.0, 20.0);
        this.effect.set(None);
        this
    }

    /// `StatusFieldAbility(StatusEffect effect, float duration, float reload, float range)`
    pub fn new(effect: &'static crate::type_::status_effect::StatusEffect, duration: f32, reload: f32, range: f32) -> &'static StatusFieldAbility {
        leak(Self::new_part(effect, duration, reload, range))
    }
}

impl StatusFieldAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<StatusFieldAbility>();
        me.timer.set(me.timer.get() + Time::get().delta);

        if me.timer.get() >= me.reload.get() && (!me.on_shoot.get() || unit.is_shooting()) {
            let effect = me.effect.get().unwrap_or_else(|| panic!("NullPointerException: effect"));
            Units::nearby_team(Some(unit.team()), unit.x(), unit.y(), me.range.get(), &mut |other| {
                other.apply_duration(effect, me.duration.get());
                me.apply_effect.get().at_full(other.x(), other.y(), 0.0, Color::white, if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(other.clone())) } else { None });
            });

            let x = unit.x() + Angles::trnsx_xy(unit.rotation(), me.effect_y.get(), me.effect_x.get());
            let y = unit.y() + Angles::trnsy_xy(unit.rotation(), me.effect_y.get(), me.effect_x.get());

            me.active_effect.get().at_full(
                x,
                y,
                if me.effect_size_param.get() { me.range.get() } else { unit.rotation() },
                me.color.get(),
                if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(unit.clone())) } else { None },
            );

            me.timer.set(0.0);
        }
    }
}

#[allow(unused_variables)]
impl StatusFieldAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<StatusFieldAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&arc_core::core::Core::bundle().format("bullet.range", &[fx(a.range.get() / crate::vars::Vars::tilesize as f32, 2)]));
        t.row();
        t.add_str(&this.ability_stat("firingrate", &[fx(60.0 / a.reload.get(), 2)]));
        t.row();
        use crate::ctype::unlockable_content::UnlockableExt;
        let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = a.effect.get().expect("effect");
        t.add_str(&format!("{}[stat]{}", if u.has_emoji() { u.emoji() } else { String::new() }, u.unlockable_part().localized_name.borrow()));
    }
}
