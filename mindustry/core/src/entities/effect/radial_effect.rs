// port of: Mindustry-160.8/core/src/mindustry/entities/effect/RadialEffect.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
#[allow(unused_imports)]
use arc_core::math::geom::vec2::Vec2;
#[allow(unused_imports)]
use arc_core::math::scaled::Scaled;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::entities::effect_class::{EffectContainer, EffectT};
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::Cell;

use crate::entities::effect_class::{leak, Effect, EffectVt};

/// `RadialEffect`
pub struct RadialEffect {
    pub effect_base: Effect,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub rotation_spacing: Cell<f32>,
    pub rotation_offset: Cell<f32>,
    pub effect_rotation_offset: Cell<f32>,
    pub length_offset: Cell<f32>,
    pub amount: Cell<i32>,
}

impl std::ops::Deref for RadialEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect_base
    }
}

crate::impl_effect!(RadialEffect, effect_base, RadialEffect::VT);

impl RadialEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.RadialEffect", create: Self::create_impl, ..Effect::VT };

    /// `create(float x, float y, float rotation, Color color, Object data)`
    pub fn create_impl(this: &dyn EffectT, x: f32, y: f32, mut rotation: f32, color: Color, data: Option<arc_core::rt::java::AnyObj>) {
        let me = this.find_class::<RadialEffect>().expect("RadialEffect");
        if !me.effect_base.should_create() {
            return;
        }

        rotation += me.rotation_offset.get();

        for _ in 0..me.amount.get() {
            me.effect.get().create(x + Angles::trnsx(rotation, me.length_offset.get()), y + Angles::trnsy(rotation, me.length_offset.get()), rotation + me.effect_rotation_offset.get(), color, data.clone());
            rotation += me.rotation_spacing.get();
        }
    }


    /// The fields and the constructor body of `RadialEffect()`.
    pub fn new_part() -> RadialEffect {
        let this = RadialEffect {
            effect_base: Effect::new_part(),
            effect: Cell::new(crate::content::fx::Fx::none().this()),
            rotation_spacing: Cell::new(90.0),
            rotation_offset: Cell::new(0.0),
            effect_rotation_offset: Cell::new(0.0),
            length_offset: Cell::new(0.0),
            amount: Cell::new(4),
        };
        this.clip.set(100.0);
        this
    }

    /// `RadialEffect()`
    pub fn new() -> &'static RadialEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }

    /// The fields and the constructor body of `RadialEffect(Effect effect, int amount, float spacing, float lengthOffset, float effectRotationOffset)`.
    pub fn new_part_effect_amount_spacing_length_offset_effect_rotation_offset(effect: &'static dyn crate::entities::effect_class::EffectT, amount: i32, spacing: f32, length_offset: f32, effect_rotation_offset: f32) -> RadialEffect {
        let this = Self::new_part();
        this.amount.set(amount);
        this.effect.set(effect);
        this.effect_rotation_offset.set(effect_rotation_offset);
        this.rotation_spacing.set(spacing);
        this.length_offset.set(length_offset);
        this
    }

    /// `RadialEffect(Effect effect, int amount, float spacing, float lengthOffset, float effectRotationOffset)`
    pub fn new_effect_amount_spacing_length_offset_effect_rotation_offset(effect: &'static dyn crate::entities::effect_class::EffectT, amount: i32, spacing: f32, length_offset: f32, effect_rotation_offset: f32) -> &'static RadialEffect {
        let this = Self::new();
        this.amount.set(amount);
        this.effect.set(effect);
        this.effect_rotation_offset.set(effect_rotation_offset);
        this.rotation_spacing.set(spacing);
        this.length_offset.set(length_offset);
        this
    }

    /// The fields and the constructor body of `RadialEffect(Effect effect, int amount, float spacing, float lengthOffset)`.
    pub fn new_part_effect_amount_spacing_length_offset(effect: &'static dyn crate::entities::effect_class::EffectT, amount: i32, spacing: f32, length_offset: f32) -> RadialEffect {
        Self::new_part_effect_amount_spacing_length_offset_effect_rotation_offset(effect, amount, spacing, length_offset, 0.0)
    }

    /// `RadialEffect(Effect effect, int amount, float spacing, float lengthOffset)`
    pub fn new_effect_amount_spacing_length_offset(effect: &'static dyn crate::entities::effect_class::EffectT, amount: i32, spacing: f32, length_offset: f32) -> &'static RadialEffect {
        Self::new_effect_amount_spacing_length_offset_effect_rotation_offset(effect, amount, spacing, length_offset, 0.0)
    }
}
