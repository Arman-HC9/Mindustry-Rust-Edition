// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawPulseShape.java

#[allow(unused_imports)]
use crate::gen_::Buildingc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use crate::vars::Vars;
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

/// `DrawPulseShape`
#[derive(Clone)]
pub struct DrawPulseShape {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub stroke: Cell<f32>,
    pub time_scl: Cell<f32>,
    pub min_stroke: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub radius_scl: Cell<f32>,
    pub layer: Cell<f32>,
    pub square: Cell<bool>,
}

impl std::ops::Deref for DrawPulseShape {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawPulseShape, draw_block, DrawPulseShape::DVT);

impl DrawPulseShape {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawPulseShape",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawPulseShape(boolean square)`.
    pub fn new_part_square(square: bool) -> DrawPulseShape {
        let this = DrawPulseShape {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(crate::graphics::pal::Pal::accent),
            stroke: Cell::new(2.0),
            time_scl: Cell::new(100.0),
            min_stroke: Cell::new(0.2),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            radius_scl: Cell::new(1.0),
            layer: Cell::new(-1.0),
            square: Cell::new(true),
        };
        this.square.set(square);
        this
    }

    /// `DrawPulseShape(boolean square)`
    pub fn new_square(square: bool) -> &'static DrawPulseShape {
        leak(Self::new_part_square(square))
    }

    /// The fields and the constructor body of `DrawPulseShape()`.
    pub fn new_part() -> DrawPulseShape {
        DrawPulseShape {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(crate::graphics::pal::Pal::accent),
            stroke: Cell::new(2.0),
            time_scl: Cell::new(100.0),
            min_stroke: Cell::new(0.2),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            radius_scl: Cell::new(1.0),
            layer: Cell::new(-1.0),
            square: Cell::new(true),
        }
    }

    /// `DrawPulseShape()`
    pub fn new() -> &'static DrawPulseShape {
        leak(Self::new_part())
    }
}

impl DrawPulseShape {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawPulseShape>()
            .expect("ClassCastException: DrawPulseShape");
        let pz = Draw::get_z();
        if d.layer.get() > 0.0 {
            Draw::z(d.layer.get());
        }
        let f = 1.0 - (Time::get().time / d.time_scl.get()) % 1.0;
        let rad =
            build.block().size.get() as f32 * Vars::tilesize as f32 / 2.0 * d.radius_scl.get();
        Draw::color_c(&d.color.get());
        Lines::stroke((d.stroke.get() * f + d.min_stroke.get()) * build.warmup());
        let (bx, by) = (build.x() + d.x.get(), build.y() + d.y.get());
        if d.square.get() {
            Lines::square(bx, by, (1.0 + (1.0 - f) * rad).min(rad));
        } else {
            let r = (Mathf::clamp01(2.0 - f * 2.0) * rad - f - 0.2).max(0.0);
            let w = Mathf::clamp01(0.5 - f) * rad * 2.0;
            Lines::begin_line();
            for i in 0..4 {
                let p = Geometry::d4(i);
                Lines::line_point(
                    bx + p.x as f32 * r + p.y as f32 * w,
                    by + p.y as f32 * r - p.x as f32 * w,
                );
                if f < 0.5 {
                    Lines::line_point(
                        bx + p.x as f32 * r - p.y as f32 * w,
                        by + p.y as f32 * r + p.x as f32 * w,
                    );
                }
            }
            Lines::end_line_wrap(true);
        }
        Draw::reset();
        Draw::z(pz);
    }
}
