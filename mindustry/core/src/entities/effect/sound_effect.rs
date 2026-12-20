// port of: Mindustry-160.8/core/src/mindustry/entities/effect/SoundEffect.java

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
use std::cell::{Cell, RefCell};

use crate::entities::effect_class::{leak, Effect, EffectVt};

/// `SoundEffect`
pub struct SoundEffect {
    pub effect_base: Effect,
    pub sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub min_pitch: Cell<f32>,
    pub max_pitch: Cell<f32>,
    pub min_volume: Cell<f32>,
    pub max_volume: Cell<f32>,
    pub effect: Cell<Option<&'static dyn crate::entities::effect_class::EffectT>>,
}

impl std::ops::Deref for SoundEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect_base
    }
}

crate::impl_effect!(SoundEffect, effect_base, SoundEffect::VT);

impl SoundEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.SoundEffect", init: Self::init_impl, create: Self::create_impl, ..Effect::VT };

    /// `init()`
    pub fn init_impl(this: &dyn EffectT) {
        let me = this.find_class::<SoundEffect>().expect("SoundEffect");
        if me.effect_base.start_delay.get() < 0.0 {
            me.effect_base.start_delay.set(me.effect.get().expect("NullPointerException: effect").start_delay.get());
        }
    }

    /// `create(float x, float y, float rotation, Color color, Object data)`
    pub fn create_impl(this: &dyn EffectT, x: f32, y: f32, rotation: f32, color: Color, data: Option<arc_core::rt::java::AnyObj>) {
        let me = this.find_class::<SoundEffect>().expect("SoundEffect");
        if !me.effect_base.should_create() {
            return;
        }

        let (min_pitch, max_pitch, min_volume, max_volume) = (me.min_pitch.get(), me.max_pitch.get(), me.min_volume.get(), me.max_volume.get());
        let sound = me.sound.borrow().clone();
        if me.effect_base.start_delay.get() > 0.0 {
            Time::run(me.effect_base.start_delay.get(), move || {
                sound.at_volume(x, y, Mathf::random_range(min_pitch, max_pitch), Mathf::random_range(min_volume, max_volume));
            });
        } else {
            sound.at_volume(x, y, Mathf::random_range(min_pitch, max_pitch), Mathf::random_range(min_volume, max_volume));
        }

        me.effect.get().expect("NullPointerException: effect").create(x, y, rotation, color, data);
    }


    /// The fields and the constructor body of `SoundEffect()`.
    pub fn new_part() -> SoundEffect {
        let this = SoundEffect {
            effect_base: Effect::new_part(),
            sound: RefCell::new(crate::gen_::Sounds::none()),
            min_pitch: Cell::new(0.8),
            max_pitch: Cell::new(1.2),
            min_volume: Cell::new(1.0),
            max_volume: Cell::new(1.0),
            effect: Cell::new(None),
        };
        this.start_delay.set(-1.0);
        this
    }

    /// `SoundEffect()`
    pub fn new() -> &'static SoundEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }

    /// The fields and the constructor body of `SoundEffect(Sound sound, Effect effect)`.
    pub fn new_part_sound_effect(sound: std::sync::Arc<arc_core::audio::sound::Sound>, effect: &'static dyn crate::entities::effect_class::EffectT) -> SoundEffect {
        let this = Self::new_part();
        *this.sound.borrow_mut() = sound;
        this.effect.set(Some(effect));
        this
    }

    /// `SoundEffect(Sound sound, Effect effect)`
    pub fn new_sound_effect(sound: std::sync::Arc<arc_core::audio::sound::Sound>, effect: &'static dyn crate::entities::effect_class::EffectT) -> &'static SoundEffect {
        let this = Self::new();
        *this.sound.borrow_mut() = sound;
        this.effect.set(Some(effect));
        this
    }
}
