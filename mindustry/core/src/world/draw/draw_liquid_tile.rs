// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawLiquidTile.java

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
use arc_core::graphics::g2d::texture_region::TextureRegion;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::Cell;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawLiquidTile`
#[derive(Clone)]
pub struct DrawLiquidTile {
    pub draw_block: DrawBlock,
    pub draw_liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub padding: Cell<f32>,
    pub pad_left: Cell<f32>,
    pub pad_right: Cell<f32>,
    pub pad_top: Cell<f32>,
    pub pad_bottom: Cell<f32>,
    pub alpha: Cell<f32>,
}

impl std::ops::Deref for DrawLiquidTile {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawLiquidTile, draw_block, DrawLiquidTile::DVT);

impl DrawLiquidTile {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawLiquidTile",
        draw: Self::draw_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawLiquidTile(Liquid drawLiquid, float padding)`.
    pub fn new_part_draw_liquid_padding(
        draw_liquid: &'static dyn crate::type_::liquid::LiquidT,
        padding: f32,
    ) -> DrawLiquidTile {
        let this = DrawLiquidTile {
            draw_block: DrawBlock::new_part(),
            draw_liquid: Cell::new(None),
            padding: Cell::new(0.0),
            pad_left: Cell::new(-1.0),
            pad_right: Cell::new(-1.0),
            pad_top: Cell::new(-1.0),
            pad_bottom: Cell::new(-1.0),
            alpha: Cell::new(1.0),
        };
        this.draw_liquid.set(Some(draw_liquid));
        this.padding.set(padding);
        this
    }

    /// `DrawLiquidTile(Liquid drawLiquid, float padding)`
    pub fn new_draw_liquid_padding(
        draw_liquid: &'static dyn crate::type_::liquid::LiquidT,
        padding: f32,
    ) -> &'static DrawLiquidTile {
        leak(Self::new_part_draw_liquid_padding(draw_liquid, padding))
    }

    /// The fields and the constructor body of `DrawLiquidTile(Liquid drawLiquid)`.
    pub fn new_part_draw_liquid(
        draw_liquid: &'static dyn crate::type_::liquid::LiquidT,
    ) -> DrawLiquidTile {
        let this = DrawLiquidTile {
            draw_block: DrawBlock::new_part(),
            draw_liquid: Cell::new(None),
            padding: Cell::new(0.0),
            pad_left: Cell::new(-1.0),
            pad_right: Cell::new(-1.0),
            pad_top: Cell::new(-1.0),
            pad_bottom: Cell::new(-1.0),
            alpha: Cell::new(1.0),
        };
        this.draw_liquid.set(Some(draw_liquid));
        this
    }

    /// `DrawLiquidTile(Liquid drawLiquid)`
    pub fn new_draw_liquid(
        draw_liquid: &'static dyn crate::type_::liquid::LiquidT,
    ) -> &'static DrawLiquidTile {
        leak(Self::new_part_draw_liquid(draw_liquid))
    }

    /// The fields and the constructor body of `DrawLiquidTile()`.
    pub fn new_part() -> DrawLiquidTile {
        DrawLiquidTile {
            draw_block: DrawBlock::new_part(),
            draw_liquid: Cell::new(None),
            padding: Cell::new(0.0),
            pad_left: Cell::new(-1.0),
            pad_right: Cell::new(-1.0),
            pad_top: Cell::new(-1.0),
            pad_bottom: Cell::new(-1.0),
            alpha: Cell::new(1.0),
        }
    }

    /// `DrawLiquidTile()`
    pub fn new() -> &'static DrawLiquidTile {
        leak(Self::new_part())
    }
}

impl DrawLiquidTile {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawLiquidTile>()
            .expect("ClassCastException: DrawLiquidTile");
        let drawn: &'static dyn crate::type_::liquid::LiquidT = d
            .draw_liquid
            .get()
            .unwrap_or_else(|| build.liquids().as_ref().expect("liquids").current());
        let amount = build.liquids().as_ref().expect("liquids").get(drawn);
        crate::world::blocks::liquid::liquid_block::LiquidBlock::draw_tiled_frames_pad(
            build.block().size.get(),
            build.x(),
            build.y(),
            d.pad_left.get(),
            d.pad_right.get(),
            d.pad_top.get(),
            d.pad_bottom.get(),
            drawn,
            amount / build.block().liquid_capacity.get() * d.alpha.get(),
        );
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawLiquidTile>()
            .expect("ClassCastException: DrawLiquidTile");
        if d.pad_left.get() < 0.0 {
            d.pad_left.set(d.padding.get());
        }
        if d.pad_right.get() < 0.0 {
            d.pad_right.set(d.padding.get());
        }
        if d.pad_top.get() < 0.0 {
            d.pad_top.set(d.padding.get());
        }
        if d.pad_bottom.get() < 0.0 {
            d.pad_bottom.set(d.padding.get());
        }
    }
}
