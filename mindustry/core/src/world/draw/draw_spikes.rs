// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawSpikes.java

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

/// `DrawSpikes`
#[derive(Clone)]
pub struct DrawSpikes {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub amount: Cell<i32>,
    pub layers: Cell<i32>,
    pub stroke: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub radius: Cell<f32>,
    pub length: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub layer_speed: Cell<f32>,
}

impl std::ops::Deref for DrawSpikes {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawSpikes, draw_block, DrawSpikes::DVT);

impl DrawSpikes {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawSpikes",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawSpikes(Color color)`.
    pub fn new_part_color(color: Color) -> DrawSpikes {
        let this = DrawSpikes {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("7457ce")),
            amount: Cell::new(10),
            layers: Cell::new(1),
            stroke: Cell::new(2.0),
            rotate_speed: Cell::new(0.8),
            radius: Cell::new(6.0),
            length: Cell::new(4.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            layer_speed: Cell::new(-1.0),
        };
        this.color.set(color);
        this
    }

    /// `DrawSpikes(Color color)`
    pub fn new_color(color: Color) -> &'static DrawSpikes {
        leak(Self::new_part_color(color))
    }

    /// The fields and the constructor body of `DrawSpikes()`.
    pub fn new_part() -> DrawSpikes {
        DrawSpikes {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("7457ce")),
            amount: Cell::new(10),
            layers: Cell::new(1),
            stroke: Cell::new(2.0),
            rotate_speed: Cell::new(0.8),
            radius: Cell::new(6.0),
            length: Cell::new(4.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            layer_speed: Cell::new(-1.0),
        }
    }

    /// `DrawSpikes()`
    pub fn new() -> &'static DrawSpikes {
        leak(Self::new_part())
    }
}

impl DrawSpikes {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawSpikes>()
            .expect("ClassCastException: DrawSpikes");
        if build.warmup() <= 0.001 {
            return;
        }
        let c = d.color.get();
        Draw::color_ca(&c, build.warmup() * c.a);
        Lines::stroke(d.stroke.get());
        let mut cur_speed = 1.0;
        for _ in 0..d.layers.get() {
            Lines::spikes_rot(
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                d.radius.get(),
                d.length.get(),
                d.amount.get(),
                build.total_progress() * d.rotate_speed.get() * cur_speed,
            );
            cur_speed *= d.layer_speed.get();
        }
        Draw::reset();
    }
}
