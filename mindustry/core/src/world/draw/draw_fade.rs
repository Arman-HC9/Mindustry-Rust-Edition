// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawFade.java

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
use arc_core::graphics::color::Color;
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

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawFade`
#[derive(Clone)]
pub struct DrawFade {
    pub draw_block: DrawBlock,
    pub suffix: RefCell<String>,
    pub alpha: Cell<f32>,
    pub scale: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub region: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawFade {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawFade, draw_block, DrawFade::DVT);

impl DrawFade {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawFade",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawFade()`.
    pub fn new_part() -> DrawFade {
        DrawFade {
            draw_block: DrawBlock::new_part(),
            suffix: RefCell::new(String::from("-top")),
            alpha: Cell::new(0.6),
            scale: Cell::new(3.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            region: RefCell::new(Default::default()),
        }
    }

    /// `DrawFade()`
    pub fn new() -> &'static DrawFade {
        leak(Self::new_part())
    }
}

impl DrawFade {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawFade>()
            .expect("ClassCastException: DrawFade");
        Draw::alpha(
            Mathf::absin(build.total_progress(), d.scale.get(), d.alpha.get()) * build.warmup(),
        );
        Draw::rect_region(
            &d.region.borrow(),
            build.x() + d.x.get(),
            build.y() + d.y.get(),
        );
        Draw::reset();
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawFade>()
            .expect("ClassCastException: DrawFade");
        *d.region.borrow_mut() =
            Core::atlas().find(&format!("{}{}", block.block().name, d.suffix.borrow()));
    }
}
