// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawParticles.java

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
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::angles::Angles;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawParticles`
#[derive(Clone)]
pub struct DrawParticles {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub sides: Cell<i32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub alpha: Cell<f32>,
    pub particles: Cell<i32>,
    pub particle_rotation: Cell<f32>,
    pub particle_life: Cell<f32>,
    pub particle_rad: Cell<f32>,
    pub particle_size: Cell<f32>,
    pub fade_margin: Cell<f32>,
    pub rotate_scl: Cell<f32>,
    pub reverse: Cell<bool>,
    pub poly: Cell<bool>,
    pub particle_size_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub blending: Cell<arc_core::graphics::blending::Blending>,
    pub particle_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
}

impl std::ops::Deref for DrawParticles {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawParticles, draw_block, DrawParticles::DVT);

impl DrawParticles {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawParticles",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawParticles()`.
    pub fn new_part() -> DrawParticles {
        DrawParticles {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::value_of("f2d585")),
            sides: Cell::new(12),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            alpha: Cell::new(0.5),
            particles: Cell::new(30),
            particle_rotation: Cell::new(0.0),
            particle_life: Cell::new(70.0),
            particle_rad: Cell::new(7.0),
            particle_size: Cell::new(3.0),
            fade_margin: Cell::new(0.4),
            rotate_scl: Cell::new(3.0),
            reverse: Cell::new(false),
            poly: Cell::new(false),
            particle_size_interp: Cell::new(&arc_core::math::interp::slope),
            blending: Cell::new(arc_core::graphics::blending::Blending::normal),
            particle_interp: Cell::new(Box::leak(Box::new(arc_core::math::interp::PowIn::new(
                1.5,
            )))),
        }
    }

    /// `DrawParticles()`
    pub fn new() -> &'static DrawParticles {
        leak(Self::new_part())
    }
}

impl DrawParticles {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawParticles>()
            .expect("ClassCastException: DrawParticles");
        if build.warmup() > 0.0 {
            let a = d.alpha.get() * build.warmup();
            Draw::blend(d.blending.get());
            Draw::color_c(&d.color.get());
            let base = Time::get().time / d.particle_life.get();
            DrawBlock::with_rand(|r| r.set_seed(build.id() as i64));
            for _ in 0..d.particles.get() {
                let (rf, ra) = DrawBlock::with_rand(|r| (r.random(2.0), r.random(360.0)));
                let mut fin = (rf + base) % 1.0;
                if d.reverse.get() {
                    fin = 1.0 - fin;
                }
                let fout = 1.0 - fin;
                let angle = ra + (Time::get().time / d.rotate_scl.get()) % 360.0;
                let len = d.particle_rad.get() * d.particle_interp.get().apply(fout);
                Draw::alpha(a * (1.0 - Mathf::curve(fin, 1.0 - d.fade_margin.get())));
                let (px, py) = (
                    build.x() + d.x.get() + Angles::trnsx(angle, len),
                    build.y() + d.y.get() + Angles::trnsy(angle, len),
                );
                let size = d.particle_size.get()
                    * d.particle_size_interp.get().apply(fin)
                    * build.warmup();
                if d.poly.get() {
                    Fill::poly_rot(px, py, d.sides.get(), size, d.particle_rotation.get());
                } else {
                    Fill::circle(px, py, size);
                }
            }
            Draw::blend_reset();
            Draw::reset();
        }
    }
}
