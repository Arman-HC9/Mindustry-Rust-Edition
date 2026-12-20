// port of: Mindustry-160.8/core/src/mindustry/entities/effect/ParticleEffect.java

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
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::entities::effect_class::{leak, Effect, EffectVt};

/// `ParticleEffect`
pub struct ParticleEffect {
    pub effect: Effect,
    /// Particle color.
    pub color_from: Cell<Color>,
    /// Particle color.
    pub color_to: Cell<Color>,
    /// Number of particles created.
    pub particles: Cell<i32>,
    /// If true, the particle's length is set in a random range from 0 to length.
    pub rand_length: Cell<bool>,
    /// Gives the effect flipping compatability like casing effects.
    pub casing_flip: Cell<bool>,
    pub cone: Cell<f32>,
    pub length: Cell<f32>,
    pub base_length: Cell<f32>,
    /// Particle size/length/radius interpolation.
    pub interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    /// Particle size interpolation. Null to use interp.
    pub size_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    /// Particle color interpolation. Null to use interp.
    pub color_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    /// Offset position of the particle.
    pub offset_x: Cell<f32>,
    /// Offset position of the particle.
    pub offset_y: Cell<f32>,
    /// Particle light properties.
    pub light_scl: Cell<f32>,
    /// Particle light properties.
    pub light_opacity: Cell<f32>,
    /// Color of the light each particle emits.
    pub light_color: Cell<Option<Color>>,
    /// Spin in degrees per tick.
    pub spin: Cell<f32>,
    /// Controls the initial and final sprite sizes.
    pub size_from: Cell<f32>,
    /// Controls the initial and final sprite sizes.
    pub size_to: Cell<f32>,
    /// Controls the amount of ticks the effect waits before changing size.
    pub size_change_start: Cell<f32>,
    /// Controls the amount of ticks the effect waits before changing width.
    pub width_change_start: Cell<f32>,
    /// Controls the amount of ticks the effect waits before changing height.
    pub height_change_start: Cell<f32>,
    /// Whether the rotation adds with the parent
    pub use_rotation: Cell<bool>,
    /// Rotation offset.
    pub offset: Cell<f32>,
    /// Sprite to draw.
    pub region: RefCell<String>,
    /// Particle width and height properties as a ratio of its radius. Does nothing to line particles.
    pub width_from: Cell<f32>,
    /// Particle width and height properties as a ratio of its radius. Does nothing to line particles.
    pub width_to: Cell<f32>,
    /// Particle width and height properties as a ratio of its radius. Does nothing to line particles.
    pub height_from: Cell<f32>,
    /// Particle width and height properties as a ratio of its radius. Does nothing to line particles.
    pub height_to: Cell<f32>,
    /// Particle width interpolation. Null to use sizeInterp.
    pub width_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    /// Particle height interpolation. Null to use sizeInterp.
    pub height_interp: Cell<Option<&'static dyn arc_core::math::interp::Interp>>,
    pub line: Cell<bool>,
    pub stroke_from: Cell<f32>,
    pub stroke_to: Cell<f32>,
    pub len_from: Cell<f32>,
    pub len_to: Cell<f32>,
    pub cap: Cell<bool>,
    pub tex: RefCell<Option<TextureRegion>>,
}

impl std::ops::Deref for ParticleEffect {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        &self.effect
    }
}

crate::impl_effect!(ParticleEffect, effect, ParticleEffect::VT);

impl ParticleEffect {
    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.effect.ParticleEffect", init: Self::init_impl, render: Self::render_impl, ..Effect::VT };

    /// `init()`
    pub fn init_impl(this: &dyn EffectT) {
        let me = this.find_class::<ParticleEffect>().expect("ParticleEffect");
        me.clip.set(java_fmax(me.clip.get(), me.length.get() + java_fmax(me.size_from.get(), me.size_to.get())));
        me.size_change_start.set(Mathf::clamp(me.size_change_start.get(), 0.0, me.lifetime.get()));
        if me.size_interp.get().is_none() {
            me.size_interp.set(Some(me.interp.get()));
        }
        if me.width_interp.get().is_none() {
            me.width_interp.set(me.size_interp.get());
        }
        if me.height_interp.get().is_none() {
            me.height_interp.set(me.size_interp.get());
        }
        if me.color_interp.get().is_none() {
            me.color_interp.set(Some(me.interp.get()));
        }
    }

    /// `render(EffectContainer e)`
    pub fn render_impl(this: &dyn EffectT, e: &mut EffectContainer) {
        use arc_core::math::rand::Rand;
        let me = this.find_class::<ParticleEffect>().expect("ParticleEffect");
        if me.tex.borrow().is_none() {
            *me.tex.borrow_mut() = Some(Core::atlas().find(&me.region.borrow()));
        }
        let tex = me.tex.borrow().clone().unwrap();

        let real_rotation = if me.use_rotation.get() { if me.casing_flip.get() { e.rotation.abs() } else { e.rotation } } else { me.base_rotation.get() };
        let flip = if me.casing_flip.get() { -Mathf::sign(e.rotation) } else { 1 } as f32;
        let rawfin = e.fin();
        let fin = e.fin_interp(me.interp.get());
        let col_fin = e.fin_interp(me.color_interp.get().unwrap());
        let lifetime = me.lifetime.get();
        let size_interp = me.size_interp.get().unwrap();
        let rad = size_interp.apply_range(me.size_from.get(), me.size_to.get(), Mathf::curve_range(rawfin, me.size_change_start.get() / lifetime, 1.0)) * 2.0;
        let width = rad * me.width_interp.get().unwrap().apply_range(me.width_from.get(), me.width_to.get(), Mathf::curve_range(rawfin, me.width_change_start.get() / lifetime, 1.0));
        let height = rad * me.height_interp.get().unwrap().apply_range(me.height_from.get(), me.height_to.get(), Mathf::curve_range(rawfin, me.height_change_start.get() / lifetime, 1.0));
        let ox = e.x + Angles::trnsx_xy(real_rotation, me.offset_x.get() * flip, me.offset_y.get());
        let oy = e.y + Angles::trnsy_xy(real_rotation, me.offset_x.get() * flip, me.offset_y.get());

        Draw::color_lerp(&me.color_from.get(), &me.color_to.get(), col_fin);
        let light_color = me.light_color.get().unwrap_or_else(Draw::get_color);
        let mut rand = Rand::new();
        let mut rv = Vec2::default();

        if me.line.get() {
            Lines::stroke(size_interp.apply_range(me.stroke_from.get(), me.stroke_to.get(), rawfin));
            let len = size_interp.apply_range(me.len_from.get(), me.len_to.get(), rawfin);

            rand.set_seed(e.id as i64);
            for _ in 0..me.particles.get() {
                let l = me.length.get() * fin + me.base_length.get();
                rv.trns(real_rotation + rand.range(me.cone.get()), if !me.rand_length.get() { l } else { rand.random(l) });
                let (x, y) = (rv.x, rv.y);

                Lines::line_angle_cap(ox + x, oy + y, Mathf::angle(x, y), len, me.cap.get());
                Drawf::light(ox + x, oy + y, len * me.light_scl.get(), &light_color, me.light_opacity.get() * Draw::get_color_alpha());
            }
        } else {
            rand.set_seed(e.id as i64);
            for _ in 0..me.particles.get() {
                let l = me.length.get() * fin + me.base_length.get();
                rv.trns(real_rotation + rand.range(me.cone.get()), if !me.rand_length.get() { l } else { rand.random(l) });
                let (x, y) = (rv.x, rv.y);

                Draw::rect_rot_wh(&tex, ox + x, oy + y, width, height / tex.ratio(), real_rotation + me.offset.get() + e.time * me.spin.get());
                Drawf::light(ox + x, oy + y, rad * me.light_scl.get(), &light_color, me.light_opacity.get() * Draw::get_color_alpha());
            }
        }
    }


    /// The fields and the constructor body of `ParticleEffect()`.
    pub fn new_part() -> ParticleEffect {
        ParticleEffect {
            effect: Effect::new_part(),
            color_from: Cell::new(Color::white),
            color_to: Cell::new(Color::white),
            particles: Cell::new(6),
            rand_length: Cell::new(true),
            casing_flip: Cell::new(false),
            cone: Cell::new(180.0),
            length: Cell::new(20.0),
            base_length: Cell::new(0.0),
            interp: Cell::new(&arc_core::math::interp::linear),
            size_interp: Cell::new(None),
            color_interp: Cell::new(None),
            offset_x: Cell::new(0.0),
            offset_y: Cell::new(0.0),
            light_scl: Cell::new(2.0),
            light_opacity: Cell::new(0.6),
            light_color: Cell::new(None),
            spin: Cell::new(0.0),
            size_from: Cell::new(2.0),
            size_to: Cell::new(0.0),
            size_change_start: Cell::new(0.0),
            width_change_start: Cell::new(0.0),
            height_change_start: Cell::new(0.0),
            use_rotation: Cell::new(true),
            offset: Cell::new(0.0),
            region: RefCell::new(String::from("circle")),
            width_from: Cell::new(1.0),
            width_to: Cell::new(1.0),
            height_from: Cell::new(1.0),
            height_to: Cell::new(1.0),
            width_interp: Cell::new(None),
            height_interp: Cell::new(None),
            line: Cell::new(false),
            stroke_from: Cell::new(2.0),
            stroke_to: Cell::new(0.0),
            len_from: Cell::new(4.0),
            len_to: Cell::new(2.0),
            cap: Cell::new(true),
            tex: RefCell::new(None),
        }
    }

    /// `ParticleEffect()`
    pub fn new() -> &'static ParticleEffect {
        let b = leak(Self::new_part());
        Effect::init_part(b);
        b
    }
}
