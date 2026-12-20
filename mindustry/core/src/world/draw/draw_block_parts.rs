// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawBlockParts.java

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

/// `DrawBlockParts`
#[derive(Clone)]
pub struct DrawBlockParts {
    pub draw_block: DrawBlock,
    pub parts: RefCell<Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>>,
    pub preview: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawBlockParts {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawBlockParts, draw_block, DrawBlockParts::DVT);

impl DrawBlockParts {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawBlockParts",
        draw_plan: Self::draw_plan_impl,
        get_regions_to_outline: Self::regions_to_outline_impl,
        draw: Self::draw_impl,
        load: Self::load_impl,
        icons: Self::icons_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawBlockParts()`.
    pub fn new_part() -> DrawBlockParts {
        DrawBlockParts {
            draw_block: DrawBlock::new_part(),
            parts: RefCell::new(Vec::new()),
            preview: RefCell::new(Default::default()),
        }
    }

    /// `DrawBlockParts()`
    pub fn new() -> &'static DrawBlockParts {
        leak(Self::new_part())
    }
}

impl DrawBlockParts {
    #[allow(unused_variables)]
    fn regions_to_outline_impl(
        this: &dyn DrawBlockT,
        block: &dyn BlockT,
        out: &mut Vec<TextureRegion>,
    ) {
        let d = this
            .find_class::<DrawBlockParts>()
            .expect("ClassCastException: DrawBlockParts");
        for part in d.parts.borrow().iter() {
            part.get_outlines(out);
        }
    }

    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawBlockParts>()
            .expect("ClassCastException: DrawBlockParts");
        let parts = d.parts.borrow();
        if !parts.is_empty() {
            let progress = build.progress();
            crate::entities::part::draw_part::DrawPart::with_params(|params| {
                params.set(
                    build.warmup(),
                    1.0 - progress,
                    1.0 - progress,
                    0.0,
                    0.0,
                    0.0,
                    build.x(),
                    build.y(),
                    build.rotdeg(),
                );
                for part in parts.iter() {
                    part.draw(params);
                }
            });
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawBlockParts>()
            .expect("ClassCastException: DrawBlockParts");
        *d.preview.borrow_mut() = Core::atlas().find(&format!("{}-preview", block.block().name));
        for part in d.parts.borrow().iter() {
            part.load(&block.block().name);
        }
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawBlockParts>()
            .expect("ClassCastException: DrawBlockParts");
        if d.preview.borrow().found() {
            vec![d.preview.borrow().clone()]
        } else {
            Vec::new()
        }
    }
}

impl DrawBlockParts {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawBlockParts>().expect("ClassCastException: DrawBlockParts");
        if d.preview.borrow().found() {
            Draw::rect_rot(&d.preview.borrow(), plan.drawx(), plan.drawy(), if block.block().rotate.get() { plan.rotation.get() as f32 * 90.0 - 90.0 } else { 0.0 });
        }
    }
}
