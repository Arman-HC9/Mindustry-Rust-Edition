// port of: Mindustry-160.8/core/src/mindustry/world/blocks/storage/StorageBlock.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::vars::Vars;
use crate::world::block::BlockT;
use std::cell::RefCell;
use arc_core::math::mathf::Mathf;
use crate::logic::l_access::LAccess;
use crate::type_::item::Item;
use crate::world::edges::Edges;
use crate::world::blocks::storage::core_block::CoreBuild;
use arc_core::struct_::seq::Seq;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `StorageBlock`
pub struct StorageBlock {
    pub block: Block,
    pub core_merge: Cell<bool>,
}

impl std::ops::Deref for StorageBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(StorageBlock, block, StorageBlock::VT, unlockable);
crate::impl_block!(StorageBlock, StorageBlock::BVT);

impl StorageBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.storage.StorageBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(StorageBuild::create), outputs_items: |_| false, ..Block::BVT };

    /// The fields and the constructor body of `StorageBlock(String name)`.
    pub fn new_part(name: &str) -> StorageBlock {
        let this = StorageBlock {
            block: Block::new_part(name),
            core_merge: Cell::new(true),
        };
        this.has_items.set(true);
        this.solid.set(true);
        this.update.set(false);
        this.sync.set(true);
        this.destructible.set(true);
        this.separate_item_capacity.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::storage]);
        this.allow_resupply.set(true);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this
    }

    /// `StorageBlock(String name)`
    pub fn new(name: &str) -> &'static StorageBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl StorageBlock {
    /// `incinerateEffect(Building self, Building source)`
    pub fn incinerate_effect(this: &dyn Buildingc, source: &Rc<dyn Buildingc>) {
        if Mathf::chance(0.3) {
            let edge = Edges::get_facing_edge_build(&**source, this);
            let edge2 = this.rc_buildingc().map(|me| Edges::get_facing_edge_build(&*me, &**source));
            if let Some(edge2) = edge2 {
                if this.was_visible() {
                    crate::content::fx::Fx::core_burn().at((edge.worldx() + edge2.worldx()) / 2.0, (edge.worldy() + edge2.worldy()) / 2.0);
                }
            }
        }
    }
}

/// `StorageBlock.StorageBuild`
pub struct StorageBuild {
    pub building: Building,
    /// the outer block (`StorageBlock.this`)
    pub outer: &'static StorageBlock,
    pub linked_core: RefCell<Option<Rc<dyn Buildingc>>>,
}

impl std::ops::Deref for StorageBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(StorageBuild, building, StorageBuild::VT);

impl StorageBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        accept_item: Self::accept_item,
        can_unload: Self::can_unload,
        handle_item: Self::handle_item,
        item_taken: Self::item_taken,
        remove_stack: Self::remove_stack,
        get_maximum_accepted: Self::get_maximum_accepted,
        explosion_item_cap: Self::explosion_item_cap,
        sense: Self::sense,
        overwrote: Self::overwrote,
        can_pickup: |this| Self::of(this).linked_core.borrow().is_none(),
        allow_deposit: Self::allow_deposit,
        simple_class_name: |_| "StorageBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `StorageBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> StorageBuild {
        let c: &'static dyn ContentT = outer;
        StorageBuild {
            building: Building::new_part(),
            outer: c.find_class::<StorageBlock>().expect("ClassCastException: not a StorageBlock"),
            linked_core: RefCell::new(None),
        }
    }

    /// `new StorageBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(StorageBuild)build`
    pub fn of(this: &dyn Buildingc) -> &StorageBuild {
        this.find_class::<StorageBuild>().expect("ClassCastException: not a StorageBuild")
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let linked = Self::of(this).linked_core.borrow().clone();
        match linked {
            Some(core) => core.accept_item(source, item),
            None => this.items().as_ref().unwrap().get(item) < this.get_maximum_accepted(item),
        }
    }

    /// `canUnload()`
    pub fn can_unload(this: &dyn Buildingc) -> bool {
        let linked = Self::of(this).linked_core.borrow().clone();
        match linked {
            None => (Building::VT.can_unload)(this),
            Some(core) => core.can_unload(),
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let linked = Self::of(this).linked_core.borrow().clone();
        if let Some(core) = linked {
            let cb = CoreBuild::of(&*core);
            if core.items().as_ref().unwrap().get(item) >= cb.storage_capacity.get() {
                StorageBlock::incinerate_effect(this, source);
            }
            cb.no_effect.set(true);
            core.handle_item(source, item);
        } else {
            (Building::VT.handle_item)(this, source, item);
        }
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let result = (Building::VT.remove_stack)(this, item, amount);

        let state = Vars::state();
        if Self::of(this).linked_core.borrow().is_some() && std::ptr::eq(this.team(), state.rules.default_team) && state.is_campaign() {
            if let Some(sector) = state.rules.sector.as_ref() {
                sector.info.borrow_mut().handle_core_item(item, -result);
            }
        }

        result
    }

    /// `itemTaken(Item item)`
    pub fn item_taken(this: &dyn Buildingc, item: &'static Item) {
        let linked = Self::of(this).linked_core.borrow().clone();
        if let Some(core) = linked {
            core.item_taken(item);
        }
    }

    /// `getMaximumAccepted(Item item)`
    pub fn get_maximum_accepted(this: &dyn Buildingc, item: &'static Item) -> i32 {
        let linked = Self::of(this).linked_core.borrow().clone();
        match linked {
            Some(core) => core.get_maximum_accepted(item),
            None => this.block().item_capacity.get(),
        }
    }

    /// `explosionItemCap()`
    pub fn explosion_item_cap(this: &dyn Buildingc) -> i32 {
        let cap = this.block().item_capacity.get();
        if Self::of(this).linked_core.borrow().is_some() {
            std::cmp::min(cap / 60, 6)
        } else {
            cap
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let linked = Self::of(this).linked_core.borrow().clone();
        if sensor == LAccess::itemCapacity {
            if let Some(core) = linked {
                return core.sense(sensor);
            }
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `overwrote(Seq<Building> previous)`
    pub fn overwrote(this: &dyn Buildingc, previous: &Seq<Rc<dyn Buildingc>>) {
        if Self::of(this).linked_core.borrow().is_none() {
            let mine = this.items().as_ref().unwrap().clone();
            for other in previous.iter() {
                let oi = other.items().clone();
                let linked_storage = other.find_class::<StorageBuild>().is_some_and(|b| b.linked_core.borrow().is_some());
                if let Some(oi) = oi {
                    if !oi.same(&mine) && !linked_storage {
                        mine.add_module(&oi);
                    }
                }
            }
            let cap = this.block().item_capacity.get();
            let mut i = 0;
            while let Some(item) = crate::vars::Vars::content().item(i) {
                let a = mine.get(item);
                mine.set(item, std::cmp::min(a, cap));
                i += 1;
            }
        }
    }

    /// `allowDeposit()`
    pub fn allow_deposit(this: &dyn Buildingc) -> bool {
        Self::of(this).linked_core.borrow().is_some() || (Building::VT.allow_deposit)(this)
    }
}

#[allow(unused_variables, unused_imports)]
impl StorageBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        if let Some(core) = me.linked_core.borrow().as_ref() {
            core.draw_select();
        }
    }
}
