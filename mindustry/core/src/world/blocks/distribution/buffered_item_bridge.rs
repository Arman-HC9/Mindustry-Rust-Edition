// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/BufferedItemBridge.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use std::cell::RefCell;
use crate::world::blocks::distribution::item_bridge::{ItemBridgeBuild, ItemBridgeBuildVt};
use crate::world::item_buffer::ItemBuffer;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::distribution::item_bridge::ItemBridge;

/// `BufferedItemBridge`
pub struct BufferedItemBridge {
    pub item_bridge: ItemBridge,
    pub timer_accept: Cell<i32>,
    pub speed: Cell<f32>,
    pub buffer_capacity: Cell<i32>,
    pub displayed_speed: Cell<f32>,
}

impl std::ops::Deref for BufferedItemBridge {
    type Target = ItemBridge;

    fn deref(&self) -> &ItemBridge {
        &self.item_bridge
    }
}

crate::impl_content!(BufferedItemBridge, item_bridge, BufferedItemBridge::VT, unlockable);
crate::impl_block!(BufferedItemBridge, BufferedItemBridge::BVT);

impl BufferedItemBridge {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.BufferedItemBridge", ..ItemBridge::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(BufferedItemBridgeBuild::create), ..ItemBridge::BVT };

    /// The fields and the constructor body of `BufferedItemBridge(String name)`.
    pub fn new_part(name: &str) -> BufferedItemBridge {
        let this = BufferedItemBridge {
            item_bridge: ItemBridge::new_part(name),
            timer_accept: Cell::new(0),
            speed: Cell::new(40.0),
            buffer_capacity: Cell::new(50),
            displayed_speed: Cell::new(11.0),
        };
        this.timer_accept.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.has_power.set(false);
        this.has_items.set(true);
        this.can_overdrive.set(true);
        this
    }

    /// `BufferedItemBridge(String name)`
    pub fn new(name: &str) -> &'static BufferedItemBridge {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `BufferedItemBridge.BufferedItemBridgeBuild`
pub struct BufferedItemBridgeBuild {
    pub item_bridge_build: ItemBridgeBuild,
    /// the outer block (`BufferedItemBridge.this`)
    pub outer: &'static BufferedItemBridge,
    pub buffer: RefCell<ItemBuffer>,
}

impl std::ops::Deref for BufferedItemBridgeBuild {
    type Target = ItemBridgeBuild;

    fn deref(&self) -> &ItemBridgeBuild {
        &self.item_bridge_build
    }
}

crate::gen_::building::impl_building!(BufferedItemBridgeBuild, item_bridge_build, BufferedItemBridgeBuild::VT);

impl BufferedItemBridgeBuild {
    pub const VT: BuildingVt = BuildingVt {
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "BufferedItemBridgeBuild".to_string(),
        ..ItemBridgeBuild::VT
    };

    /// The fields of a new `BufferedItemBridgeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BufferedItemBridgeBuild {
        let c: &'static dyn ContentT = outer;
        BufferedItemBridgeBuild {
            item_bridge_build: {
                let b = ItemBridgeBuild::new_part(outer);
                b.ivt.set(&BufferedItemBridgeBuild::IVT);
                b
            },
            outer: c.find_class::<BufferedItemBridge>().expect("ClassCastException: not a BufferedItemBridge"),
            buffer: RefCell::new(ItemBuffer::new(c.find_class::<BufferedItemBridge>().expect("BufferedItemBridge").buffer_capacity.get())),
        }
    }

    /// `new BufferedItemBridgeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BufferedItemBridgeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BufferedItemBridgeBuild {
        this.find_class::<BufferedItemBridgeBuild>().expect("ClassCastException: not a BufferedItemBridgeBuild")
    }

    pub const IVT: ItemBridgeBuildVt = ItemBridgeBuildVt { update_transport: Self::update_transport, do_dump: |this| {
        this.dump();
    } };

    /// `updateTransport(Building other)`
    pub fn update_transport(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) {
        let me = Self::of(this);
        let ts = this.time_scale();
        if me.buffer.borrow().accepts() && this.items().as_ref().is_some_and(|i| i.total() > 0) {
            let item = this.items().as_mut().unwrap().take();
            if let Some(item) = item {
                me.buffer.borrow_mut().accept(item);
            }
        }

        let item = me.buffer.borrow().poll(me.outer.speed.get() / ts);
        if this.timer_index(me.outer.timer_accept.get(), 4.0 / ts) {
            if let (Some(item), Some(me_rc)) = (item, this.rc_buildingc()) {
                if other.accept_item(&me_rc, item) {
                    me.item_bridge_build.moved.set(true);
                    other.handle_item(&me_rc, item);
                    me.buffer.borrow_mut().remove();
                }
            }
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (ItemBridgeBuild::VT.write)(this, write);
        Self::of(this).buffer.borrow().write(write);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (ItemBridgeBuild::VT.read_revision)(this, read, revision);
        Self::of(this).buffer.borrow_mut().read(read);
    }
}

#[allow(unused_variables)]
impl BufferedItemBridge {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<BufferedItemBridge>().expect("ClassCastException: not a BufferedItemBridge");
        (ItemBridge::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), a.displayed_speed.get(), StatUnit::itemsSecond());
    }

}
