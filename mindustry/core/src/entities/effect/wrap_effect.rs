// port of: Mindustry-160.8/core/src/mindustry/entities/effect/WrapEffect.java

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

/// `WrapEffect`
pub struct WrapEffect {
    pub effect_base: Effect,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub color: Cell<Color>,
    pub rotation: Cell<f32>,
}

impl std::ops::Deref for WrapEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect_base
    }
}

crate::impl_effect!(WrapEffect, effect_base, WrapEffect::VT);

impl WrapEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.WrapEffect", init: Self::init_impl, render: |_, _| {}, create: Self::create_impl };

    /// `init()`
    pub fn init_impl(this: &dyn EffectT) {
        let me = this.find_class::<WrapEffect>().expect("WrapEffect");
        let effect = me.effect.get();
        effect.init();
        me.effect_base.clip.set(effect.clip.get());
        me.effect_base.lifetime.set(effect.lifetime.get());
    }

    /// `create(float x, float y, float rotation, Color color, Object data)`
    pub fn create_impl(this: &dyn EffectT, x: f32, y: f32, _rotation: f32, _color: Color, data: Option<arc_core::rt::java::AnyObj>) {
        let me = this.find_class::<WrapEffect>().expect("WrapEffect");
        me.effect.get().create(x, y, me.rotation.get(), me.color.get(), data);
    }


    /// The fields and the constructor body of `WrapEffect()`.
    pub fn new_part() -> WrapEffect {
        WrapEffect {
            effect_base: Effect::new_part(),
            effect: Cell::new(crate::content::fx::Fx::none().this()),
            color: Cell::new(Color::white),
            rotation: Cell::new(0.0),
        }
    }

    /// `WrapEffect()`
    pub fn new() -> &'static WrapEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }

    /// The fields and the constructor body of `WrapEffect(Effect effect, Color color)`.
    pub fn new_part_effect_color(effect: &'static dyn crate::entities::effect_class::EffectT, color: Color) -> WrapEffect {
        let this = WrapEffect {
            effect_base: Effect::new_part(),
            effect: Cell::new(crate::content::fx::Fx::none().this()),
            color: Cell::new(Color::white),
            rotation: Cell::new(0.0),
        };
        this.effect.set(effect);
        this.color.set(color);
        this
    }

    /// `WrapEffect(Effect effect, Color color)`
    pub fn new_effect_color(effect: &'static dyn crate::entities::effect_class::EffectT, color: Color) -> &'static WrapEffect {
        let b = leak(Self::new_part_effect_color(effect, color));
        Effect::init_part(b);
        b
    }

    /// The fields and the constructor body of `WrapEffect(Effect effect, Color color, float rotation)`.
    pub fn new_part_effect_color_rotation(effect: &'static dyn crate::entities::effect_class::EffectT, color: Color, rotation: f32) -> WrapEffect {
        let this = WrapEffect {
            effect_base: Effect::new_part(),
            effect: Cell::new(crate::content::fx::Fx::none().this()),
            color: Cell::new(Color::white),
            rotation: Cell::new(0.0),
        };
        this.effect.set(effect);
        this.color.set(color);
        this.rotation.set(rotation);
        this
    }

    /// `WrapEffect(Effect effect, Color color, float rotation)`
    pub fn new_effect_color_rotation(effect: &'static dyn crate::entities::effect_class::EffectT, color: Color, rotation: f32) -> &'static WrapEffect {
        let b = leak(Self::new_part_effect_color_rotation(effect, color, rotation));
        Effect::init_part(b);
        b
    }
}
