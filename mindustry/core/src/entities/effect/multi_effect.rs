// port of: Mindustry-160.8/core/src/mindustry/entities/effect/MultiEffect.java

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
use std::cell::RefCell;

use crate::entities::effect_class::{leak, Effect, EffectVt};

/// `MultiEffect`
pub struct MultiEffect {
    pub effect: Effect,
    pub effects: RefCell<Vec<&'static dyn crate::entities::effect_class::EffectT>>,
}

impl std::ops::Deref for MultiEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(MultiEffect, effect, MultiEffect::VT);

impl MultiEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.MultiEffect", create: Self::create_impl, ..Effect::VT };

    /// `create(float x, float y, float rotation, Color color, Object data)`
    pub fn create_impl(this: &dyn EffectT, x: f32, y: f32, rotation: f32, color: Color, data: Option<arc_core::rt::java::AnyObj>) {
        let me = this.find_class::<MultiEffect>().expect("MultiEffect");
        if !me.should_create() {
            return;
        }

        let effects = me.effects.borrow().clone();
        for effect in effects {
            effect.create(x, y, rotation, color, data.clone());
        }
    }


    /// The fields and the constructor body of `MultiEffect()`.
    pub fn new_part() -> MultiEffect {
        MultiEffect {
            effect: Effect::new_part(),
            effects: RefCell::new(Vec::new()),
        }
    }

    /// `MultiEffect()`
    pub fn new() -> &'static MultiEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }

    /// The fields and the constructor body of `MultiEffect(Effect... effects)`.
    pub fn new_part_effects(effects: Vec<&'static dyn crate::entities::effect_class::EffectT>) -> MultiEffect {
        let this = MultiEffect {
            effect: Effect::new_part(),
            effects: RefCell::new(Vec::new()),
        };
        *this.effects.borrow_mut() = effects;
        this
    }

    /// `MultiEffect(Effect... effects)`
    pub fn new_effects(effects: Vec<&'static dyn crate::entities::effect_class::EffectT>) -> &'static MultiEffect {
        let b = leak(Self::new_part_effects(effects));
        Effect::init_part(b);
        b
    }
}
