// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/OverflowGate.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::math::mathf::Mathf;
use crate::type_::item::Item;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `OverflowGate`
pub struct OverflowGate {
    pub block: Block,
    pub speed: Cell<f32>,
    pub invert: Cell<bool>,
}

impl std::ops::Deref for OverflowGate {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(OverflowGate, block, OverflowGate::VT, unlockable);
crate::impl_block!(OverflowGate, OverflowGate::BVT);

impl OverflowGate {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.OverflowGate", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(OverflowGateBuild::create), outputs_items: |_| true, ..Block::BVT };

    /// The fields and the constructor body of `OverflowGate(String name)`.
    pub fn new_part(name: &str) -> OverflowGate {
        let this = OverflowGate {
            block: Block::new_part(name),
            speed: Cell::new(1.0),
            invert: Cell::new(false),
        };
        this.has_items.set(true);
        this.under_bullets.set(true);
        this.update.set(false);
        this.destructible.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.instant_transfer.set(true);
        this.unloadable.set(false);
        this.can_overdrive.set(false);
        this.item_capacity.set(0);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this
    }

    /// `OverflowGate(String name)`
    pub fn new(name: &str) -> &'static OverflowGate {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `OverflowGate.OverflowGateBuild`
pub struct OverflowGateBuild {
    pub building: Building,
    /// the outer block (`OverflowGate.this`)
    pub outer: &'static OverflowGate,
}

impl std::ops::Deref for OverflowGateBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(OverflowGateBuild, building, OverflowGateBuild::VT);

impl OverflowGateBuild {
    pub const VT: BuildingVt = BuildingVt {
        accept_item: Self::accept_item,
        handle_item: Self::handle_item,
        version: |_| 4,
        read_revision: Self::read_revision,
        simple_class_name: |_| "OverflowGateBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `OverflowGateBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> OverflowGateBuild {
        let c: &'static dyn ContentT = outer;
        OverflowGateBuild {
            building: Building::new_part(),
            outer: c.find_class::<OverflowGate>().expect("ClassCastException: not a OverflowGate"),
        }
    }

    /// `new OverflowGateBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(OverflowGateBuild)build`
    pub fn of(this: &dyn Buildingc) -> &OverflowGateBuild {
        this.find_class::<OverflowGateBuild>().expect("ClassCastException: not a OverflowGateBuild")
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let to = Self::get_tile_target(this, item, source, false);
        let Some(me) = this.rc_buildingc() else { return false };
        to.is_some_and(|to| to.accept_item(&me, item) && std::ptr::eq(to.team(), this.team()))
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let target = Self::get_tile_target(this, item, source, true);
        if let (Some(target), Some(me)) = (target, this.rc_buildingc()) {
            target.handle_item(&me, item);
        }
    }

    /// `getTileTarget(Item item, Building src, boolean flip)`
    pub fn get_tile_target(this: &dyn Buildingc, item: &'static Item, src: &Rc<dyn Buildingc>, flip: bool) -> Option<Rc<dyn Buildingc>> {
        let outer = Self::of(this).outer;
        let from = this.relative_to_edge(&src.tile()) as i32;
        if from == -1 {
            return None;
        }
        let me = this.rc_buildingc()?;
        let mut to = this.nearby((from + 2) % 4);
        let from_inst = src.block().instant_transfer.get();
        let can_forward = to.as_ref().is_some_and(|t| std::ptr::eq(t.team(), this.team()) && !(from_inst && t.block().instant_transfer.get()) && t.accept_item(&me, item));
        let inv = outer.invert.get() == this.enabled();

        if !can_forward || inv {
            let a = this.nearby(Mathf::mod_int(from - 1, 4));
            let b = this.nearby(Mathf::mod_int(from + 1, 4));
            let ac = a.as_ref().is_some_and(|a| !(from_inst && a.block().instant_transfer.get()) && std::ptr::eq(a.team(), this.team()) && a.accept_item(&me, item));
            let bc = b.as_ref().is_some_and(|b| !(from_inst && b.block().instant_transfer.get()) && std::ptr::eq(b.team(), this.team()) && b.accept_item(&me, item));

            if !ac && !bc {
                return if inv && can_forward { to } else { None };
            }

            if ac && !bc {
                to = a;
            } else if bc && !ac {
                to = b;
            } else {
                to = if (this.rotation() & (1 << from)) == 0 { a } else { b };
                if flip {
                    this.set_rotation(this.rotation() ^ (1 << from));
                }
            }
        }

        to
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision == 1 {
            crate::world::directional_item_buffer::DirectionalItemBuffer::new(25).read(read);
        } else if revision == 3 {
            read.i();
        }

        this.items().as_mut().expect("NullPointerException: items").clear();
    }
}
