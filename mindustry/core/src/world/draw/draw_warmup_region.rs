// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawWarmupRegion.java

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
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawWarmupRegion`
#[derive(Clone)]
pub struct DrawWarmupRegion {
    pub draw_block: DrawBlock,
    pub sin_mag: Cell<f32>,
    pub sin_scl: Cell<f32>,
    pub color: Cell<Color>,
    pub region: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawWarmupRegion {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawWarmupRegion, draw_block, DrawWarmupRegion::DVT);

impl DrawWarmupRegion {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawWarmupRegion",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawWarmupRegion()`.
    pub fn new_part() -> DrawWarmupRegion {
        DrawWarmupRegion {
            draw_block: DrawBlock::new_part(),
            sin_mag: Cell::new(0.6),
            sin_scl: Cell::new(8.0),
            color: Cell::new(Color::value_of("ff9b59")),
            region: RefCell::new(Default::default()),
        }
    }

    /// `DrawWarmupRegion()`
    pub fn new() -> &'static DrawWarmupRegion {
        leak(Self::new_part())
    }
}

impl DrawWarmupRegion {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawWarmupRegion>()
            .expect("ClassCastException: DrawWarmupRegion");
        Draw::color_c(&d.color.get());
        Draw::alpha(
            build.warmup() * (1.0 - d.sin_mag.get())
                + Mathf::absin(Time::get().time, d.sin_scl.get(), d.sin_mag.get()) * build.warmup(),
        );
        Draw::rect_region(&d.region.borrow(), build.x(), build.y());
        Draw::reset();
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawWarmupRegion>()
            .expect("ClassCastException: DrawWarmupRegion");
        *d.region.borrow_mut() = Core::atlas().find(&format!("{}-top", block.block().name));
    }
}
