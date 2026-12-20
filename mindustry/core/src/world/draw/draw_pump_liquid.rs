// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawPumpLiquid.java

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
use arc_core::graphics::color::Color;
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

use std::cell::RefCell;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawPumpLiquid`
#[derive(Clone)]
pub struct DrawPumpLiquid {
    pub draw_block: DrawBlock,
    pub liquid: RefCell<TextureRegion>,
}

impl std::ops::Deref for DrawPumpLiquid {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawPumpLiquid, draw_block, DrawPumpLiquid::DVT);

impl DrawPumpLiquid {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawPumpLiquid",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawPumpLiquid()`.
    pub fn new_part() -> DrawPumpLiquid {
        DrawPumpLiquid {
            draw_block: DrawBlock::new_part(),
            liquid: RefCell::new(Default::default()),
        }
    }

    /// `DrawPumpLiquid()`
    pub fn new() -> &'static DrawPumpLiquid {
        leak(Self::new_part())
    }
}

impl DrawPumpLiquid {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawPumpLiquid>()
            .expect("ClassCastException: DrawPumpLiquid");
        let Some(pump) = build.find_class::<crate::world::blocks::production::pump::PumpBuild>()
        else {
            return;
        };
        let Some(drop) = pump.liquid_drop.get() else {
            return;
        };
        let amount = build.liquids().as_ref().expect("liquids").get(drop);
        Drawf::liquid(
            &d.liquid.borrow(),
            build.x(),
            build.y(),
            amount / build.block().liquid_capacity.get(),
            drop.color.get(),
        );
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawPumpLiquid>()
            .expect("ClassCastException: DrawPumpLiquid");
        *d.liquid.borrow_mut() = Core::atlas().find(&format!("{}-liquid", block.block().name));
    }
}
