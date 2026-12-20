// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawFrames.java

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
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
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
#[allow(unused_imports)]
use std::cell::RefCell;

use std::cell::Cell;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawFrames`
#[derive(Clone)]
pub struct DrawFrames {
    pub draw_block: DrawBlock,
    /// Number of frames to draw.
    pub frames: Cell<i32>,
    /// Ticks between frames.
    pub interval: Cell<f32>,
    /// If true, frames wil alternate back and forth in a sine wave.
    pub sine: Cell<bool>,
    pub regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for DrawFrames {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawFrames, draw_block, DrawFrames::DVT);

impl DrawFrames {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawFrames",
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawFrames()`.
    pub fn new_part() -> DrawFrames {
        DrawFrames {
            draw_block: DrawBlock::new_part(),
            frames: Cell::new(3),
            interval: Cell::new(5.0),
            sine: Cell::new(true),
            regions: RefCell::new(Vec::new()),
        }
    }

    /// `DrawFrames()`
    pub fn new() -> &'static DrawFrames {
        leak(Self::new_part())
    }
}

impl DrawFrames {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawFrames>()
            .expect("ClassCastException: DrawFrames");
        let regions = d.regions.borrow();
        let idx = if d.sine.get() {
            Mathf::absin(
                build.total_progress(),
                d.interval.get(),
                d.frames.get() as f32 - 0.001,
            ) as i32
        } else {
            ((build.total_progress() / d.interval.get()) % d.frames.get() as f32) as i32
        };
        Draw::rect_region(&regions[idx as usize], build.x(), build.y());
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawFrames>()
            .expect("ClassCastException: DrawFrames");
        vec![d.regions.borrow()[0].clone()]
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawFrames>()
            .expect("ClassCastException: DrawFrames");
        *d.regions.borrow_mut() = (0..d.frames.get())
            .map(|i| Core::atlas().find(&format!("{}-frame{}", block.block().name, i)))
            .collect();
    }
}
