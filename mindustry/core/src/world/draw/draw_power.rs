// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawPower.java

#[allow(unused_imports)]
use crate::gen_::Buildingc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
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

/// `DrawPower`
#[derive(Clone)]
pub struct DrawPower {
    pub draw_block: DrawBlock,
    pub empty_region: RefCell<TextureRegion>,
    pub full_region: RefCell<TextureRegion>,
    pub suffix: RefCell<String>,
    pub draw_plan: Cell<bool>,
    /// If false, fades between emptyRegion and fullRegion instead of mixcol between empty and full colors.
    pub mixcol: Cell<bool>,
    pub empty_light_color: Cell<Color>,
    pub full_light_color: Cell<Color>,
    /// Any number <=0 disables layer changes.
    pub layer: Cell<f32>,
}

impl std::ops::Deref for DrawPower {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawPower, draw_block, DrawPower::DVT);

impl DrawPower {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawPower",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawPower()`.
    pub fn new_part() -> DrawPower {
        DrawPower {
            draw_block: DrawBlock::new_part(),
            empty_region: RefCell::new(Default::default()),
            full_region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-power")),
            draw_plan: Cell::new(true),
            mixcol: Cell::new(true),
            empty_light_color: Cell::new(Color::value_of("f8c266")),
            full_light_color: Cell::new(Color::value_of("fb9567")),
            layer: Cell::new(-1.0),
        }
    }

    /// `DrawPower()`
    pub fn new() -> &'static DrawPower {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `DrawPower(String suffix)`.
    pub fn new_part_suffix(suffix: &str) -> DrawPower {
        let this = DrawPower {
            draw_block: DrawBlock::new_part(),
            empty_region: RefCell::new(Default::default()),
            full_region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-power")),
            draw_plan: Cell::new(true),
            mixcol: Cell::new(true),
            empty_light_color: Cell::new(Color::value_of("f8c266")),
            full_light_color: Cell::new(Color::value_of("fb9567")),
            layer: Cell::new(-1.0),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this
    }

    /// `DrawPower(String suffix)`
    pub fn new_suffix(suffix: &str) -> &'static DrawPower {
        leak(Self::new_part_suffix(suffix))
    }
}

impl DrawPower {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawPower>()
            .expect("ClassCastException: DrawPower");
        let z = Draw::get_z();
        if d.layer.get() > 0.0 {
            Draw::z(d.layer.get());
        }
        let status = build
            .power()
            .as_ref()
            .expect("NullPointerException: power")
            .status.get();
        if d.mixcol.get() {
            Draw::color_lerp(
                &d.empty_light_color.get(),
                &d.full_light_color.get(),
                status,
            );
            if d.empty_region.borrow().found() {
                Draw::rect_region(&d.empty_region.borrow(), build.x(), build.y());
            } else {
                Fill::square(
                    build.x(),
                    build.y(),
                    (Vars::tilesize as f32 * build.block().size.get() as f32 / 2.0 - 1.0)
                        * Draw::xscl(),
                );
            }
        } else {
            Draw::rect_region(&d.empty_region.borrow(), build.x(), build.y());
            Draw::alpha(status);
            Draw::rect_region(&d.full_region.borrow(), build.x(), build.y());
        }
        Draw::color();
        Draw::z(z);
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawPower>()
            .expect("ClassCastException: DrawPower");
        if !d.mixcol.get() && d.empty_region.borrow().found() {
            vec![d.empty_region.borrow().clone()]
        } else {
            Vec::new()
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawPower>()
            .expect("ClassCastException: DrawPower");
        let n = &block.block().name;
        let suffix = d.suffix.borrow().clone();
        if d.mixcol.get() {
            *d.empty_region.borrow_mut() = Core::atlas().find(&format!("{n}{suffix}"));
        } else {
            *d.empty_region.borrow_mut() = Core::atlas().find(&format!("{n}{suffix}-empty"));
            *d.full_region.borrow_mut() = Core::atlas().find(&format!("{n}{suffix}-full"));
        }
    }
}

impl DrawPower {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawPower>().expect("ClassCastException: DrawPower");
        if !d.draw_plan.get() || d.mixcol.get() || !d.empty_region.borrow().found() {
            return;
        }
        Draw::rect_region(&d.empty_region.borrow(), plan.drawx(), plan.drawy());
    }
}
