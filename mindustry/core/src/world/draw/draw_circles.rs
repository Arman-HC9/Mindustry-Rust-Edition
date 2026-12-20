// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawCircles.java

#[allow(unused_imports)]
use crate::gen_::Buildingc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use crate::world::block::BlockT;
#[allow(unused_imports)]
use crate::world::draw::draw_block::DrawBlockT;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::graphics::g2d::texture_region::TextureRegion;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawCircles`
#[derive(Clone)]
pub struct DrawCircles {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub amount: Cell<i32>,
    pub sides: Cell<i32>,
    pub stroke_min: Cell<f32>,
    pub stroke_max: Cell<f32>,
    pub time_scl: Cell<f32>,
    pub radius: Cell<f32>,
    pub radius_offset: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub stroke_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
}

impl std::ops::Deref for DrawCircles {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawCircles, draw_block, DrawCircles::DVT);

impl DrawCircles {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawCircles",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawCircles(Color color)`.
    pub fn new_part_color(color: Color) -> DrawCircles {
        let this = DrawCircles {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("7457ce")),
            amount: Cell::new(5),
            sides: Cell::new(15),
            stroke_min: Cell::new(0.2),
            stroke_max: Cell::new(2.0),
            time_scl: Cell::new(160.0),
            radius: Cell::new(12.0),
            radius_offset: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            stroke_interp: Cell::new(&arc_core::math::interp::pow3In),
        };
        this.color.set(color);
        this
    }

    /// `DrawCircles(Color color)`
    pub fn new_color(color: Color) -> &'static DrawCircles {
        leak(Self::new_part_color(color))
    }

    /// The fields and the constructor body of `DrawCircles()`.
    pub fn new_part() -> DrawCircles {
        DrawCircles {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("7457ce")),
            amount: Cell::new(5),
            sides: Cell::new(15),
            stroke_min: Cell::new(0.2),
            stroke_max: Cell::new(2.0),
            time_scl: Cell::new(160.0),
            radius: Cell::new(12.0),
            radius_offset: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            stroke_interp: Cell::new(&arc_core::math::interp::pow3In),
        }
    }

    /// `DrawCircles()`
    pub fn new() -> &'static DrawCircles {
        leak(Self::new_part())
    }
}

impl DrawCircles {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawCircles>()
            .expect("ClassCastException: DrawCircles");
        if build.warmup() <= 0.001 {
            return;
        }
        let c = d.color.get();
        Draw::color_ca(&c, build.warmup() * c.a);
        for i in 0..d.amount.get() {
            let life =
                (Time::get().time / d.time_scl.get() + i as f32 / d.amount.get() as f32) % 1.0;
            Lines::stroke(
                build.warmup()
                    * d.stroke_interp.get().apply_range(
                        d.stroke_max.get(),
                        d.stroke_min.get(),
                        life,
                    ),
            );
            Lines::poly(
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                d.sides.get(),
                d.radius_offset.get() + life * d.radius.get(),
            );
        }
        Draw::reset();
    }
}
