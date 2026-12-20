// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawShape.java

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

/// `DrawShape`
#[derive(Clone)]
pub struct DrawShape {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub sides: Cell<i32>,
    pub radius: Cell<f32>,
    pub time_scl: Cell<f32>,
    pub layer: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub use_warmup_radius: Cell<bool>,
}

impl std::ops::Deref for DrawShape {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawShape, draw_block, DrawShape::DVT);

impl DrawShape {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawShape",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawShape()`.
    pub fn new_part() -> DrawShape {
        DrawShape {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(crate::graphics::pal::Pal::accent),
            sides: Cell::new(4),
            radius: Cell::new(2.0),
            time_scl: Cell::new(1.0),
            layer: Cell::new(-1.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            use_warmup_radius: Cell::new(false),
        }
    }

    /// `DrawShape()`
    pub fn new() -> &'static DrawShape {
        leak(Self::new_part())
    }
}

impl DrawShape {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawShape>()
            .expect("ClassCastException: DrawShape");
        let pz = Draw::get_z();
        if d.layer.get() > 0.0 {
            Draw::z(d.layer.get());
        }
        Draw::color_c(&d.color.get());
        Fill::poly_rot(
            build.x() + d.x.get(),
            build.y() + d.y.get(),
            d.sides.get(),
            if d.use_warmup_radius.get() {
                d.radius.get() * build.warmup()
            } else {
                d.radius.get()
            },
            build.total_progress() * d.time_scl.get(),
        );
        Draw::reset();
        Draw::z(pz);
    }
}
