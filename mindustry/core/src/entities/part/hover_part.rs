// port of: Mindustry-160.8/core/src/mindustry/entities/part/HoverPart.java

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
use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::entities::part::draw_part::{leak, DrawPart, DrawPartVt};

/// `HoverPart`
#[derive(Clone)]
pub struct HoverPart {
    pub draw_part: DrawPart,
    pub radius: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub rotation: Cell<f32>,
    pub phase: Cell<f32>,
    pub stroke: Cell<f32>,
    pub min_stroke: Cell<f32>,
    pub circles: Cell<i32>,
    pub sides: Cell<i32>,
    pub color: Cell<Color>,
    pub mirror: Cell<bool>,
    pub layer: Cell<f32>,
    pub layer_offset: Cell<f32>,
}

impl std::ops::Deref for HoverPart {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        &self.draw_part
    }
}

crate::impl_draw_part!(HoverPart, draw_part, HoverPart::PVT);

impl HoverPart {
    pub const PVT: DrawPartVt = DrawPartVt { class_name: "mindustry.entities.part.HoverPart", draw: Self::draw_impl, ..DrawPart::PVT };

    /// `draw(PartParams params)`
    pub fn draw_impl(this: &dyn DrawPartT, params: &PartParams) {
        let me = this.find_class::<HoverPart>().expect("HoverPart");
        let z = Draw::get_z();
        if me.layer.get() > 0.0 {
            Draw::z(me.layer.get());
        }
        if me.under.get() && me.turret_shading.get() {
            Draw::z(z - 0.0001);
        }

        Draw::z(Draw::get_z() + me.layer_offset.get());

        let len = if me.mirror.get() && params.side_override == -1 { 2 } else { 1 };

        Draw::color_c(&me.color.get());

        for c in 0..me.circles.get() {
            let fin = (Time::get().time / me.phase.get() + c as f32 / me.circles.get() as f32) % 1.0;
            Lines::stroke((1.0 - fin) * me.stroke.get() + me.min_stroke.get());

            for s in 0..len {
                // use specific side if necessary
                let i = if params.side_override == -1 { s } else { params.side_override };

                let sign = (if i == 0 { 1 } else { -1 } * params.side_multiplier) as f32;
                let mut v1 = Vec2::new(me.x.get() * sign, me.y.get());
                v1.rotate(params.rotation - 90.0);

                let (rx, ry) = (params.x + v1.x, params.y + v1.y);

                Lines::poly_rot(rx, ry, me.sides.get(), me.radius.get() * fin, params.rotation + me.rotation.get() * sign);
            }
        }

        Draw::reset();

        Draw::z(z);
    }


    /// The fields and the constructor body of `HoverPart()`.
    pub fn new_part() -> HoverPart {
        HoverPart {
            draw_part: DrawPart::new_part(),
            radius: Cell::new(4.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            phase: Cell::new(50.0),
            stroke: Cell::new(3.0),
            min_stroke: Cell::new(0.12),
            circles: Cell::new(2),
            sides: Cell::new(4),
            color: Cell::new(Color::white),
            mirror: Cell::new(false),
            layer: Cell::new(-1.0),
            layer_offset: Cell::new(0.0),
        }
    }

    /// `HoverPart()`
    pub fn new() -> &'static HoverPart {
        leak(Self::new_part())
    }
}
