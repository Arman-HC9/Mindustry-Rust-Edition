// port of: Mindustry-160.8/core/src/mindustry/entities/part/EffectSpawnerPart.java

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
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::entities::part::draw_part::{DrawPartT, PartParams};
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::entities::part::draw_part::{leak, DrawPart, DrawPartVt};

/// `EffectSpawnerPart`
#[derive(Clone)]
pub struct EffectSpawnerPart {
    pub draw_part: DrawPart,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub width: Cell<f32>,
    pub height: Cell<f32>,
    pub rotation: Cell<f32>,
    pub mirror: Cell<bool>,
    pub effect_rot: Cell<f32>,
    pub effect_rand_rot: Cell<f32>,
    /// If >0, the interval, in ticks, between effect spawns.
    pub effect_interval: Cell<f32>,
    /// If >0, this is the interval at 0 progress. useProgress is ignored.
    pub effect_interval_from: Cell<f32>,
    pub effect_chance: Cell<f32>,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub effect_color: Cell<Color>,
    /// If true, effectChance will be scaled by progress.
    pub use_progress: Cell<bool>,
    pub progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    /// Shows the spawn rectangles in red.
    pub debug_draw: Cell<bool>,
    pub effect_interval_state: Cell<f32>,
}

impl std::ops::Deref for EffectSpawnerPart {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        &self.draw_part
    }
}

crate::impl_draw_part!(EffectSpawnerPart, draw_part, EffectSpawnerPart::PVT);

impl EffectSpawnerPart {
    pub const PVT: DrawPartVt = DrawPartVt { class_name: "mindustry.entities.part.EffectSpawnerPart", draw: Self::draw_impl, ..DrawPart::PVT };

    /// `draw(PartParams params)`
    pub fn draw_impl(this: &dyn DrawPartT, params: &PartParams) {
        use arc_core::graphics::color::Color;
        let me = this.find_class::<EffectSpawnerPart>().expect("EffectSpawnerPart");
        if me.debug_draw.get() {
            for i in 0..(if me.mirror.get() { 2 } else { 1 }) {
                let sign = if i == 0 { 1.0 } else { -1.0 };
                let rot = params.rotation + (me.rotation.get() * sign);
                let mut v1 = Vec2::new(me.x.get() * sign, me.y.get());
                v1.rotate(params.rotation - 90.0);
                v1.add_xy(params.x, params.y);

                let z = Draw::get_z();
                Draw::z(crate::graphics::layer::Layer::buildBeam);
                Draw::color_c(&Color::red);
                Draw::rect_name_rot_wh("error", v1.x, v1.y, me.width.get(), me.height.get(), rot - 90.0);
                Draw::color();
                Draw::z(z);
            }
        }

        if crate::vars::Vars::state().is_paused() {
            return;
        }

        let real_interval = if me.effect_interval_from.get() > 0.0 { Mathf::lerp(me.effect_interval_from.get(), me.effect_interval.get(), me.progress.borrow().get_clamp(params)) } else { me.effect_interval.get() };

        for i in 0..(if me.mirror.get() { 2 } else { 1 }) {
            let fire = !crate::vars::Vars::state().is_paused() && (if real_interval > 0.0 {
                me.effect_interval_state.set(me.effect_interval_state.get() + Time::get().delta);
                me.effect_interval_state.get() >= real_interval
            } else {
                Mathf::chance_delta((me.effect_chance.get() * (if me.use_progress.get() { me.progress.borrow().get_clamp(params) } else { 1.0 })) as f64)
            });
            if fire {
                let sign = if i == 0 { 1.0 } else { -1.0 };
                let rot = params.rotation + (me.rotation.get() * sign);
                let mut v1 = Vec2::new(me.x.get() * sign, me.y.get());
                v1.rotate(params.rotation - 90.0);
                v1.add_xy(params.x, params.y);
                let mut v2 = Vec2::new(Mathf::random_range(-me.height.get() * 0.5, me.height.get() * 0.5), Mathf::random_range(-me.width.get() * 0.5, me.width.get() * 0.5));
                v2.rotate(rot);
                v1.add_xy(v2.x, v2.y);

                me.effect.get().at_full(v1.x, v1.y, rot + (me.effect_rot.get() * sign) + Mathf::random_range(-me.effect_rand_rot.get(), me.effect_rand_rot.get()), me.effect_color.get(), None);
                if real_interval > 0.0 {
                    me.effect_interval_state.set(me.effect_interval_state.get() % real_interval);
                }
            }
        }
    }


    /// The fields and the constructor body of `EffectSpawnerPart()`.
    pub fn new_part() -> EffectSpawnerPart {
        EffectSpawnerPart {
            draw_part: DrawPart::new_part(),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            width: Cell::new(0.0),
            height: Cell::new(0.0),
            rotation: Cell::new(0.0),
            mirror: Cell::new(false),
            effect_rot: Cell::new(0.0),
            effect_rand_rot: Cell::new(0.0),
            effect_interval: Cell::new(0.0),
            effect_interval_from: Cell::new(0.0),
            effect_chance: Cell::new(0.1),
            effect: Cell::new(crate::content::fx::Fx::spark_shoot().this()),
            effect_color: Cell::new(Color::white),
            use_progress: Cell::new(true),
            progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            debug_draw: Cell::new(false),
            effect_interval_state: Cell::new(0.0),
        }
    }

    /// `EffectSpawnerPart()`
    pub fn new() -> &'static EffectSpawnerPart {
        leak(Self::new_part())
    }
}
