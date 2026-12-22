// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawLiquidOutputs.java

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

/// `DrawLiquidOutputs`
#[derive(Clone)]
pub struct DrawLiquidOutputs {
    pub draw_block: DrawBlock,

    pub liquid_output_regions:
        std::cell::RefCell<Vec<Vec<arc_core::graphics::g2d::texture_region::TextureRegion>>>,
}

impl std::ops::Deref for DrawLiquidOutputs {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawLiquidOutputs, draw_block, DrawLiquidOutputs::DVT);

impl DrawLiquidOutputs {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawLiquidOutputs",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawLiquidOutputs()`.
    pub fn new_part() -> DrawLiquidOutputs {
        DrawLiquidOutputs {
            draw_block: DrawBlock::new_part(),
            liquid_output_regions: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// `DrawLiquidOutputs()`
    pub fn new() -> &'static DrawLiquidOutputs {
        leak(Self::new_part())
    }
}

impl DrawLiquidOutputs {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawLiquidOutputs>()
            .expect("ClassCastException: DrawLiquidOutputs");
        let crafter = crafter_of(build.block());
        let Some(outs) = crafter.output_liquids.borrow().as_ref().map(|o| o.len()) else {
            return;
        };
        let dirs = crafter.liquid_output_directions.borrow();
        let regions = d.liquid_output_regions.borrow();
        for i in 0..outs {
            let side = if i < dirs.len() { dirs[i] } else { -1 };
            if side != -1 {
                let real_rot = (side + build.rotation()) % 4;
                Draw::rect_rot(
                    &regions[if real_rot > 1 { 1 } else { 0 }][i],
                    build.x(),
                    build.y(),
                    (real_rot * 90) as f32,
                );
            }
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawLiquidOutputs>()
            .expect("ClassCastException: DrawLiquidOutputs");
        let crafter = DrawBlock::expect_crafter(block);
        let Some(outs) = crafter
            .output_liquids
            .borrow()
            .as_ref()
            .map(|o| o.iter().map(|s| s.liquid.name.clone()).collect::<Vec<_>>())
        else {
            return;
        };
        *d.liquid_output_regions.borrow_mut() = (1..=2)
            .map(|j| {
                outs.iter()
                    .map(|n| {
                        Core::atlas().find(&format!("{}-{}-output{}", block.block().name, n, j))
                    })
                    .collect()
            })
            .collect();
    }
}

fn crafter_of(
    block: &dyn BlockT,
) -> &crate::world::blocks::production::generic_crafter::GenericCrafter {
    let c: &dyn crate::ctype::content::ContentT = block;
    c.find_class::<crate::world::blocks::production::generic_crafter::GenericCrafter>()
        .expect("ClassCastException: not a GenericCrafter")
}

impl DrawLiquidOutputs {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawLiquidOutputs>().expect("ClassCastException: DrawLiquidOutputs");
        let crafter = crafter_of(block);
        let outs = crafter.output_liquids.borrow();
        let Some(outs) = outs.as_ref() else { return };
        let dirs = crafter.liquid_output_directions.borrow();

        for i in 0..outs.len() {
            let side = if i < dirs.len() { dirs[i] } else { -1 };
            if side != -1 {
                let real_rot = (side + plan.rotation.get()) % 4;
                Draw::rect_rot(&d.liquid_output_regions.borrow()[if real_rot > 1 { 1 } else { 0 }][i], plan.drawx(), plan.drawy(), (real_rot * 90) as f32);
            }
        }
    }
}
