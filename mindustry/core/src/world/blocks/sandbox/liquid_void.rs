// port of: Mindustry-160.8/core/src/mindustry/world/blocks/sandbox/LiquidVoid.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `LiquidVoid`
pub struct LiquidVoid {
    pub block: Block,

}

impl std::ops::Deref for LiquidVoid {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LiquidVoid, block, LiquidVoid::VT, unlockable);
crate::impl_block!(LiquidVoid, LiquidVoid::BVT);

impl LiquidVoid {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.sandbox.LiquidVoid", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,
 build_type: Some(LiquidVoidBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `LiquidVoid(String name)`.
    pub fn new_part(name: &str) -> LiquidVoid {
        let this = LiquidVoid {
            block: Block::new_part(name),
        };
        this.has_liquids.set(true);
        this.solid.set(true);
        this.update.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.liquid_capacity.set(10000.0);
        this
    }

    /// `LiquidVoid(String name)`
    pub fn new(name: &str) -> &'static LiquidVoid {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LiquidVoid.LiquidVoidBuild`
pub struct LiquidVoidBuild {
    pub building: Building,
    /// the outer block (`LiquidVoid.this`)
    pub outer: &'static LiquidVoid,
}

impl std::ops::Deref for LiquidVoidBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LiquidVoidBuild, building, LiquidVoidBuild::VT);

impl LiquidVoidBuild {
    pub const VT: BuildingVt = BuildingVt {
        placed: |this| { (Building::VT.placed)(this); this.liquids().as_mut().unwrap().clear(); },
        accept_liquid: |this, _, _| this.enabled(),
        handle_liquid: |this, _, liquid, amount| this.liquids().as_mut().unwrap().handle_flow(liquid, amount),
        simple_class_name: |_| "LiquidVoidBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `LiquidVoidBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidVoidBuild {
        let c: &'static dyn ContentT = outer;
        LiquidVoidBuild {
            building: Building::new_part(),
            outer: c.find_class::<LiquidVoid>().expect("ClassCastException: not a LiquidVoid"),
        }
    }

    /// `new LiquidVoidBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidVoidBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidVoidBuild {
        this.find_class::<LiquidVoidBuild>().expect("ClassCastException: not a LiquidVoidBuild")
    }
}

#[allow(unused_variables)]
impl LiquidVoid {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<LiquidVoid>().expect("ClassCastException: not a LiquidVoid");
        this.block().remove_bar("liquid");
    }

}
