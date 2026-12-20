// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawDefault.java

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
use arc_core::graphics::g2d::texture_region::TextureRegion;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawDefault`
#[derive(Clone)]
pub struct DrawDefault {
    pub draw_block: DrawBlock,
}

impl std::ops::Deref for DrawDefault {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawDefault, draw_block, DrawDefault::DVT);

impl DrawDefault {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawDefault",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawDefault()`.
    pub fn new_part() -> DrawDefault {
        DrawDefault {
            draw_block: DrawBlock::new_part(),
        }
    }

    /// `DrawDefault()`
    pub fn new() -> &'static DrawDefault {
        leak(Self::new_part())
    }
}

impl DrawDefault {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawDefault>()
            .expect("ClassCastException: DrawDefault");
        Draw::rect_rot(
            &build.block().region.borrow(),
            build.x(),
            build.y(),
            build.drawrot(),
        );
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawDefault>()
            .expect("ClassCastException: DrawDefault");
        vec![block.block().region.borrow().clone()]
    }
}

impl DrawDefault {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        block.block().draw_default_plan_region(plan, list);
    }
}
