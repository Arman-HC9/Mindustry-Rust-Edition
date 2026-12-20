// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawHeatRegion.java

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

/// `DrawHeatRegion`
#[derive(Clone)]
pub struct DrawHeatRegion {
    pub draw_block: DrawBlock,
    pub color: Cell<Color>,
    pub pulse: Cell<f32>,
    pub pulse_scl: Cell<f32>,
    pub layer: Cell<f32>,
    pub heat: RefCell<TextureRegion>,
    pub suffix: RefCell<String>,
}

impl std::ops::Deref for DrawHeatRegion {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawHeatRegion, draw_block, DrawHeatRegion::DVT);

impl DrawHeatRegion {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawHeatRegion",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawHeatRegion(float layer)`.
    pub fn new_part_layer(layer: f32) -> DrawHeatRegion {
        let this = DrawHeatRegion {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            pulse: Cell::new(0.3),
            pulse_scl: Cell::new(10.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            heat: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-glow")),
        };
        this.layer.set(layer);
        this
    }

    /// `DrawHeatRegion(float layer)`
    pub fn new_layer(layer: f32) -> &'static DrawHeatRegion {
        leak(Self::new_part_layer(layer))
    }

    /// The fields and the constructor body of `DrawHeatRegion(String suffix)`.
    pub fn new_part_suffix(suffix: &str) -> DrawHeatRegion {
        let this = DrawHeatRegion {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            pulse: Cell::new(0.3),
            pulse_scl: Cell::new(10.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            heat: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-glow")),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this
    }

    /// `DrawHeatRegion(String suffix)`
    pub fn new_suffix(suffix: &str) -> &'static DrawHeatRegion {
        leak(Self::new_part_suffix(suffix))
    }

    /// The fields and the constructor body of `DrawHeatRegion()`.
    pub fn new_part() -> DrawHeatRegion {
        DrawHeatRegion {
            draw_block: DrawBlock::new_part(),
            color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            pulse: Cell::new(0.3),
            pulse_scl: Cell::new(10.0),
            layer: Cell::new(crate::graphics::layer::Layer::blockAdditive),
            heat: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-glow")),
        }
    }

    /// `DrawHeatRegion()`
    pub fn new() -> &'static DrawHeatRegion {
        leak(Self::new_part())
    }
}

impl DrawHeatRegion {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawHeatRegion>()
            .expect("ClassCastException: DrawHeatRegion");
        Draw::z(Layer::blockAdditive);
        if let Some(hc) =
            build.find_class::<crate::world::blocks::production::heat_crafter::HeatCrafterBuild>()
        {
            if hc.heat.get() > 0.0 {
                let z = Draw::get_z();
                if d.layer.get() > 0.0 {
                    Draw::z(d.layer.get());
                }
                Draw::blend(Blending::additive);
                let req = build
                    .as_heat_consumer()
                    .map(|c| c.heat_requirement())
                    .unwrap_or(1.0);
                let c = d.color.get();
                Draw::color_ca(
                    &c,
                    Mathf::clamp01(hc.heat.get() / req)
                        * (c.a
                            * (1.0 - d.pulse.get()
                                + Mathf::absin_time(d.pulse_scl.get(), d.pulse.get()))),
                );
                Draw::rect_region(&d.heat.borrow(), build.x(), build.y());
                Draw::blend_reset();
                Draw::color();
                Draw::z(z);
            }
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawHeatRegion>()
            .expect("ClassCastException: DrawHeatRegion");
        *d.heat.borrow_mut() =
            Core::atlas().find(&format!("{}{}", block.block().name, d.suffix.borrow()));
    }
}
