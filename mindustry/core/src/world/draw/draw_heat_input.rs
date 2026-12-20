// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawHeatInput.java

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

/// `DrawHeatInput`
#[derive(Clone)]
pub struct DrawHeatInput {
    pub draw_block: DrawBlock,
    pub suffix: RefCell<String>,
    pub heat_color: Cell<Color>,
    pub heat_pulse: Cell<f32>,
    pub heat_pulse_scl: Cell<f32>,
    pub heat: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawHeatInput {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawHeatInput, draw_block, DrawHeatInput::DVT);

impl DrawHeatInput {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawHeatInput",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawHeatInput(String suffix)`.
    pub fn new_part_suffix(suffix: &str) -> DrawHeatInput {
        let this = DrawHeatInput {
            draw_block: DrawBlock::new_part(),
            suffix: RefCell::new(String::from("-heat")),
            heat_color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            heat_pulse: Cell::new(0.3),
            heat_pulse_scl: Cell::new(10.0),
            heat: RefCell::new(Default::default()),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this
    }

    /// `DrawHeatInput(String suffix)`
    pub fn new_suffix(suffix: &str) -> &'static DrawHeatInput {
        leak(Self::new_part_suffix(suffix))
    }

    /// The fields and the constructor body of `DrawHeatInput()`.
    pub fn new_part() -> DrawHeatInput {
        DrawHeatInput {
            draw_block: DrawBlock::new_part(),
            suffix: RefCell::new(String::from("-heat")),
            heat_color: Cell::new(Color::rgbaf(1.0, 0.22, 0.22, 0.8)),
            heat_pulse: Cell::new(0.3),
            heat_pulse_scl: Cell::new(10.0),
            heat: RefCell::new(Default::default()),
        }
    }

    /// `DrawHeatInput()`
    pub fn new() -> &'static DrawHeatInput {
        leak(Self::new_part())
    }
}

impl DrawHeatInput {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawHeatInput>()
            .expect("ClassCastException: DrawHeatInput");
        Draw::z(Layer::blockAdditive);
        if let Some(hc) = build.as_heat_consumer() {
            let side = hc.side_heat().clone();
            for i in 0..4 {
                if side[i] > 0.0 {
                    Draw::blend(Blending::additive);
                    let c = d.heat_color.get();
                    Draw::color_ca(
                        &c,
                        side[i] / hc.heat_requirement()
                            * (c.a
                                * (1.0 - d.heat_pulse.get()
                                    + Mathf::absin_time(
                                        d.heat_pulse_scl.get(),
                                        d.heat_pulse.get(),
                                    ))),
                    );
                    Draw::rect_rot(&d.heat.borrow(), build.x(), build.y(), i as f32 * 90.0);
                    Draw::blend_reset();
                    Draw::color();
                }
            }
        }
        Draw::z(Layer::block);
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawHeatInput>()
            .expect("ClassCastException: DrawHeatInput");
        *d.heat.borrow_mut() =
            Core::atlas().find(&format!("{}{}", block.block().name, d.suffix.borrow()));
    }
}
