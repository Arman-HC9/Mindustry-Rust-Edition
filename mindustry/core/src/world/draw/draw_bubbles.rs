// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawBubbles.java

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

/// `DrawBubbles`
#[derive(Clone)]
pub struct DrawBubbles {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub amount: Cell<i32>,
    pub sides: Cell<i32>,
    pub stroke_min: Cell<f32>,
    pub spread: Cell<f32>,
    pub time_scl: Cell<f32>,
    pub recurrence: Cell<f32>,
    pub radius: Cell<f32>,
    pub fill: Cell<bool>,
}

impl std::ops::Deref for DrawBubbles {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawBubbles, draw_block, DrawBubbles::DVT);

impl DrawBubbles {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawBubbles",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawBubbles(Color color)`.
    pub fn new_part_color(color: Color) -> DrawBubbles {
        let this = DrawBubbles {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("7457ce")),
            amount: Cell::new(12),
            sides: Cell::new(8),
            stroke_min: Cell::new(0.2),
            spread: Cell::new(3.0),
            time_scl: Cell::new(30.0),
            recurrence: Cell::new(6.0),
            radius: Cell::new(3.0),
            fill: Cell::new(false),
        };
        this.color.set(color);
        this
    }

    /// `DrawBubbles(Color color)`
    pub fn new_color(color: Color) -> &'static DrawBubbles {
        leak(Self::new_part_color(color))
    }

    /// The fields and the constructor body of `DrawBubbles()`.
    pub fn new_part() -> DrawBubbles {
        DrawBubbles {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("7457ce")),
            amount: Cell::new(12),
            sides: Cell::new(8),
            stroke_min: Cell::new(0.2),
            spread: Cell::new(3.0),
            time_scl: Cell::new(30.0),
            recurrence: Cell::new(6.0),
            radius: Cell::new(3.0),
            fill: Cell::new(false),
        }
    }

    /// `DrawBubbles()`
    pub fn new() -> &'static DrawBubbles {
        leak(Self::new_part())
    }
}

impl DrawBubbles {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawBubbles>()
            .expect("ClassCastException: DrawBubbles");
        if build.warmup() <= 0.001 || !crate::graphics::lod::STATE.get().l1 {
            return;
        }
        Draw::color_c(&d.color.get());
        Draw::alpha(build.warmup() * crate::graphics::lod::STATE.get().alpha1);
        DrawBlock::with_rand(|r| r.set_seed(build.id() as i64));
        for _ in 0..d.amount.get() {
            let (x, y, rc) = DrawBlock::with_rand(|r| {
                let x = r.range(d.spread.get());
                let y = r.range(d.spread.get());
                (x, y, r.random(d.recurrence.get()))
            });
            let life = 1.0 - ((Time::get().time / d.time_scl.get() + rc) % d.recurrence.get());
            if life > 0.0 {
                let rad = (1.0 - life) * d.radius.get();
                if d.fill.get() {
                    Fill::circle(build.x() + x, build.y() + y, rad);
                } else {
                    Lines::stroke(build.warmup() * (life + d.stroke_min.get()));
                    Lines::poly(build.x() + x, build.y() + y, d.sides.get(), rad);
                }
            }
        }
        Draw::color();
    }
}
