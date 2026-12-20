// port of: Mindustry-160.8/core/src/mindustry/entities/effect/ExplosionEffect.java

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::entities::effect_class::{leak, Effect, EffectVt};

/// `ExplosionEffect`
pub struct ExplosionEffect {
    pub effect: Effect,
    pub wave_color: Cell<Color>,
    pub smoke_color: Cell<Color>,
    pub spark_color: Cell<Color>,
    pub wave_life: Cell<f32>,
    pub wave_stroke: Cell<f32>,
    pub wave_rad: Cell<f32>,
    pub wave_rad_base: Cell<f32>,
    pub spark_stroke: Cell<f32>,
    pub spark_rad: Cell<f32>,
    pub spark_len: Cell<f32>,
    pub smoke_size: Cell<f32>,
    pub smoke_size_base: Cell<f32>,
    pub smoke_rad: Cell<f32>,
    pub smokes: Cell<i32>,
    pub sparks: Cell<i32>,
}

impl std::ops::Deref for ExplosionEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(ExplosionEffect, effect, ExplosionEffect::VT);

impl ExplosionEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.ExplosionEffect", ..Effect::VT };

    /// The fields and the constructor body of `ExplosionEffect()`.
    pub fn new_part() -> ExplosionEffect {
        let this = ExplosionEffect {
            effect: Effect::new_part(),
            wave_color: Cell::new(crate::graphics::pal::Pal::missileYellow),
            smoke_color: Cell::new(Color::gray),
            spark_color: Cell::new(crate::graphics::pal::Pal::missileYellowBack),
            wave_life: Cell::new(6.0),
            wave_stroke: Cell::new(3.0),
            wave_rad: Cell::new(15.0),
            wave_rad_base: Cell::new(2.0),
            spark_stroke: Cell::new(1.0),
            spark_rad: Cell::new(23.0),
            spark_len: Cell::new(3.0),
            smoke_size: Cell::new(4.0),
            smoke_size_base: Cell::new(0.5),
            smoke_rad: Cell::new(23.0),
            smokes: Cell::new(5),
            sparks: Cell::new(4),
        };
        this.clip.set(100.0);
        this.lifetime.set(22.0);
        this
    }

    /// `ExplosionEffect()`
    pub fn new() -> &'static ExplosionEffect {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::angles::Angles;
        use arc_core::math::mathf::Mathf;
        use arc_core::math::scaled::Scaled;
        let b = leak(Self::new_part());
        Effect::init_part(b);
        *b.effect.renderer.borrow_mut() = std::rc::Rc::new(move |e| {
            Draw::color_c(&b.wave_color.get());

            e.scaled(b.wave_life.get(), |i| {
                Lines::stroke(b.wave_stroke.get() * i.fout());
                Lines::circle(e.x, e.y, b.wave_rad_base.get() + i.fin() * b.wave_rad.get());
            });

            Draw::color_c(&b.smoke_color.get());

            if b.smoke_size.get() > 0.0 {
                Angles::rand_len_vectors(e.id as i64, b.smokes.get(), 2.0 + b.smoke_rad.get() * e.finpow(), |x: f32, y: f32| {
                    Fill::circle(e.x + x, e.y + y, e.fout() * b.smoke_size.get() + b.smoke_size_base.get());
                });
            }

            Draw::color_c(&b.spark_color.get());
            Lines::stroke(e.fout() * b.spark_stroke.get());

            Angles::rand_len_vectors((e.id + 1) as i64, b.sparks.get(), 1.0 + b.spark_rad.get() * e.finpow(), |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * b.spark_len.get());
                crate::graphics::drawf::Drawf::light(e.x + x, e.y + y, e.fout() * b.spark_len.get() * 4.0, &b.spark_color.get(), 0.7);
            });
        });
        b
    }
}
