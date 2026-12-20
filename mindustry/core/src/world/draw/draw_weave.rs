// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawWeave.java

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

/// `DrawWeave`
#[derive(Clone)]
pub struct DrawWeave {
    pub draw_block: DrawBlock,
    pub weave: RefCell<TextureRegion>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
}

impl std::ops::Deref for DrawWeave {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawWeave, draw_block, DrawWeave::DVT);

impl DrawWeave {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawWeave",
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawWeave()`.
    pub fn new_part() -> DrawWeave {
        DrawWeave {
            draw_block: DrawBlock::new_part(),
            weave: RefCell::new(Default::default()),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
        }
    }

    /// `DrawWeave()`
    pub fn new() -> &'static DrawWeave {
        leak(Self::new_part())
    }
}

impl DrawWeave {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawWeave>()
            .expect("ClassCastException: DrawWeave");
        Draw::rect_rot(
            &d.weave.borrow(),
            build.x(),
            build.y(),
            build.total_progress(),
        );
        Draw::color_c(&Pal::accent);
        Draw::alpha(build.warmup());
        let size = build.block().size.get() as f32;
        Lines::line_angle_center(
            build.x()
                + d.x.get()
                + Mathf::sin_scl(
                    build.total_progress(),
                    6.0,
                    Vars::tilesize as f32 / 3.0 * size,
                ),
            build.y() + d.y.get(),
            90.0,
            size * Vars::tilesize as f32 / 2.0,
        );
        Draw::reset();
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawWeave>()
            .expect("ClassCastException: DrawWeave");
        vec![d.weave.borrow().clone()]
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawWeave>()
            .expect("ClassCastException: DrawWeave");
        *d.weave.borrow_mut() = Core::atlas().find(&format!("{}-weave", block.block().name));
    }
}
