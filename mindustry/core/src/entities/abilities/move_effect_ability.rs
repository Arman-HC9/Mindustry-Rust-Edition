// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/MoveEffectAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::vars::Vars;
use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `MoveEffectAbility`
#[derive(Clone)]
pub struct MoveEffectAbility {
    pub ability: Ability,
    pub min_velocity: Cell<f32>,
    pub interval: Cell<f32>,
    pub chance: Cell<f32>,
    pub amount: Cell<i32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub rotation: Cell<f32>,
    pub range_x: Cell<f32>,
    pub range_y: Cell<f32>,
    pub range_length_min: Cell<f32>,
    pub range_length_max: Cell<f32>,
    pub rotate_effect: Cell<bool>,
    pub effect_param: Cell<f32>,
    pub team_color: Cell<bool>,
    pub parentize_effects: Cell<bool>,
    pub color: Cell<Color>,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub counter: Cell<f32>,
}

impl std::ops::Deref for MoveEffectAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(MoveEffectAbility, ability);

impl MoveEffectAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt { update: Self::update, ..Ability::AVT };

    /// The fields and the constructor body of `MoveEffectAbility(float x, float y, Color color, Effect effect, float interval)`.
    pub fn new_part_x_y_color_effect_interval(x: f32, y: f32, color: Color, effect: &'static dyn crate::entities::effect_class::EffectT, interval: f32) -> MoveEffectAbility {
        let this = MoveEffectAbility {
            ability: Ability::new_part(),
            min_velocity: Cell::new(0.08),
            interval: Cell::new(3.0),
            chance: Cell::new(0.0),
            amount: Cell::new(1),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            range_x: Cell::new(0.0),
            range_y: Cell::new(0.0),
            range_length_min: Cell::new(0.0),
            range_length_max: Cell::new(0.0),
            rotate_effect: Cell::new(false),
            effect_param: Cell::new(3.0),
            team_color: Cell::new(false),
            parentize_effects: Cell::new(false),
            color: Cell::new(Color::white),
            effect: Cell::new(crate::content::fx::Fx::missile_trail().this()),
            counter: Cell::new(0.0),
        };
        this.x.set(x);
        this.y.set(y);
        this.color.set(color);
        this.effect.set(effect);
        this.interval.set(interval);
        this.display.set(false);
        this
    }

    /// `MoveEffectAbility(float x, float y, Color color, Effect effect, float interval)`
    pub fn new_x_y_color_effect_interval(x: f32, y: f32, color: Color, effect: &'static dyn crate::entities::effect_class::EffectT, interval: f32) -> &'static MoveEffectAbility {
        leak(Self::new_part_x_y_color_effect_interval(x, y, color, effect, interval))
    }

    /// The fields and the constructor body of `MoveEffectAbility()`.
    pub fn new_part() -> MoveEffectAbility {
        let this = MoveEffectAbility {
            ability: Ability::new_part(),
            min_velocity: Cell::new(0.08),
            interval: Cell::new(3.0),
            chance: Cell::new(0.0),
            amount: Cell::new(1),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            range_x: Cell::new(0.0),
            range_y: Cell::new(0.0),
            range_length_min: Cell::new(0.0),
            range_length_max: Cell::new(0.0),
            rotate_effect: Cell::new(false),
            effect_param: Cell::new(3.0),
            team_color: Cell::new(false),
            parentize_effects: Cell::new(false),
            color: Cell::new(Color::white),
            effect: Cell::new(crate::content::fx::Fx::missile_trail().this()),
            counter: Cell::new(0.0),
        };
        this.display.set(false);
        this
    }

    /// `MoveEffectAbility()`
    pub fn new() -> &'static MoveEffectAbility {
        leak(Self::new_part())
    }
}

impl MoveEffectAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        if Vars::headless() {
            return;
        }
        let me = this.part::<MoveEffectAbility>();
        me.counter.set(me.counter.get() + Time::get().delta);
        let vel = *unit.vel();
        let fogged = Vars::player_opt().is_some_and(|p| unit.in_fog_to(p.team()));
        if vel.len2() >= me.min_velocity.get() * me.min_velocity.get()
            && (me.counter.get() >= me.interval.get() || (me.chance.get() > 0.0 && Mathf::chance_delta(me.chance.get() as f64)))
            && !fogged
        {
            let mut v1 = Vec2::default();
            if me.range_length_max.get() > 0.0 {
                let mut v2 = Vec2::default();
                v2.rnd(Mathf::random_range(me.range_length_min.get(), me.range_length_max.get()));
                v1.trns_xy(unit.rotation() - 90.0, me.x.get(), me.y.get()).add(&v2);
            } else {
                v1.trns_xy(unit.rotation() - 90.0, me.x.get() + Mathf::range(me.range_x.get()), me.y.get() + Mathf::range(me.range_y.get()));
            }

            me.counter.set(java_rem(me.counter.get(), me.interval.get()));
            for _ in 0..me.amount.get() {
                me.effect.get().at_full(
                    v1.x + unit.x(),
                    v1.y + unit.y(),
                    (if me.rotate_effect.get() { unit.rotation() } else { me.effect_param.get() }) + me.rotation.get(),
                    if me.team_color.get() { unit.team().color.get() } else { me.color.get() },
                    if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(unit.clone())) } else { None },
                );
            }
        }
    }
}

/// Java `%` on floats.
fn java_rem(a: f32, b: f32) -> f32 {
    a % b
}
