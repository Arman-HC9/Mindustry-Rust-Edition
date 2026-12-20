// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawLiquidRegion.java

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

use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawLiquidRegion`
#[derive(Clone)]
pub struct DrawLiquidRegion {
    pub draw_block: DrawBlock,
    pub draw_liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub liquid: RefCell<TextureRegion>,
    pub suffix: RefCell<String>,
    pub alpha: Cell<f32>,
}

impl std::ops::Deref for DrawLiquidRegion {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawLiquidRegion, draw_block, DrawLiquidRegion::DVT);

impl DrawLiquidRegion {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawLiquidRegion",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawLiquidRegion(Liquid drawLiquid)`.
    pub fn new_part_draw_liquid(
        draw_liquid: &'static dyn crate::type_::liquid::LiquidT,
    ) -> DrawLiquidRegion {
        let this = DrawLiquidRegion {
            draw_block: DrawBlock::new_part(),
            draw_liquid: Cell::new(None),
            liquid: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-liquid")),
            alpha: Cell::new(1.0),
        };
        this.draw_liquid.set(Some(draw_liquid));
        this
    }

    /// `DrawLiquidRegion(Liquid drawLiquid)`
    pub fn new_draw_liquid(
        draw_liquid: &'static dyn crate::type_::liquid::LiquidT,
    ) -> &'static DrawLiquidRegion {
        leak(Self::new_part_draw_liquid(draw_liquid))
    }

    /// The fields and the constructor body of `DrawLiquidRegion()`.
    pub fn new_part() -> DrawLiquidRegion {
        DrawLiquidRegion {
            draw_block: DrawBlock::new_part(),
            draw_liquid: Cell::new(None),
            liquid: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("-liquid")),
            alpha: Cell::new(1.0),
        }
    }

    /// `DrawLiquidRegion()`
    pub fn new() -> &'static DrawLiquidRegion {
        leak(Self::new_part())
    }
}

impl DrawLiquidRegion {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawLiquidRegion>()
            .expect("ClassCastException: DrawLiquidRegion");
        let drawn: &'static dyn crate::type_::liquid::LiquidT = d
            .draw_liquid
            .get()
            .unwrap_or_else(|| build.liquids().as_ref().expect("liquids").current());
        let amount = build.liquids().as_ref().expect("liquids").get(drawn);
        Drawf::liquid(
            &d.liquid.borrow(),
            build.x(),
            build.y(),
            amount / build.block().liquid_capacity.get() * d.alpha.get(),
            drawn.color.get(),
        );
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawLiquidRegion>()
            .expect("ClassCastException: DrawLiquidRegion");
        if !block.block().has_liquids.get() {
            panic!(
                "RuntimeException: Block '{}' has a DrawLiquidRegion, but hasLiquids is false! Make sure it is true.",
                block.block().name
            );
        }
        *d.liquid.borrow_mut() =
            Core::atlas().find(&format!("{}{}", block.block().name, d.suffix.borrow()));
    }
}
