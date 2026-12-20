// port of: Mindustry-160.8/core/src/mindustry/world/blocks/liquid/LiquidRouter.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::liquid::LiquidT;
use crate::world::blocks::liquid::liquid_block::LiquidBuild;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::liquid::liquid_block::LiquidBlock;

/// `LiquidRouter`
pub struct LiquidRouter {
    pub liquid_block: LiquidBlock,
    pub liquid_padding: Cell<f32>,
}

impl std::ops::Deref for LiquidRouter {
    type Target = LiquidBlock;

    fn deref(&self) -> &LiquidBlock {
        &self.liquid_block
    }
}

crate::impl_content!(LiquidRouter, liquid_block, LiquidRouter::VT, unlockable);
crate::impl_block!(LiquidRouter, LiquidRouter::BVT);

impl LiquidRouter {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.liquid.LiquidRouter", ..LiquidBlock::VT };
    pub const BVT: BlockVt = BlockVt {        icons: Self::icons_vt,
 build_type: Some(LiquidRouterBuild::create), ..LiquidBlock::BVT };

    /// The fields and the constructor body of `LiquidRouter(String name)`.
    pub fn new_part(name: &str) -> LiquidRouter {
        let this = LiquidRouter {
            liquid_block: LiquidBlock::new_part(name),
            liquid_padding: Cell::new(0.0),
        };
        this.solid.set(true);
        this.no_update_disabled.set(true);
        this.can_overdrive.set(false);
        this.floating.set(true);
        this
    }

    /// `LiquidRouter(String name)`
    pub fn new(name: &str) -> &'static LiquidRouter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LiquidRouter.LiquidRouterBuild`
pub struct LiquidRouterBuild {
    pub liquid_build: LiquidBuild,
    /// the outer block (`LiquidRouter.this`)
    pub outer: &'static LiquidRouter,
}

impl std::ops::Deref for LiquidRouterBuild {
    type Target = LiquidBuild;

    fn deref(&self) -> &LiquidBuild {
        &self.liquid_build
    }
}

crate::gen_::building::impl_building!(LiquidRouterBuild, liquid_build, LiquidRouterBuild::VT);

impl LiquidRouterBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        accept_liquid: Self::accept_liquid,
        simple_class_name: |_| "LiquidRouterBuild".to_string(),
        ..LiquidBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        Draw::rect_region(&o.bottom_region.borrow(), this.x(), this.y());

        let liquids = this.liquids();
        let liquids = liquids.as_ref().expect("liquids");
        if liquids.current_amount() > 0.001 {
            crate::world::blocks::liquid::liquid_block::LiquidBlock::draw_tiled_frames(this.block().size.get(), this.x(), this.y(), o.liquid_padding.get(), liquids.current(), liquids.current_amount() / this.block().liquid_capacity.get());
        }

        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `LiquidRouterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidRouterBuild {
        let c: &'static dyn ContentT = outer;
        LiquidRouterBuild {
            liquid_build: LiquidBuild::new_part(outer),
            outer: c.find_class::<LiquidRouter>().expect("ClassCastException: not a LiquidRouter"),
        }
    }

    /// `new LiquidRouterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidRouterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidRouterBuild {
        this.find_class::<LiquidRouterBuild>().expect("ClassCastException: not a LiquidRouterBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let current = this.liquids().as_ref().unwrap().current();
        this.dump_liquid(current);
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> bool {
        let l = this.liquids();
        let l = l.as_ref().unwrap();
        std::ptr::addr_eq(l.current() as *const dyn LiquidT, liquid as *const dyn LiquidT) || l.current_amount() < 0.2
    }
}

impl LiquidRouter {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<LiquidRouter>().expect("LiquidRouter");
        vec![a.bottom_region.borrow().clone(), a.region.borrow().clone()]
    }
}
