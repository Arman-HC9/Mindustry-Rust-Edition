// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawMulti.java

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

use std::cell::RefCell;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawMulti`
#[derive(Clone)]
pub struct DrawMulti {
    pub draw_block: DrawBlock,
    pub drawers: RefCell<Vec<&'static dyn crate::world::draw::draw_block::DrawBlockT>>,
}

impl std::ops::Deref for DrawMulti {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawMulti, draw_block, DrawMulti::DVT);

impl DrawMulti {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawMulti",
        draw_plan: Self::draw_plan_impl,
        get_regions_to_outline: Self::regions_to_outline_impl,
        draw: Self::draw_impl,
        draw_light: Self::draw_light_impl,
        load: Self::load_impl,
        icons: Self::icons_impl,
    };

    /// The fields and the constructor body of `DrawMulti()`.
    pub fn new_part() -> DrawMulti {
        DrawMulti {
            draw_block: DrawBlock::new_part(),
            drawers: RefCell::new(Vec::new()),
        }
    }

    /// `DrawMulti()`
    pub fn new() -> &'static DrawMulti {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `DrawMulti(DrawBlock... drawers)`.
    pub fn new_part_drawers(
        drawers: Vec<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
    ) -> DrawMulti {
        let this = DrawMulti {
            draw_block: DrawBlock::new_part(),
            drawers: RefCell::new(Vec::new()),
        };
        *this.drawers.borrow_mut() = drawers;
        this
    }

    /// `DrawMulti(DrawBlock... drawers)`
    pub fn new_drawers(
        drawers: Vec<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
    ) -> &'static DrawMulti {
        leak(Self::new_part_drawers(drawers))
    }
}

impl DrawMulti {
    #[allow(unused_variables)]
    fn regions_to_outline_impl(
        this: &dyn DrawBlockT,
        block: &dyn BlockT,
        out: &mut Vec<TextureRegion>,
    ) {
        let d = this
            .find_class::<DrawMulti>()
            .expect("ClassCastException: DrawMulti");
        for draw in d.drawers.borrow().iter() {
            draw.get_regions_to_outline(block, out);
        }
    }

    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawMulti>()
            .expect("ClassCastException: DrawMulti");
        for draw in d.drawers.borrow().iter() {
            draw.draw(build);
        }
    }

    #[allow(unused_variables)]
    fn draw_light_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawMulti>()
            .expect("ClassCastException: DrawMulti");
        for draw in d.drawers.borrow().iter() {
            draw.draw_light(build);
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawMulti>()
            .expect("ClassCastException: DrawMulti");
        for draw in d.drawers.borrow().iter() {
            draw.load(block);
        }
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawMulti>()
            .expect("ClassCastException: DrawMulti");
        d.drawers
            .borrow()
            .iter()
            .flat_map(|draw| draw.icons(block))
            .collect()
    }
}

impl DrawMulti {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawMulti>().expect("ClassCastException: DrawMulti");
        for draw in d.drawers.borrow().iter() {
            draw.draw_plan(block, plan, list);
        }
    }
}
