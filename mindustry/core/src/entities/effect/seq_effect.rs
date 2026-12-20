// port of: Mindustry-160.8/core/src/mindustry/entities/effect/SeqEffect.java

#[allow(unused_imports)]
use arc_core::math::mathf::java_fmax;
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

/// `SeqEffect`
pub struct SeqEffect {
    pub effect: Effect,
    pub effects: RefCell<Vec<&'static dyn crate::entities::effect_class::EffectT>>,
}

impl std::ops::Deref for SeqEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(SeqEffect, effect, SeqEffect::VT);

impl SeqEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.SeqEffect", init: Self::init_impl, render: Self::render_impl, ..Effect::VT };

    /// `init()`
    pub fn init_impl(this: &dyn EffectT) {
        let me = this.find_class::<SeqEffect>().expect("SeqEffect");
        me.lifetime.set(0.0);
        for f in me.effects.borrow().iter() {
            f.init();
            me.clip.set(java_fmax(me.clip.get(), f.clip.get()));
            me.lifetime.set(me.lifetime.get() + f.lifetime.get());
        }
    }

    /// `render(EffectContainer e)`
    pub fn render_impl(this: &dyn EffectT, e: &mut EffectContainer) {
        let me = this.find_class::<SeqEffect>().expect("SeqEffect");
        let life = e.time;
        let mut sum = 0.0;
        for (i, fx) in me.effects.borrow().iter().enumerate() {
            if life <= fx.lifetime.get() + sum {
                {
                    let mut cont = e.inner();
                    cont.set(e.id + i as i32, e.color, life - sum, fx.lifetime.get(), e.rotation, e.x, e.y, e.data.clone());
                    fx.render_container(&mut cont);
                }
                me.clip.set(java_fmax(me.clip.get(), fx.clip.get()));
                break;
            }
            sum += fx.lifetime.get();
        }
    }


    /// The fields and the constructor body of `SeqEffect()`.
    pub fn new_part() -> SeqEffect {
        let this = SeqEffect {
            effect: Effect::new_part(),
            effects: RefCell::new(Vec::new()),
        };
        this.clip.set(100.0);
        this
    }

    /// `SeqEffect()`
    pub fn new() -> &'static SeqEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }

    /// The fields and the constructor body of `SeqEffect(Effect... effects)`.
    pub fn new_part_effects(effects: Vec<&'static dyn crate::entities::effect_class::EffectT>) -> SeqEffect {
        let this = Self::new_part();
        *this.effects.borrow_mut() = effects;
        this
    }

    /// `SeqEffect(Effect... effects)`
    pub fn new_effects(effects: Vec<&'static dyn crate::entities::effect_class::EffectT>) -> &'static SeqEffect {
        let this = Self::new();
        *this.effects.borrow_mut() = effects;
        this
    }
}
