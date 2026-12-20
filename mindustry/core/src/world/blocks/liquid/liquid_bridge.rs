// port of: Mindustry-160.8/core/src/mindustry/world/blocks/liquid/LiquidBridge.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::distribution::item_bridge::{ItemBridgeBuild, ItemBridgeBuildVt};
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::distribution::item_bridge::ItemBridge;

/// `LiquidBridge`
pub struct LiquidBridge {
    pub item_bridge: ItemBridge,

}

impl std::ops::Deref for LiquidBridge {
    type Target = ItemBridge;

    fn deref(&self) -> &ItemBridge {
        &self.item_bridge
    }
}

crate::impl_content!(LiquidBridge, item_bridge, LiquidBridge::VT, unlockable);
crate::impl_block!(LiquidBridge, LiquidBridge::BVT);

impl LiquidBridge {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.liquid.LiquidBridge", ..ItemBridge::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LiquidBridgeBuild::create), ..ItemBridge::BVT };

    /// The fields and the constructor body of `LiquidBridge(String name)`.
    pub fn new_part(name: &str) -> LiquidBridge {
        let this = LiquidBridge {
            item_bridge: ItemBridge::new_part(name),
        };
        this.has_items.set(false);
        this.has_liquids.set(true);
        this.outputs_liquid.set(true);
        this.can_overdrive.set(false);
        this.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this
    }

    /// `LiquidBridge(String name)`
    pub fn new(name: &str) -> &'static LiquidBridge {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LiquidBridge.LiquidBridgeBuild`
pub struct LiquidBridgeBuild {
    pub item_bridge_build: ItemBridgeBuild,
    /// the outer block (`LiquidBridge.this`)
    pub outer: &'static LiquidBridge,
}

impl std::ops::Deref for LiquidBridgeBuild {
    type Target = ItemBridgeBuild;

    fn deref(&self) -> &ItemBridgeBuild {
        &self.item_bridge_build
    }
}

crate::gen_::building::impl_building!(LiquidBridgeBuild, item_bridge_build, LiquidBridgeBuild::VT);

impl LiquidBridgeBuild {
    pub const VT: BuildingVt = BuildingVt {
        simple_class_name: |_| "LiquidBridgeBuild".to_string(),
        ..ItemBridgeBuild::VT
    };

    /// The fields of a new `LiquidBridgeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LiquidBridgeBuild {
        let c: &'static dyn ContentT = outer;
        LiquidBridgeBuild {
            item_bridge_build: { let b = ItemBridgeBuild::new_part(outer); b.ivt.set(&LiquidBridgeBuild::IVT); b },
            outer: c.find_class::<LiquidBridge>().expect("ClassCastException: not a LiquidBridge"),
        }
    }

    /// `new LiquidBridgeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LiquidBridgeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LiquidBridgeBuild {
        this.find_class::<LiquidBridgeBuild>().expect("ClassCastException: not a LiquidBridgeBuild")
    }

    pub const IVT: ItemBridgeBuildVt = ItemBridgeBuildVt { update_transport: Self::update_transport, do_dump: Self::do_dump };

    /// `updateTransport(Building other)`
    pub fn update_transport(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) {
        let b = ItemBridgeBuild::of(this);
        if b.warmup.get() >= 0.25 {
            let current = this.liquids().as_ref().unwrap().current();
            if this.move_liquid(Some(other), current) > 0.05 {
                b.moved.set(true);
            }
        }
    }

    /// `doDump()`
    pub fn do_dump(this: &dyn Buildingc) {
        let current = this.liquids().as_ref().unwrap().current();
        this.dump_liquid_scaling(current, 1.0);
    }
}
