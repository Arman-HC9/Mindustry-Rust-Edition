// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawPistons.java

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

/// `DrawPistons`
#[derive(Clone)]
pub struct DrawPistons {
    pub draw_block: DrawBlock,
    pub sin_mag: Cell<f32>,
    pub sin_scl: Cell<f32>,
    pub sin_offset: Cell<f32>,
    pub side_offset: Cell<f32>,
    pub len_offset: Cell<f32>,
    pub hori_offset: Cell<f32>,
    pub angle_offset: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub sides: Cell<i32>,
    pub suffix: RefCell<String>,
    pub region1: RefCell<TextureRegion>,
    pub region2: RefCell<TextureRegion>,
    pub regiont: RefCell<TextureRegion>,
    pub icon_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawPistons {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawPistons, draw_block, DrawPistons::DVT);

impl DrawPistons {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawPistons",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        load: Self::load_impl,
        icons: Self::icons_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawPistons()`.
    pub fn new_part() -> DrawPistons {
        DrawPistons {
            draw_block: DrawBlock::new_part(),
            sin_mag: Cell::new(4.0),
            sin_scl: Cell::new(6.0),
            sin_offset: Cell::new(50.0),
            side_offset: Cell::new(0.0),
            len_offset: Cell::new(-1.0),
            hori_offset: Cell::new(0.0),
            angle_offset: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            sides: Cell::new(4),
            suffix: RefCell::new(String::from("-piston")),
            region1: RefCell::new(Default::default()),
            region2: RefCell::new(Default::default()),
            regiont: RefCell::new(Default::default()),
            icon_region: RefCell::new(Default::default()),
        }
    }

    /// `DrawPistons()`
    pub fn new() -> &'static DrawPistons {
        leak(Self::new_part())
    }
}

impl DrawPistons {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawPistons>()
            .expect("ClassCastException: DrawPistons");
        for i in 0..d.sides.get() {
            let len = Mathf::absin(
                build.total_progress()
                    + d.sin_offset.get()
                    + d.side_offset.get() * d.sin_scl.get() * i as f32,
                d.sin_scl.get(),
                d.sin_mag.get(),
            ) + d.len_offset.get();
            let angle = d.angle_offset.get() + i as f32 * 360.0 / d.sides.get() as f32;
            let reg = if d.regiont.borrow().found()
                && (Mathf::equal(angle, 315.0) || Mathf::equal(angle, 135.0))
            {
                d.regiont.borrow().clone()
            } else if (135.0..315.0).contains(&angle) {
                d.region2.borrow().clone()
            } else {
                d.region1.borrow().clone()
            };
            if Mathf::equal(angle, 315.0) {
                Draw::set_yscl(-1.0);
            }
            let mut v = arc_core::math::geom::vec2::Vec2::default();
            v.trns_xy(angle, len, -d.hori_offset.get());
            Draw::rect_rot(
                &reg,
                build.x() + v.x + d.x.get(),
                build.y() + v.y + d.y.get(),
                angle,
            );
            Draw::set_yscl(1.0);
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawPistons>()
            .expect("ClassCastException: DrawPistons");
        let n = &block.block().name;
        let suffix = d.suffix.borrow().clone();
        let atlas = Core::atlas();
        *d.region1.borrow_mut() = atlas.find_or(
            &format!("{n}{suffix}0"),
            &atlas.find(&format!("{n}{suffix}")),
        );
        *d.region2.borrow_mut() = atlas.find_or(
            &format!("{n}{suffix}1"),
            &atlas.find(&format!("{n}{suffix}")),
        );
        *d.regiont.borrow_mut() = atlas.find(&format!("{n}{suffix}-t"));
        *d.icon_region.borrow_mut() = atlas.find(&format!("{n}{suffix}-icon"));
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawPistons>()
            .expect("ClassCastException: DrawPistons");
        vec![d.icon_region.borrow().clone()]
    }
}

impl DrawPistons {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawPistons>().expect("ClassCastException: DrawPistons");
        if d.icon_region.borrow().found() {
            Draw::rect_region(&d.icon_region.borrow(), plan.drawx(), plan.drawy());
        }
    }
}
