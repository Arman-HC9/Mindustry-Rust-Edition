// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawHeatOutput.java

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

/// `DrawHeatOutput`
#[derive(Clone)]
pub struct DrawHeatOutput {
    pub draw_block: DrawBlock,
    pub heat: RefCell<TextureRegion>,
    pub glow: RefCell<TextureRegion>,
    pub top1: RefCell<TextureRegion>,
    pub top2: RefCell<TextureRegion>,
    pub heat_color: Cell<Color>,
    pub heat_pulse: Cell<f32>,
    pub heat_pulse_scl: Cell<f32>,
    pub glow_mult: Cell<f32>,
    pub rot_offset: Cell<i32>,
    pub draw_glow: Cell<bool>,
}

impl std::ops::Deref for DrawHeatOutput {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawHeatOutput, draw_block, DrawHeatOutput::DVT);

impl DrawHeatOutput {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawHeatOutput",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawHeatOutput()`.
    pub fn new_part() -> DrawHeatOutput {
        DrawHeatOutput {
            draw_block: DrawBlock::new_part(),
            heat: RefCell::new(Default::default()),
            glow: RefCell::new(Default::default()),
            top1: RefCell::new(Default::default()),
            top2: RefCell::new(Default::default()),
            heat_color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            heat_pulse: Cell::new(0.3),
            heat_pulse_scl: Cell::new(10.0),
            glow_mult: Cell::new(1.2),
            rot_offset: Cell::new(0),
            draw_glow: Cell::new(true),
        }
    }

    /// `DrawHeatOutput()`
    pub fn new() -> &'static DrawHeatOutput {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `DrawHeatOutput(int rotOffset, boolean drawGlow)`.
    pub fn new_part_rot_offset_draw_glow(rot_offset: i32, draw_glow: bool) -> DrawHeatOutput {
        let this = DrawHeatOutput {
            draw_block: DrawBlock::new_part(),
            heat: RefCell::new(Default::default()),
            glow: RefCell::new(Default::default()),
            top1: RefCell::new(Default::default()),
            top2: RefCell::new(Default::default()),
            heat_color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            heat_pulse: Cell::new(0.3),
            heat_pulse_scl: Cell::new(10.0),
            glow_mult: Cell::new(1.2),
            rot_offset: Cell::new(0),
            draw_glow: Cell::new(true),
        };
        this.rot_offset.set(rot_offset);
        this.draw_glow.set(draw_glow);
        this
    }

    /// `DrawHeatOutput(int rotOffset, boolean drawGlow)`
    pub fn new_rot_offset_draw_glow(rot_offset: i32, draw_glow: bool) -> &'static DrawHeatOutput {
        leak(Self::new_part_rot_offset_draw_glow(rot_offset, draw_glow))
    }
}

impl DrawHeatOutput {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawHeatOutput>()
            .expect("ClassCastException: DrawHeatOutput");
        let rotdeg = ((build.rotation() + d.rot_offset.get()) * 90) as f32;
        let top = if Mathf::mod_int(build.rotation() + d.rot_offset.get(), 4) > 1 {
            d.top2.borrow().clone()
        } else {
            d.top1.borrow().clone()
        };
        Draw::rect_rot(&top, build.x(), build.y(), rotdeg);
        if let Some(heater) = build.as_heat_block() {
            if heater.heat() > 0.0 {
                Draw::z(Layer::blockAdditive);
                Draw::blend(Blending::additive);
                let hc = d.heat_color.get();
                Draw::color_ca(
                    &hc,
                    heater.heat_frac()
                        * (hc.a
                            * (1.0 - d.heat_pulse.get()
                                + Mathf::absin_time(d.heat_pulse_scl.get(), d.heat_pulse.get()))),
                );
                if d.heat.borrow().found() {
                    Draw::rect_rot(&d.heat.borrow(), build.x(), build.y(), rotdeg);
                }
                let mut c = Draw::get_color();
                c.mul_f(d.glow_mult.get());
                Draw::color_c(&c);
                if d.draw_glow.get() && d.glow.borrow().found() {
                    Draw::rect_region(&d.glow.borrow(), build.x(), build.y());
                }
                Draw::blend_reset();
                Draw::color();
            }
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawHeatOutput>()
            .expect("ClassCastException: DrawHeatOutput");
        let n = &block.block().name;
        let atlas = Core::atlas();
        *d.heat.borrow_mut() = atlas.find(&format!("{n}-heat"));
        *d.glow.borrow_mut() = atlas.find(&format!("{n}-glow"));
        *d.top1.borrow_mut() = atlas.find(&format!("{n}-top1"));
        *d.top2.borrow_mut() = atlas.find(&format!("{n}-top2"));
    }
}

impl DrawHeatOutput {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawHeatOutput>().expect("ClassCastException: DrawHeatOutput");
        let r = plan.rotation.get() + d.rot_offset.get();
        Draw::rect_rot(&(if Mathf::mod_int(r, 4) > 1 { d.top2.borrow().clone() } else { d.top1.borrow().clone() }), plan.drawx(), plan.drawy(), (r * 90) as f32);
    }
}
