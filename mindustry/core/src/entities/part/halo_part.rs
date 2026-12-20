// port of: Mindustry-160.8/core/src/mindustry/entities/part/HaloPart.java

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

/// `HaloPart`
#[derive(Clone)]
pub struct HaloPart {
    pub draw_part: DrawPart,
    pub hollow: Cell<bool>,
    pub tri: Cell<bool>,
    pub shapes: Cell<i32>,
    pub sides: Cell<i32>,
    pub radius: Cell<f32>,
    pub radius_to: Cell<f32>,
    pub stroke: Cell<f32>,
    pub stroke_to: Cell<f32>,
    pub tri_length: Cell<f32>,
    pub tri_length_to: Cell<f32>,
    pub halo_radius: Cell<f32>,
    pub halo_radius_to: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub shape_rotation: Cell<f32>,
    pub move_x: Cell<f32>,
    pub move_y: Cell<f32>,
    pub shape_move_rot: Cell<f32>,
    pub halo_rotate_speed: Cell<f32>,
    pub halo_rotation: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub color: Cell<Color>,
    pub color_to: Cell<Option<Color>>,
    pub mirror: Cell<bool>,
    pub clamp_progress: Cell<bool>,
    pub progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    pub layer: Cell<f32>,
    pub layer_offset: Cell<f32>,
}

impl std::ops::Deref for HaloPart {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        &self.draw_part
    }
}

crate::impl_draw_part!(HaloPart, draw_part, HaloPart::PVT);

impl HaloPart {
    pub const PVT: DrawPartVt = DrawPartVt { class_name: "mindustry.entities.part.HaloPart", draw: Self::draw_impl, ..DrawPart::PVT };

    /// `draw(PartParams params)`
    pub fn draw_impl(this: &dyn DrawPartT, params: &PartParams) {
        let me = this.find_class::<HaloPart>().expect("HaloPart");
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
        let tri_len = if me.tri_length_to.get() < 0.0 { me.tri_length.get() } else { Mathf::lerp(me.tri_length.get(), me.tri_length_to.get(), prog) };
        let str_ = if me.stroke_to.get() < 0.0 { me.stroke.get() } else { Mathf::lerp(me.stroke.get(), me.stroke_to.get(), prog) };
        let halo_rad = if me.halo_radius_to.get() < 0.0 { me.halo_radius.get() } else { Mathf::lerp(me.halo_radius.get(), me.halo_radius_to.get(), prog) };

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

            let halo_rot = (me.halo_rotation.get() + me.halo_rotate_speed.get() * Time::get().time) * sign;

            for v in 0..me.shapes.get() {
                let rot = halo_rot + v as f32 * 360.0 / me.shapes.get() as f32 + params.rotation;
                let (shape_x, shape_y) = (Angles::trnsx(rot, halo_rad) + rx, Angles::trnsy(rot, halo_rad) + ry);
                let point_rot = rot + me.shape_move_rot.get() * prog * sign + me.shape_rotation.get() * sign + base_rot * sign;

                if me.tri.get() {
                    if rad > 0.001 && tri_len > 0.001 {
                        Drawf::tri(shape_x, shape_y, rad, tri_len, point_rot);
                    }
                } else if !me.hollow.get() {
                    if rad > 0.001 {
                        Fill::poly_rot(shape_x, shape_y, me.sides.get(), rad, point_rot);
                    }
                } else if str_ > 0.001 {
                    Lines::stroke(str_);
                    Lines::poly_rot(shape_x, shape_y, me.sides.get(), rad, point_rot);
                    Lines::stroke(1.0);
                }
            }

            Draw::color();
        }

        Draw::z(z);
    }


    /// The fields and the constructor body of `HaloPart()`.
    pub fn new_part() -> HaloPart {
        HaloPart {
            draw_part: DrawPart::new_part(),
            hollow: Cell::new(false),
            tri: Cell::new(false),
            shapes: Cell::new(3),
            sides: Cell::new(3),
            radius: Cell::new(3.0),
            radius_to: Cell::new(-1.0),
            stroke: Cell::new(1.0),
            stroke_to: Cell::new(-1.0),
            tri_length: Cell::new(1.0),
            tri_length_to: Cell::new(-1.0),
            halo_radius: Cell::new(10.0),
            halo_radius_to: Cell::new(-1.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            shape_rotation: Cell::new(0.0),
            move_x: Cell::new(0.0),
            move_y: Cell::new(0.0),
            shape_move_rot: Cell::new(0.0),
            halo_rotate_speed: Cell::new(0.0),
            halo_rotation: Cell::new(0.0),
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

    /// `HaloPart()`
    pub fn new() -> &'static HaloPart {
        leak(Self::new_part())
    }
}
