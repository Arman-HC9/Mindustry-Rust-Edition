// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawMultiWeave.java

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

/// `DrawMultiWeave`
#[derive(Clone)]
pub struct DrawMultiWeave {
    pub draw_block: DrawBlock,
    pub weave: RefCell<TextureRegion>,
    pub glow: RefCell<TextureRegion>,
    pub rotate_speed: Cell<f32>,
    pub rotate_speed2: Cell<f32>,
    pub fade_weave: Cell<bool>,
    pub glow_color: Cell<Color>,
    pub weave_color: Cell<Color>,
    pub pulse: Cell<f32>,
    pub pulse_scl: Cell<f32>,
}

impl std::ops::Deref for DrawMultiWeave {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawMultiWeave, draw_block, DrawMultiWeave::DVT);

impl DrawMultiWeave {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawMultiWeave",
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawMultiWeave()`.
    pub fn new_part() -> DrawMultiWeave {
        DrawMultiWeave {
            draw_block: DrawBlock::new_part(),
            weave: RefCell::new(Default::default()),
            glow: RefCell::new(Default::default()),
            rotate_speed: Cell::new(1.0),
            rotate_speed2: Cell::new(-0.9),
            fade_weave: Cell::new(false),
            glow_color: Cell::new(Color::rgbaf(1.0, 0.4, 0.4, 0.8)),
            weave_color: Cell::new(Color::white),
            pulse: Cell::new(0.3),
            pulse_scl: Cell::new(10.0),
        }
    }

    /// `DrawMultiWeave()`
    pub fn new() -> &'static DrawMultiWeave {
        leak(Self::new_part())
    }
}

impl DrawMultiWeave {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawMultiWeave>()
            .expect("ClassCastException: DrawMultiWeave");
        Draw::color_c(&d.weave_color.get());
        if d.fade_weave.get() {
            Draw::alpha(build.warmup());
        }
        let tp = build.total_progress();
        Draw::rect_rot(
            &d.weave.borrow(),
            build.x(),
            build.y(),
            tp * d.rotate_speed.get(),
        );
        Draw::rect_rot(
            &d.weave.borrow(),
            build.x(),
            build.y(),
            tp * d.rotate_speed.get() * d.rotate_speed2.get(),
        );
        Draw::blend(Blending::additive);
        let gc = d.glow_color.get();
        Draw::color_ca(
            &gc,
            build.warmup()
                * (gc.a
                    * (1.0 - d.pulse.get() + Mathf::absin_time(d.pulse_scl.get(), d.pulse.get()))),
        );
        Draw::rect_rot(
            &d.glow.borrow(),
            build.x(),
            build.y(),
            tp * d.rotate_speed.get(),
        );
        Draw::rect_rot(
            &d.glow.borrow(),
            build.x(),
            build.y(),
            tp * d.rotate_speed.get() * d.rotate_speed2.get(),
        );
        Draw::blend_reset();
        Draw::reset();
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawMultiWeave>()
            .expect("ClassCastException: DrawMultiWeave");
        if d.fade_weave.get() {
            Vec::new()
        } else {
            vec![d.weave.borrow().clone()]
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawMultiWeave>()
            .expect("ClassCastException: DrawMultiWeave");
        *d.weave.borrow_mut() = Core::atlas().find(&format!("{}-weave", block.block().name));
        *d.glow.borrow_mut() = Core::atlas().find(&format!("{}-weave-glow", block.block().name));
    }
}
