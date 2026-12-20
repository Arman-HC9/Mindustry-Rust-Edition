// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawFlame.java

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

/// `DrawFlame`
#[derive(Clone)]
pub struct DrawFlame {
    pub draw_block: DrawBlock,
    pub flame_color: Cell<Color>,
    pub top: RefCell<TextureRegion>,
    pub light_radius: Cell<f32>,
    pub light_alpha: Cell<f32>,
    pub light_sin_scl: Cell<f32>,
    pub light_sin_mag: Cell<f32>,
    pub flame_radius: Cell<f32>,
    pub flame_radius_in: Cell<f32>,
    pub flame_radius_scl: Cell<f32>,
    pub flame_radius_mag: Cell<f32>,
    pub flame_radius_in_mag: Cell<f32>,
    pub flame_x: Cell<f32>,
    pub flame_y: Cell<f32>,
}

impl std::ops::Deref for DrawFlame {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawFlame, draw_block, DrawFlame::DVT);

impl DrawFlame {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawFlame",
        load: Self::load_impl,
        draw: Self::draw_impl,
        draw_light: Self::draw_light_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawFlame()`.
    pub fn new_part() -> DrawFlame {
        DrawFlame {
            draw_block: DrawBlock::new_part(),
            flame_color: Cell::new(Color::value_of("ffc999")),
            top: RefCell::new(Default::default()),
            light_radius: Cell::new(60.0),
            light_alpha: Cell::new(0.65),
            light_sin_scl: Cell::new(10.0),
            light_sin_mag: Cell::new(5.0),
            flame_radius: Cell::new(3.0),
            flame_radius_in: Cell::new(1.9),
            flame_radius_scl: Cell::new(5.0),
            flame_radius_mag: Cell::new(2.0),
            flame_radius_in_mag: Cell::new(1.0),
            flame_x: Cell::new(0.0),
            flame_y: Cell::new(0.0),
        }
    }

    /// `DrawFlame()`
    pub fn new() -> &'static DrawFlame {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `DrawFlame(Color flameColor)`.
    pub fn new_part_flame_color(flame_color: Color) -> DrawFlame {
        let this = DrawFlame {
            draw_block: DrawBlock::new_part(),
            flame_color: Cell::new(Color::value_of("ffc999")),
            top: RefCell::new(Default::default()),
            light_radius: Cell::new(60.0),
            light_alpha: Cell::new(0.65),
            light_sin_scl: Cell::new(10.0),
            light_sin_mag: Cell::new(5.0),
            flame_radius: Cell::new(3.0),
            flame_radius_in: Cell::new(1.9),
            flame_radius_scl: Cell::new(5.0),
            flame_radius_mag: Cell::new(2.0),
            flame_radius_in_mag: Cell::new(1.0),
            flame_x: Cell::new(0.0),
            flame_y: Cell::new(0.0),
        };
        this.flame_color.set(flame_color);
        this
    }

    /// `DrawFlame(Color flameColor)`
    pub fn new_flame_color(flame_color: Color) -> &'static DrawFlame {
        leak(Self::new_part_flame_color(flame_color))
    }
}

impl DrawFlame {
    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawFlame>()
            .expect("ClassCastException: DrawFlame");
        let b = block.block();
        b.emit_light.set(true);
        *d.top.borrow_mut() = Core::atlas().find(&format!("{}-top", b.name));
        b.light_clip_size.set(arc_core::math::mathf::java_fmax(
            b.light_clip_size.get(),
            (d.light_radius.get() + d.light_sin_mag.get()) * 2.0 * b.size.get() as f32,
        ));
    }

    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawFlame>()
            .expect("ClassCastException: DrawFlame");
        if build.warmup() > 0.0 && d.flame_color.get().a > 0.001 {
            let g = 0.3;
            let r = 0.06;
            let cr = Mathf::random_f(0.1);
            Draw::z(Layer::block + 0.01);
            Draw::alpha(build.warmup());
            Draw::rect_region(&d.top.borrow(), build.x(), build.y());
            Draw::alpha(
                ((1.0 - g) + Mathf::absin_time(8.0, g) + Mathf::random_f(r) - r) * build.warmup(),
            );
            Draw::tint(&d.flame_color.get());
            let time = Time::get().time;
            Fill::circle(
                build.x() + d.flame_x.get(),
                build.y() + d.flame_y.get(),
                d.flame_radius.get()
                    + Mathf::absin(time, d.flame_radius_scl.get(), d.flame_radius_mag.get())
                    + cr,
            );
            Draw::color_rgba(1.0, 1.0, 1.0, build.warmup());
            Fill::circle(
                build.x() + d.flame_x.get(),
                build.y() + d.flame_y.get(),
                d.flame_radius_in.get()
                    + Mathf::absin(time, d.flame_radius_scl.get(), d.flame_radius_in_mag.get())
                    + cr,
            );
            Draw::color();
        }
    }

    #[allow(unused_variables)]
    fn draw_light_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawFlame>()
            .expect("ClassCastException: DrawFlame");
        Drawf::light(
            build.x() + d.flame_x.get(),
            build.y() + d.flame_y.get(),
            (d.light_radius.get()
                + Mathf::absin(
                    Time::get().time,
                    d.light_sin_scl.get(),
                    d.light_sin_mag.get(),
                ))
                * build.warmup()
                * build.block().size.get() as f32,
            &d.flame_color.get(),
            d.light_alpha.get(),
        );
    }
}
