// port of: Mindustry-160.8/core/src/mindustry/entities/part/ShapePart.java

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

/// `ShapePart`
#[derive(Clone)]
pub struct ShapePart {
    pub draw_part: DrawPart,
    pub circle: Cell<bool>,
    pub hollow: Cell<bool>,
    pub sides: Cell<i32>,
    pub radius: Cell<f32>,
    pub radius_to: Cell<f32>,
    pub stroke: Cell<f32>,
    pub stroke_to: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub rotation: Cell<f32>,
    pub move_x: Cell<f32>,
    pub move_y: Cell<f32>,
    pub move_rot: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub color: Cell<Color>,
    pub color_to: Cell<Option<Color>>,
    pub mirror: Cell<bool>,
    pub clamp_progress: Cell<bool>,
    pub progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    pub layer: Cell<f32>,
    pub layer_offset: Cell<f32>,
}

impl std::ops::Deref for ShapePart {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        &self.draw_part
    }
}

crate::impl_draw_part!(ShapePart, draw_part, ShapePart::PVT);

impl ShapePart {
    pub const PVT: DrawPartVt = DrawPartVt { class_name: "mindustry.entities.part.ShapePart", draw: Self::draw_impl, ..DrawPart::PVT };

    /// `draw(PartParams params)`
    pub fn draw_impl(this: &dyn DrawPartT, params: &PartParams) {
        let me = this.find_class::<ShapePart>().expect("ShapePart");
        let z = Draw::get_z();
        if me.layer.get() > 0.0 {
            Draw::z(me.layer.get());
        }
        if me.under.get() && me.turret_shading.get() {
            Draw::z(z - 0.0001);
        }

        Draw::z(Draw::get_z() + me.layer_offset.get());

        let prog = me.progress.borrow().get_clamp_opt(params, me.clamp_progress.get());
        let base_rot = Time::get().time * me.rotate_speed.get();
        let rad = if me.radius_to.get() < 0.0 { me.radius.get() } else { Mathf::lerp(me.radius.get(), me.radius_to.get(), prog) };
        let str_ = if me.stroke_to.get() < 0.0 { me.stroke.get() } else { Mathf::lerp(me.stroke.get(), me.stroke_to.get(), prog) };

        let len = if me.mirror.get() && params.side_override == -1 { 2 } else { 1 };

        for s in 0..len {
            // use specific side if necessary
            let i = if params.side_override == -1 { s } else { params.side_override };

            let sign = (if i == 0 { 1 } else { -1 } * params.side_multiplier) as f32;
            let mut v1 = Vec2::new((me.x.get() + me.move_x.get() * prog) * sign, me.y.get() + me.move_y.get() * prog);
            v1.rotate(params.rotation - 90.0);

            let (rx, ry) = (params.x + v1.x, params.y + v1.y);

            match me.color_to.get() {
                Some(to) => Draw::color_lerp(&me.color.get(), &to, prog),
                None => Draw::color_c(&me.color.get()),
            }

            if !me.hollow.get() {
                if !me.circle.get() {
                    Fill::poly_rot(rx, ry, me.sides.get(), rad, me.move_rot.get() * prog * sign + params.rotation - 90.0 * sign + me.rotation.get() * sign + base_rot * sign);
                } else {
                    Fill::circle(rx, ry, rad);
                }
            } else if str_ > 0.0001 {
                Lines::stroke(str_);
                if !me.circle.get() {
                    Lines::poly_rot(rx, ry, me.sides.get(), rad, me.move_rot.get() * prog * sign + params.rotation - 90.0 * sign + me.rotation.get() * sign + base_rot * sign);
                } else {
                    Lines::circle(rx, ry, rad);
                }
                Lines::stroke(1.0);
            }
            Draw::color();
        }

        Draw::z(z);
    }


    /// The fields and the constructor body of `ShapePart()`.
    pub fn new_part() -> ShapePart {
        ShapePart {
            draw_part: DrawPart::new_part(),
            circle: Cell::new(false),
            hollow: Cell::new(false),
            sides: Cell::new(3),
            radius: Cell::new(3.0),
            radius_to: Cell::new(-1.0),
            stroke: Cell::new(1.0),
            stroke_to: Cell::new(-1.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            move_x: Cell::new(0.0),
            move_y: Cell::new(0.0),
            move_rot: Cell::new(0.0),
            rotate_speed: Cell::new(0.0),
            color: Cell::new(Color::white),
            color_to: Cell::new(None),
            mirror: Cell::new(false),
            clamp_progress: Cell::new(true),
            progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            layer: Cell::new(-1.0),
            layer_offset: Cell::new(0.0),
        }
    }

    /// `ShapePart()`
    pub fn new() -> &'static ShapePart {
        leak(Self::new_part())
    }
}
