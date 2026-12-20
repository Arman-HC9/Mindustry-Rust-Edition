// port of: Mindustry-160.8/core/src/mindustry/entities/effect/WaveEffect.java

#[allow(unused_imports)]
use arc_core::math::mathf::java_fmax;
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

/// `WaveEffect`
pub struct WaveEffect {
    pub effect: Effect,
    pub color_from: Cell<Color>,
    pub color_to: Cell<Color>,
    pub light_color: Cell<Option<Color>>,
    pub size_from: Cell<f32>,
    pub size_to: Cell<f32>,
    pub light_scl: Cell<f32>,
    pub light_opacity: Cell<f32>,
    pub sides: Cell<i32>,
    pub rotation: Cell<f32>,
    pub stroke_from: Cell<f32>,
    pub stroke_to: Cell<f32>,
    pub interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub light_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub offset_x: Cell<f32>,
    pub offset_y: Cell<f32>,
}

impl std::ops::Deref for WaveEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(WaveEffect, effect, WaveEffect::VT);

impl WaveEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.WaveEffect", init: Self::init_impl, render: Self::render_impl, ..Effect::VT };

    /// `init()`
    pub fn init_impl(this: &dyn EffectT) {
        let me = this.find_class::<WaveEffect>().expect("WaveEffect");
        me.clip.set(java_fmax(me.clip.get(), java_fmax(me.size_from.get(), me.size_to.get()) + java_fmax(me.stroke_from.get(), me.stroke_to.get())));
    }

    /// `render(EffectContainer e)`
    pub fn render_impl(this: &dyn EffectT, e: &mut EffectContainer) {
        let me = this.find_class::<WaveEffect>().expect("WaveEffect");
        let fin = e.fin();
        let ifin = e.fin_interp(me.interp.get());
        let ox = e.x + Angles::trnsx_xy(e.rotation, me.offset_x.get(), me.offset_y.get());
        let oy = e.y + Angles::trnsy_xy(e.rotation, me.offset_x.get(), me.offset_y.get());

        Draw::color_lerp(&me.color_from.get(), &me.color_to.get(), ifin);
        Lines::stroke(me.interp.get().apply_range(me.stroke_from.get(), me.stroke_to.get(), fin));

        let rad = me.interp.get().apply_range(me.size_from.get(), me.size_to.get(), fin);
        Lines::poly_rot(ox, oy, if me.sides.get() <= 0 { Lines::circle_vertices(rad) } else { me.sides.get() }, rad, me.rotation.get() + e.rotation);

        Drawf::light(ox, oy, rad * me.light_scl.get(), &me.light_color.get().unwrap_or_else(Draw::get_color), me.light_opacity.get() * e.fin_interp(me.light_interp.get()));
    }


    /// The fields and the constructor body of `WaveEffect()`.
    pub fn new_part() -> WaveEffect {
        WaveEffect {
            effect: Effect::new_part(),
            color_from: Cell::new(Color::white),
            color_to: Cell::new(Color::white),
            light_color: Cell::new(None),
            size_from: Cell::new(0.0),
            size_to: Cell::new(100.0),
            light_scl: Cell::new(3.0),
            light_opacity: Cell::new(0.8),
            sides: Cell::new(-1),
            rotation: Cell::new(0.0),
            stroke_from: Cell::new(2.0),
            stroke_to: Cell::new(0.0),
            interp: Cell::new(&arc_core::math::interp::linear),
            light_interp: Cell::new(&arc_core::math::interp::reverse),
            offset_x: Cell::new(0.0),
            offset_y: Cell::new(0.0),
        }
    }

    /// `WaveEffect()`
    pub fn new() -> &'static WaveEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }
}
