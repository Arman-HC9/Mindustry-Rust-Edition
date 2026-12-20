// port of: Mindustry-160.8/core/src/mindustry/world/blocks/liquid/ArmoredConduit.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::liquid::LiquidT;
use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
use crate::world::blocks::distribution::direction_liquid_bridge::DirectionLiquidBridge;
use crate::world::blocks::liquid::conduit::ConduitBuild;
use crate::world::blocks::liquid::liquid_junction::LiquidJunction;
use crate::world::tile::Tile;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::liquid::conduit::Conduit;

/// `ArmoredConduit`
pub struct ArmoredConduit {
    pub conduit: Conduit,

}

impl std::ops::Deref for ArmoredConduit {
    type Target = Conduit;

    fn deref(&self) -> &Conduit {
        &self.conduit
    }
}

crate::impl_content!(ArmoredConduit, conduit, ArmoredConduit::VT, unlockable);
crate::impl_block!(ArmoredConduit, ArmoredConduit::BVT);

impl ArmoredConduit {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.liquid.ArmoredConduit", ..Conduit::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ArmoredConduitBuild::create), blends: Self::blends_vt, ..Conduit::BVT };

    /// The fields and the constructor body of `ArmoredConduit(String name)`.
    pub fn new_part(name: &str) -> ArmoredConduit {
        let this = ArmoredConduit {
            conduit: Conduit::new_part(name),
        };
        this.leaks.set(false);
        this
    }

    /// `ArmoredConduit(String name)`
    pub fn new(name: &str) -> &'static ArmoredConduit {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ArmoredConduit {
    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_vt(this: &dyn BlockT, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let a = BlockAutotiler(this.this());
        (otherblock.outputs_liquid.get() && a.blends_armored(tile, rotation, otherx, othery, otherrot, otherblock))
            || (a.looking_at(tile, rotation, otherx, othery, otherblock) && otherblock.has_liquids.get())
            || (otherblock as &dyn ContentT).find_class::<LiquidJunction>().is_some()
    }
}

/// `ArmoredConduit.ArmoredConduitBuild`
pub struct ArmoredConduitBuild {
    pub conduit_build: ConduitBuild,
    /// the outer block (`ArmoredConduit.this`)
    pub outer: &'static ArmoredConduit,
}

impl std::ops::Deref for ArmoredConduitBuild {
    type Target = ConduitBuild;

    fn deref(&self) -> &ConduitBuild {
        &self.conduit_build
    }
}

crate::gen_::building::impl_building!(ArmoredConduitBuild, conduit_build, ArmoredConduitBuild::VT);

impl ArmoredConduitBuild {
    pub const VT: BuildingVt = BuildingVt {
        accept_liquid: Self::accept_liquid,
        simple_class_name: |_| "ArmoredConduitBuild".to_string(),
        ..ConduitBuild::VT
    };

    /// The fields of a new `ArmoredConduitBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ArmoredConduitBuild {
        let c: &'static dyn ContentT = outer;
        ArmoredConduitBuild {
            conduit_build: ConduitBuild::new_part(outer),
            outer: c.find_class::<ArmoredConduit>().expect("ClassCastException: not a ArmoredConduit"),
        }
    }

    /// `new ArmoredConduitBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ArmoredConduitBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ArmoredConduitBuild {
        this.find_class::<ArmoredConduitBuild>().expect("ClassCastException: not a ArmoredConduitBuild")
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> bool {
        let t = this.tile();
        let sb = source.block() as &dyn ContentT;
        (ConduitBuild::VT.accept_liquid)(this, source, liquid)
            && (sb.find_class::<Conduit>().is_some()
                || sb.find_class::<DirectionLiquidBridge>().is_some()
                || sb.find_class::<LiquidJunction>().is_some()
                || source.tile().absolute_relative_to(t.x.get() as i32, t.y.get() as i32) as i32 == this.rotation()
                || !source.proximity().iter().any(|p| std::ptr::addr_eq(Rc::as_ptr(p), this as *const dyn Buildingc)))
    }
}
