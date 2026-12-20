// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawSoftParticles.java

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
use arc_core::math::angles::Angles;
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

/// `DrawSoftParticles`
#[derive(Clone)]
pub struct DrawSoftParticles {
    pub draw_block: DrawBlock,
    pub region: RefCell<TextureRegion>,
    pub color: Cell<Color>,
    pub color2: Cell<Color>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub alpha: Cell<f32>,
    pub particles: Cell<i32>,
    pub particle_life: Cell<f32>,
    pub particle_rad: Cell<f32>,
    pub particle_size: Cell<f32>,
    pub fade_margin: Cell<f32>,
    pub rotate_scl: Cell<f32>,
    pub particle_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
}

impl std::ops::Deref for DrawSoftParticles {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawSoftParticles, draw_block, DrawSoftParticles::DVT);

impl DrawSoftParticles {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawSoftParticles",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawSoftParticles()`.
    pub fn new_part() -> DrawSoftParticles {
        DrawSoftParticles {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            color: Cell::new(Color::value_of("e3ae6f")),
            color2: Cell::new(Color::value_of("d04d46")),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            alpha: Cell::new(0.5),
            particles: Cell::new(30),
            particle_life: Cell::new(70.0),
            particle_rad: Cell::new(7.0),
            particle_size: Cell::new(3.0),
            fade_margin: Cell::new(0.4),
            rotate_scl: Cell::new(1.5),
            particle_interp: Cell::new(Box::leak(Box::new(arc_core::math::interp::PowIn::new(
                1.5,
            )))),
        }
    }

    /// `DrawSoftParticles()`
    pub fn new() -> &'static DrawSoftParticles {
        leak(Self::new_part())
    }
}

impl DrawSoftParticles {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawSoftParticles>()
            .expect("ClassCastException: DrawSoftParticles");
        if build.warmup() > 0.0 && d.color.get().a > 0.001 {
            let a = d.alpha.get() * build.warmup();
            Draw::color_ca(&d.color.get(), a);
            Draw::blend(Blending::additive);
            let base = Time::get().time / d.particle_life.get();
            DrawBlock::with_rand(|r| r.set_seed(build.id() as i64));
            for _ in 0..d.particles.get() {
                let (rf, ra, col) =
                    DrawBlock::with_rand(|r| (r.random(1.0), r.random(360.0), r.random(1.0)));
                let mut fin = (rf + base) % 1.0;
                let mut fout = 1.0 - fin;
                fin = 1.0 - fin;
                fout = 1.0 - fout;
                let angle = ra + (Time::get().time / d.rotate_scl.get()) % 360.0;
                Draw::tint_lerp(&d.color.get(), &d.color2.get(), col);
                let len = d.particle_rad.get() * d.particle_interp.get().apply(fout);
                Draw::alpha(a * (1.0 - Mathf::curve(fin, 1.0 - d.fade_margin.get())));
                let r = d.particle_size.get() * fin * build.warmup() * 2.0;
                Draw::rect_wh(
                    &d.region.borrow(),
                    build.x() + d.x.get() + Angles::trnsx(angle, len),
                    build.y() + d.y.get() + Angles::trnsy(angle, len),
                    r,
                    r,
                );
            }
            Draw::blend_reset();
            Draw::reset();
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawSoftParticles>()
            .expect("ClassCastException: DrawSoftParticles");
        *d.region.borrow_mut() = Core::atlas().find("circle-shadow");
    }
}
