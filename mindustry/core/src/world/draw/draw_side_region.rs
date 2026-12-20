// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawSideRegion.java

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

use std::cell::RefCell;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawSideRegion`
#[derive(Clone)]
pub struct DrawSideRegion {
    pub draw_block: DrawBlock,
    pub top1: RefCell<TextureRegion>,
    pub top2: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawSideRegion {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawSideRegion, draw_block, DrawSideRegion::DVT);

impl DrawSideRegion {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawSideRegion",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        load: Self::load_impl,
        icons: Self::icons_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawSideRegion()`.
    pub fn new_part() -> DrawSideRegion {
        DrawSideRegion {
            draw_block: DrawBlock::new_part(),
            top1: RefCell::new(Default::default()),
            top2: RefCell::new(Default::default()),
        }
    }

    /// `DrawSideRegion()`
    pub fn new() -> &'static DrawSideRegion {
        leak(Self::new_part())
    }
}

impl DrawSideRegion {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawSideRegion>()
            .expect("ClassCastException: DrawSideRegion");
        Draw::rect_rot(
            &if build.rotation() > 1 {
                d.top2.borrow().clone()
            } else {
                d.top1.borrow().clone()
            },
            build.x(),
            build.y(),
            build.rotdeg(),
        );
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawSideRegion>()
            .expect("ClassCastException: DrawSideRegion");
        *d.top1.borrow_mut() = Core::atlas().find(&format!("{}-top1", block.block().name));
        *d.top2.borrow_mut() = Core::atlas().find(&format!("{}-top2", block.block().name));
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawSideRegion>()
            .expect("ClassCastException: DrawSideRegion");
        vec![d.top1.borrow().clone()]
    }
}

impl DrawSideRegion {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawSideRegion>().expect("ClassCastException: DrawSideRegion");
        Draw::rect_rot(&(if plan.rotation.get() > 1 { d.top2.borrow().clone() } else { d.top1.borrow().clone() }), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }
}
