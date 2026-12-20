// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawCells.java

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

/// `DrawCells`
#[derive(Clone)]
pub struct DrawCells {
    pub draw_block: DrawBlock,
    pub middle: RefCell<TextureRegion>,
    pub color: Cell<Color>,
    pub particle_color_from: Cell<Color>,
    pub particle_color_to: Cell<Color>,
    pub particles: Cell<i32>,
    pub range: Cell<f32>,
    pub recurrence: Cell<f32>,
    pub radius: Cell<f32>,
    pub lifetime: Cell<f32>,
}

impl std::ops::Deref for DrawCells {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawCells, draw_block, DrawCells::DVT);

impl DrawCells {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawCells",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawCells()`.
    pub fn new_part() -> DrawCells {
        DrawCells {
            draw_block: DrawBlock::new_part(),
            middle: RefCell::new(Default::default()),
            color: Cell::new(Color::white),
            particle_color_from: Cell::new(Color::black),
            particle_color_to: Cell::new(Color::black),
            particles: Cell::new(12),
            range: Cell::new(4.0),
            recurrence: Cell::new(2.0),
            radius: Cell::new(1.8),
            lifetime: Cell::new(60.0 * 3.0),
        }
    }

    /// `DrawCells()`
    pub fn new() -> &'static DrawCells {
        leak(Self::new_part())
    }
}

impl DrawCells {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawCells>()
            .expect("ClassCastException: DrawCells");
        Drawf::liquid(
            &d.middle.borrow(),
            build.x(),
            build.y(),
            build.warmup(),
            d.color.get(),
        );
        if build.warmup() > 0.001 {
            DrawBlock::with_rand(|r| r.set_seed(build.id() as i64));
            for _ in 0..d.particles.get() {
                let (offset, x, y, ca) = DrawBlock::with_rand(|r| {
                    let o = r.next_float() * 999999.0;
                    let x = r.range(d.range.get());
                    let y = r.range(d.range.get());
                    (o, x, y, r.random_range(0.1, 1.0))
                });
                let fin =
                    1.0 - (((Time::get().time + offset) / d.lifetime.get()) % d.recurrence.get());
                let fslope = Mathf::slope(fin);
                if fin > 0.0 {
                    Draw::color_lerp(&d.particle_color_from.get(), &d.particle_color_to.get(), ca);
                    Draw::alpha(build.warmup());
                    Fill::circle(build.x() + x, build.y() + y, fslope * d.radius.get());
                }
            }
        }
        Draw::color();
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawCells>()
            .expect("ClassCastException: DrawCells");
        *d.middle.borrow_mut() = Core::atlas().find(&format!("{}-middle", block.block().name));
    }
}
