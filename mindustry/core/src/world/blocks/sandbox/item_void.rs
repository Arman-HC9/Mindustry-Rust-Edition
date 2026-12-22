// port of: Mindustry-160.8/core/src/mindustry/world/blocks/sandbox/ItemVoid.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::modules::item_module::ItemModule;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ItemVoid`
pub struct ItemVoid {
    pub block: Block,

}

impl std::ops::Deref for ItemVoid {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ItemVoid, block, ItemVoid::VT, unlockable);
crate::impl_block!(ItemVoid, ItemVoid::BVT);

impl ItemVoid {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.sandbox.ItemVoid", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ItemVoidBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `ItemVoid(String name)`.
    pub fn new_part(name: &str) -> ItemVoid {
        let this = ItemVoid {
            block: Block::new_part(name),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.update.set(true);
        this.solid.set(true);
        this.accepts_items.set(true);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this
    }

    /// `ItemVoid(String name)`
    pub fn new(name: &str) -> &'static ItemVoid {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ItemVoid.ItemVoidBuild`
pub struct ItemVoidBuild {
    pub building: Building,
    /// the outer block (`ItemVoid.this`)
    pub outer: &'static ItemVoid,
    pub flow_items: ItemModule,
}

impl std::ops::Deref for ItemVoidBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ItemVoidBuild, building, ItemVoidBuild::VT);

impl ItemVoidBuild {
    pub const VT: BuildingVt = BuildingVt {
        // I need a fake item module, because items can't be added to older blocks (breaks saves)
        flow_items: |this| Some(Self::of(this).flow_items.clone()),
        handle_item: |this, _, item| Self::of(this).flow_items.handle_flow(item, 1),
        accept_item: |this, _, _| this.enabled(),
        simple_class_name: |_| "ItemVoidBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `ItemVoidBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ItemVoidBuild {
        let c: &'static dyn ContentT = outer;
        ItemVoidBuild {
            building: Building::new_part(),
            outer: c.find_class::<ItemVoid>().expect("ClassCastException: not a ItemVoid"),
            flow_items: ItemModule::new(),
        }
    }

    /// `new ItemVoidBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ItemVoidBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ItemVoidBuild {
        this.find_class::<ItemVoidBuild>().expect("ClassCastException: not a ItemVoidBuild")
    }
}
