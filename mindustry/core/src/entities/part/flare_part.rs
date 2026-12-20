// port of: Mindustry-160.8/core/src/mindustry/entities/part/FlarePart.java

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

/// `FlarePart`
#[derive(Clone)]
pub struct FlarePart {
    pub draw_part: DrawPart,
    pub sides: Cell<i32>,
    pub radius: Cell<f32>,
    pub radius_to: Cell<f32>,
    pub stroke: Cell<f32>,
    pub inner_scl: Cell<f32>,
    pub inner_rad_scl: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub rotation: Cell<f32>,
    pub rot_move: Cell<f32>,
    pub spin_speed: Cell<f32>,
    pub follow_rotation: Cell<bool>,
    pub color1: Cell<Color>,
    pub color2: Cell<Color>,
    pub clamp_progress: Cell<bool>,
    pub progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    pub layer: Cell<f32>,
}

impl std::ops::Deref for FlarePart {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        &self.draw_part
    }
}

crate::impl_draw_part!(FlarePart, draw_part, FlarePart::PVT);

impl FlarePart {
    pub const PVT: DrawPartVt = DrawPartVt { class_name: "mindustry.entities.part.FlarePart", draw: Self::draw_impl, ..DrawPart::PVT };

    /// `draw(PartParams params)`
    pub fn draw_impl(this: &dyn DrawPartT, params: &PartParams) {
        let me = this.find_class::<FlarePart>().expect("FlarePart");
        let z = Draw::get_z();
        if me.layer.get() > 0.0 {
            Draw::z(me.layer.get());
        }

        let prog = me.progress.borrow().get_clamp_opt(params, me.clamp_progress.get());
        let i = if params.side_override == -1 { 0 } else { params.side_override };

        let sign = (if i == 0 { 1 } else { -1 } * params.side_multiplier) as f32;
        let mut v1 = Vec2::new(me.x.get() * sign, me.y.get());
        v1.rotate(params.rotation - 90.0);

        let rx = params.x + v1.x;
        let ry = params.y + v1.y;
        let rot = (if me.follow_rotation.get() { params.rotation } else { 0.0 }) + me.rot_move.get() * prog + me.rotation.get() + Time::get().time * me.spin_speed.get();
        let rad = if me.radius_to.get() < 0.0 { me.radius.get() } else { Mathf::lerp(me.radius.get(), me.radius_to.get(), prog) };

        Draw::color_c(&me.color1.get());
        for j in 0..me.sides.get() {
            Drawf::tri(rx, ry, me.stroke.get(), rad, j as f32 * 360.0 / me.sides.get() as f32 + rot);
        }

        Draw::color_c(&me.color2.get());
        for j in 0..me.sides.get() {
            Drawf::tri(rx, ry, me.stroke.get() * me.inner_scl.get(), rad * me.inner_rad_scl.get(), j as f32 * 360.0 / me.sides.get() as f32 + rot);
        }

        Draw::color();
        Draw::z(z);
    }


    /// The fields and the constructor body of `FlarePart()`.
    pub fn new_part() -> FlarePart {
        FlarePart {
            draw_part: DrawPart::new_part(),
            sides: Cell::new(4),
            radius: Cell::new(100.0),
            radius_to: Cell::new(-1.0),
            stroke: Cell::new(6.0),
            inner_scl: Cell::new(0.5),
            inner_rad_scl: Cell::new(0.33),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            rot_move: Cell::new(0.0),
            spin_speed: Cell::new(0.0),
            follow_rotation: Cell::new(false),
            color1: Cell::new(crate::graphics::pal::Pal::techBlue),
            color2: Cell::new(Color::white),
            clamp_progress: Cell::new(true),
            progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            layer: Cell::new(crate::graphics::layer::Layer::effect),
        }
    }

    /// `FlarePart()`
    pub fn new() -> &'static FlarePart {
        leak(Self::new_part())
    }
}
