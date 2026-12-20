// port of: Mindustry-160.8/core/src/mindustry/entities/effect/TriangleEffect.java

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

/// `TriangleEffect`
pub struct TriangleEffect {
    pub effect: Effect,
    /// Triangle color.
    pub color_from: Cell<Color>,
    /// Triangle color.
    pub color_to: Cell<Color>,
    /// Gives the effect flipping compatability like casing effects.
    pub flippable: Cell<bool>,
    /// Triangle position interpolation. Also used as a fallback.
    pub interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    /// Width interpolation. Null to use interp.
    pub width_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    /// Height interpolation. Null to use interp.
    pub height_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    /// Triangle color interpolation. Null to use interp.
    pub color_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    /// Controls the starting and ending positions of the triangle.
    pub start_x: Cell<f32>,
    /// Controls the starting and ending positions of the triangle.
    pub start_y: Cell<f32>,
    /// Controls the starting and ending positions of the triangle.
    pub end_x: Cell<f32>,
    /// Controls the starting and ending positions of the triangle.
    pub end_y: Cell<f32>,
    /// Triangle light properties.
    pub light_scl: Cell<f32>,
    /// Triangle light properties.
    pub light_opacity_from: Cell<f32>,
    /// Triangle light properties.
    pub light_opacity_to: Cell<f32>,
    /// Color of the light the triangle emits.
    pub light_color: Cell<Option<Color>>,
    /// Controls the initial and final positions of each point on the triangle.
    pub width_from: Cell<f32>,
    /// Controls the initial and final positions of each point on the triangle.
    pub width_to: Cell<f32>,
    /// Controls the initial and final positions of each point on the triangle.
    pub height_from: Cell<f32>,
    /// Controls the initial and final positions of each point on the triangle.
    pub height_to: Cell<f32>,
    /// Whether the rotation adds with the parent
    pub use_rotation: Cell<bool>,
    /// Spin in degrees/tick.
    pub spin: Cell<i32>,
    /// Rotation offset.
    pub offset: Cell<f32>,
}

impl std::ops::Deref for TriangleEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(TriangleEffect, effect, TriangleEffect::VT);

impl TriangleEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.TriangleEffect", init: Self::init_impl, render: Self::render_impl, ..Effect::VT };

    /// `init()`
    pub fn init_impl(this: &dyn EffectT) {
        let me = this.find_class::<TriangleEffect>().expect("TriangleEffect");
        if me.width_interp.get().is_none() {
            me.width_interp.set(Some(me.interp.get()));
        }
        if me.height_interp.get().is_none() {
            me.height_interp.set(Some(me.interp.get()));
        }
        if me.color_interp.get().is_none() {
            me.color_interp.set(Some(me.interp.get()));
        }
    }

    /// `render(EffectContainer e)`
    pub fn render_impl(this: &dyn EffectT, e: &mut EffectContainer) {
        let me = this.find_class::<TriangleEffect>().expect("TriangleEffect");
        let real_rotation = if me.use_rotation.get() { if me.flippable.get() { e.rotation.abs() } else { e.rotation } } else { me.base_rotation.get() };
        let _flip = if me.flippable.get() { -Mathf::sign(e.rotation) } else { 1 };
        let rawfin = e.fin();
        let col_fin = e.fin_interp(me.interp.get());
        let width = me.width_interp.get().unwrap().apply_range(me.width_from.get(), me.width_to.get(), Mathf::curve_range(rawfin, 0.0, 1.0));
        let height = me.height_interp.get().unwrap().apply_range(me.height_from.get(), me.height_to.get(), Mathf::curve_range(rawfin, 0.0, 1.0));
        let light_opac = me.color_interp.get().unwrap().apply_range(me.light_opacity_from.get(), me.light_opacity_to.get(), Mathf::curve_range(rawfin, 0.0, 1.0));

        let cx = me.interp.get().apply_range(me.start_x.get(), me.end_x.get(), Mathf::curve_range(rawfin, 0.0, 1.0));
        let cy = me.interp.get().apply_range(me.start_y.get(), me.end_y.get(), Mathf::curve_range(rawfin, 0.0, 1.0));
        let mut pos = Vec2::new(cx, cy);
        pos.rotate(real_rotation);

        Draw::color_lerp(&me.color_from.get(), &me.color_to.get(), col_fin);
        let light_color = me.light_color.get().unwrap_or_else(Draw::get_color);

        Drawf::tri(pos.x + e.x, pos.y + e.y, width, height, real_rotation + me.offset.get() + e.time * me.spin.get() as f32);
        Drawf::light(pos.x + e.x, pos.y + e.y, me.light_scl.get(), &light_color, light_opac * Draw::get_color_alpha());
    }


    /// The fields and the constructor body of `TriangleEffect()`.
    pub fn new_part() -> TriangleEffect {
        TriangleEffect {
            effect: Effect::new_part(),
            color_from: Cell::new(Color::white),
            color_to: Cell::new(Color::white),
            flippable: Cell::new(false),
            interp: Cell::new(&arc_core::math::interp::linear),
            width_interp: Cell::new(None),
            height_interp: Cell::new(None),
            color_interp: Cell::new(None),
            start_x: Cell::new(0.0),
            start_y: Cell::new(0.0),
            end_x: Cell::new(0.0),
            end_y: Cell::new(0.0),
            light_scl: Cell::new(8.0),
            light_opacity_from: Cell::new(0.6),
            light_opacity_to: Cell::new(0.0),
            light_color: Cell::new(None),
            width_from: Cell::new(4.0),
            width_to: Cell::new(0.0),
            height_from: Cell::new(4.0),
            height_to: Cell::new(4.0),
            use_rotation: Cell::new(true),
            spin: Cell::new(0),
            offset: Cell::new(0.0),
        }
    }

    /// `TriangleEffect()`
    pub fn new() -> &'static TriangleEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }
}
