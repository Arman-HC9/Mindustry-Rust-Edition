// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawCultivator.java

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

/// `DrawCultivator`
#[derive(Clone)]
pub struct DrawCultivator {
    pub draw_block: DrawBlock,
    pub plant_color: Cell<Color>,
    pub plant_color_light: Cell<Color>,
    pub bottom_color: Cell<Color>,
    pub bubbles: Cell<i32>,
    pub sides: Cell<i32>,
    pub stroke_min: Cell<f32>,
    pub spread: Cell<f32>,
    pub time_scl: Cell<f32>,
    pub recurrence: Cell<f32>,
    pub radius: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub middle: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawCultivator {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawCultivator, draw_block, DrawCultivator::DVT);

impl DrawCultivator {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawCultivator",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawCultivator()`.
    pub fn new_part() -> DrawCultivator {
        DrawCultivator {
            draw_block: DrawBlock::new_part(),
            plant_color: Cell::new(Color::value_of("5541b1")),
            plant_color_light: Cell::new(Color::value_of("7457ce")),
            bottom_color: Cell::new(Color::value_of("474747")),
            bubbles: Cell::new(12),
            sides: Cell::new(8),
            stroke_min: Cell::new(0.2),
            spread: Cell::new(3.0),
            time_scl: Cell::new(70.0),
            recurrence: Cell::new(6.0),
            radius: Cell::new(3.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            middle: RefCell::new(Default::default()),
        }
    }

    /// `DrawCultivator()`
    pub fn new() -> &'static DrawCultivator {
        leak(Self::new_part())
    }
}

impl DrawCultivator {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawCultivator>()
            .expect("ClassCastException: DrawCultivator");
        Drawf::liquid(
            &d.middle.borrow(),
            build.x(),
            build.y(),
            build.warmup(),
            d.plant_color.get(),
        );
        Draw::color_lerp(
            &d.bottom_color.get(),
            &d.plant_color_light.get(),
            build.warmup(),
        );
        DrawBlock::with_rand(|r| r.set_seed(build.pos() as i64));
        for _ in 0..d.bubbles.get() {
            let (rx, ry, rc) = DrawBlock::with_rand(|r| {
                let rx = r.range(d.spread.get());
                let ry = r.range(d.spread.get());
                (rx, ry, r.random(d.recurrence.get()))
            });
            let life = 1.0 - ((Time::get().time / d.time_scl.get() + rc) % d.recurrence.get());
            if life > 0.0 {
                Lines::stroke(build.warmup() * (life + d.stroke_min.get()));
                Lines::poly(
                    build.x() + rx + d.x.get(),
                    build.y() + ry + d.y.get(),
                    d.sides.get(),
                    (1.0 - life) * d.radius.get(),
                );
            }
        }
        Draw::color();
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawCultivator>()
            .expect("ClassCastException: DrawCultivator");
        *d.middle.borrow_mut() = Core::atlas().find(&format!("{}-middle", block.block().name));
    }
}
