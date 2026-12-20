// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawPlasma.java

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
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::world::draw::draw_block::{DrawBlockVt, leak};
use crate::world::draw::draw_flame::DrawFlame;

/// `DrawPlasma`
#[derive(Clone)]
pub struct DrawPlasma {
    pub draw_flame: DrawFlame,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub suffix: RefCell<String>,
    pub plasmas: Cell<i32>,
    pub plasma1: Cell<Color>,
    pub plasma2: Cell<Color>,
    pub regions: std::cell::RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for DrawPlasma {
    type Target = DrawFlame;

    fn deref(&self) -> &DrawFlame {
        &self.draw_flame
    }
}

crate::impl_draw_block!(DrawPlasma, draw_flame, DrawPlasma::DVT);

impl DrawPlasma {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawPlasma",
        load: Self::load_impl,
        draw_light: Self::draw_light_impl,
        draw: Self::draw_impl,
        ..DrawFlame::DVT
    };

    /// The fields and the constructor body of `DrawPlasma()`.
    pub fn new_part() -> DrawPlasma {
        DrawPlasma {
            draw_flame: DrawFlame::new_part(),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            suffix: RefCell::new(String::from("-plasma-")),
            plasmas: Cell::new(4),
            plasma1: Cell::new(Color::value_of("ffd06b")),
            plasma2: Cell::new(Color::value_of("ff361b")),
            regions: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// `DrawPlasma()`
    pub fn new() -> &'static DrawPlasma {
        leak(Self::new_part())
    }
}

impl DrawPlasma {
    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawPlasma>()
            .expect("ClassCastException: DrawPlasma");
        let b = block.block();
        b.emit_light.set(true);
        *d.regions.borrow_mut() = (0..d.plasmas.get())
            .map(|i| Core::atlas().find(&format!("{}{}{}", b.name, d.suffix.borrow(), i)))
            .collect();
    }

    #[allow(unused_variables)]
    fn draw_light_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawPlasma>()
            .expect("ClassCastException: DrawPlasma");
        let mut c = d.plasma2.get();
        c.lerp(&d.plasma1.get(), Mathf::absin_time(7.0, 0.2));
        Drawf::light(
            build.x(),
            build.y(),
            (110.0 + Mathf::absin_time(5.0, 5.0)) * build.warmup(),
            &c,
            0.8 * build.warmup(),
        );
    }

    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawPlasma>()
            .expect("ClassCastException: DrawPlasma");
        Draw::blend(Blending::additive);
        let regions = d.regions.borrow();
        let time = Time::get().time;
        for (i, reg) in regions.iter().enumerate() {
            let fi = i as f32;
            let r = reg.width as f32 * reg.scl() - 3.0
                + Mathf::absin(time, 2.0 + fi * 1.0, 5.0 - fi * 0.5);
            Draw::color_lerp(
                &d.plasma1.get(),
                &d.plasma2.get(),
                fi / regions.len() as f32,
            );
            Draw::alpha(
                (0.3 + Mathf::absin(time, 2.0 + fi * 2.0, 0.3 + fi * 0.05)) * build.warmup(),
            );
            Draw::rect_rot_wh(
                reg,
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                r,
                r,
                build.total_progress() * (12.0 + fi * 6.0),
            );
        }
        Draw::color();
        Draw::blend_reset();
    }
}
