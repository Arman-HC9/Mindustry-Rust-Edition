// port of: Mindustry-160.8/core/src/mindustry/world/blocks/liquid/LiquidBlock.java


use crate::ctype::content::ContentT;
use crate::gen_::Buildingc;
use crate::gen_::building::{Building, BuildingVt};
use crate::world::block::BlockT;
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{ContentVt, leak};
use crate::world::block::{Block, BlockVt};

/// `LiquidBlock`
#[mindustry_attrs::loads]
pub struct LiquidBlock {
    pub block: Block,
    #[load("@-liquid")]
    pub liquid_region: RefCell<TextureRegion>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-bottom")]
    pub bottom_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for LiquidBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LiquidBlock, block, LiquidBlock::VT, unlockable);
crate::impl_block!(LiquidBlock, LiquidBlock::BVT);

impl LiquidBlock {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.world.blocks.liquid.LiquidBlock",
        ..Block::VT
    };
    pub const BVT: BlockVt = BlockVt {
        build_type: Some(LiquidBuild::create),
        icons: Self::icons_vt,
        ..Block::BVT
    };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<LiquidBlock>().expect("ClassCastException: not a LiquidBlock");
        vec![b.bottom_region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `LiquidBlock(String name)`.
    pub fn new_part(name: &str) -> LiquidBlock {
        let this = LiquidBlock {
            block: Block::new_part(name),
            liquid_region: RefCell::new(Default::default()),
            top_region: RefCell::new(Default::default()),
            bottom_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_liquids.set(true);
        this.group
            .set(crate::world::meta::block_group::BlockGroup::liquids);
        this.outputs_liquid.set(true);
        this.env_enabled.set(
            this.env_enabled.get()
                | crate::world::meta::env::Env::space
                | crate::world::meta::env::Env::underwater,
        );
        this
    }

    /// `LiquidBlock(String name)`
    pub fn new(name: &str) -> &'static LiquidBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `drawTiledFrames(int size, float x, float y, float padding, Liquid liquid, float alpha)`
    pub fn draw_tiled_frames(
        size: i32,
        x: f32,
        y: f32,
        padding: f32,
        liquid: &dyn crate::type_::liquid::LiquidT,
        alpha: f32,
    ) {
        Self::draw_tiled_frames_pad(
            size, x, y, padding, padding, padding, padding, liquid, alpha,
        );
    }

    /// `drawTiledFrames(int size, float x, float y, float padLeft, float padRight, float padTop, float padBottom, Liquid liquid, float alpha)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_tiled_frames_pad(
        size: i32,
        x: f32,
        y: f32,
        pad_left: f32,
        pad_right: f32,
        pad_top: f32,
        pad_bottom: f32,
        liquid: &dyn crate::type_::liquid::LiquidT,
        alpha: f32,
    ) {
        use crate::vars::Vars;
        use arc_core::graphics::color::Color;
        let frames = Vars::renderer().get_fluid_frames();
        let region =
            &frames[if liquid.gas.get() { 1 } else { 0 }][liquid.get_animation_frame() as usize];
        let tilesize = Vars::tilesize as f32;

        let left_bounds = size as f32 / 2.0 * tilesize - pad_right;
        let bottom_bounds = size as f32 / 2.0 * tilesize - pad_top;
        let mut color = liquid.color.get();
        color.a = 1.0;
        let _: &Color = &color;

        for sx in 0..size {
            for sy in 0..size {
                let relx = sx as f32 - (size - 1) as f32 / 2.0;
                let rely = sy as f32 - (size - 1) as f32 / 2.0;

                let mut to_draw = region.clone();

                // truncate region if at border
                let right_border = relx * tilesize + pad_left;
                let top_border = rely * tilesize + pad_bottom;
                let squish_x = right_border + tilesize / 2.0 - left_bounds;
                let squish_y = top_border + tilesize / 2.0 - bottom_bounds;
                let mut ox = 0.0;
                let mut oy = 0.0;

                if squish_x >= 8.0 || squish_y >= 8.0 {
                    continue;
                }

                // cut out the parts that don't fit inside the padding
                if squish_x > 0.0 {
                    to_draw.set_width_f(to_draw.width as f32 - squish_x * 4.0);
                    ox = -squish_x / 2.0;
                }

                if squish_y > 0.0 {
                    to_draw.set_y_f(to_draw.get_y() as f32 + squish_y * 4.0);
                    oy = -squish_y / 2.0;
                }

                crate::graphics::drawf::Drawf::liquid(
                    &to_draw,
                    x + right_border + ox,
                    y + top_border + oy,
                    alpha,
                    color,
                );
            }
        }
    }
}

/// `LiquidBlock.LiquidBuild`
pub struct LiquidBuild {
    pub building: Building,
    /// the outer block (`LiquidBlock.this`)
    pub outer: &'static LiquidBlock,
}

impl std::ops::Deref for LiquidBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LiquidBuild, building, LiquidBuild::VT);

impl LiquidBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        simple_class_name: |_| "LiquidBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `LiquidBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidBuild {
        let c: &'static dyn ContentT = outer;
        LiquidBuild {
            building: Building::new_part(),
            outer: c
                .find_class::<LiquidBlock>()
                .expect("ClassCastException: not a LiquidBlock"),
        }
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use arc_core::graphics::g2d::draw::Draw;
        let outer = Self::of(this).outer;
        let rotation = if outer.rotate.get() {
            this.rotdeg()
        } else {
            0.0
        };
        Draw::rect_rot(&outer.bottom_region.borrow(), this.x(), this.y(), rotation);

        let liquids = this.liquids();
        let liquids = liquids.as_ref().expect("NullPointerException: liquids");
        if liquids.current_amount() > 0.001 {
            crate::graphics::drawf::Drawf::liquid(
                &outer.liquid_region.borrow(),
                this.x(),
                this.y(),
                liquids.current_amount() / outer.liquid_capacity.get(),
                liquids.current().color.get(),
            );
        }

        Draw::rect_rot(&outer.top_region.borrow(), this.x(), this.y(), rotation);
    }

    /// `new LiquidBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidBuild {
        this.find_class::<LiquidBuild>()
            .expect("ClassCastException: not a LiquidBuild")
    }
}
