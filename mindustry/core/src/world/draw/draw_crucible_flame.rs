// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawCrucibleFlame.java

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
#[allow(unused_imports)]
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

/// `DrawCrucibleFlame`
#[derive(Clone)]
pub struct DrawCrucibleFlame {
    pub draw_block: DrawBlock,
    pub flame_color: Cell<Color>,
    pub mid_color: Cell<Color>,
    pub flame_rad: Cell<f32>,
    pub circle_space: Cell<f32>,
    pub flame_radius_scl: Cell<f32>,
    pub flame_radius_mag: Cell<f32>,
    pub circle_stroke: Cell<f32>,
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

impl std::ops::Deref for DrawCrucibleFlame {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawCrucibleFlame, draw_block, DrawCrucibleFlame::DVT);

impl DrawCrucibleFlame {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawCrucibleFlame",
        draw: Self::draw_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawCrucibleFlame()`.
    pub fn new_part() -> DrawCrucibleFlame {
        DrawCrucibleFlame {
            draw_block: DrawBlock::new_part(),
            flame_color: Cell::new(Color::value_of("f58349")),
            mid_color: Cell::new(Color::value_of("f2d585")),
            flame_rad: Cell::new(1.0),
            circle_space: Cell::new(2.0),
            flame_radius_scl: Cell::new(10.0),
            flame_radius_mag: Cell::new(0.6),
            circle_stroke: Cell::new(1.5),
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

    /// `DrawCrucibleFlame()`
    pub fn new() -> &'static DrawCrucibleFlame {
        leak(Self::new_part())
    }
}

impl DrawCrucibleFlame {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawCrucibleFlame>()
            .expect("ClassCastException: DrawCrucibleFlame");
        if build.warmup() > 0.0 && d.flame_color.get().a > 0.001 {
            Lines::stroke(d.circle_stroke.get() * build.warmup());
            let si = Mathf::absin_time(d.flame_radius_scl.get(), d.flame_radius_mag.get());
            let a = d.alpha.get() * build.warmup();
            Draw::blend(Blending::additive);
            Draw::color_ca(&d.mid_color.get(), a);
            Fill::circle(
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                d.flame_rad.get() + si,
            );
            Draw::color_ca(&d.flame_color.get(), a);
            Lines::circle(
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                (d.flame_rad.get() + d.circle_space.get() + si) * build.warmup(),
            );
            let base = Time::get().time / d.particle_life.get();
            DrawBlock::with_rand(|r| r.set_seed(build.id() as i64));
            for _ in 0..d.particles.get() {
                let (rf, ra) = DrawBlock::with_rand(|r| (r.random(1.0), r.random(360.0)));
                let fin = (rf + base) % 1.0;
                let fout = 1.0 - fin;
                let angle = ra + (Time::get().time / d.rotate_scl.get()) % 360.0;
                let len = d.particle_rad.get() * d.particle_interp.get().apply(fout);
                Draw::alpha(a * (1.0 - Mathf::curve(fin, 1.0 - d.fade_margin.get())));
                Fill::circle(
                    build.x() + Angles::trnsx(angle, len) + d.x.get(),
                    build.y() + Angles::trnsy(angle, len) + d.y.get(),
                    d.particle_size.get() * fin * build.warmup(),
                );
            }
            Draw::blend_reset();
            Draw::reset();
        }
    }
}
