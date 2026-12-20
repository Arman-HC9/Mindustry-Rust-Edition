// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/Junction.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use std::cell::RefCell;
use arc_core::util::time::Time;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::directional_item_buffer::DirectionalItemBuffer;
use crate::gen_::BufferItem;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Junction`
pub struct Junction {
    pub block: Block,
    pub speed: Cell<f32>,
    pub capacity: Cell<i32>,
    pub displayed_speed: Cell<f32>,
}

impl std::ops::Deref for Junction {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Junction, block, Junction::VT, unlockable);
crate::impl_block!(Junction, Junction::BVT);

impl Junction {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.Junction", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(JunctionBuild::create), outputs_items: |_| true, ..Block::BVT };

    /// The fields and the constructor body of `Junction(String name)`.
    pub fn new_part(name: &str) -> Junction {
        let this = Junction {
            block: Block::new_part(name),
            speed: Cell::new(26.0),
            capacity: Cell::new(6),
            displayed_speed: Cell::new(13.0),
        };
        this.update.set(true);
        this.solid.set(false);
        this.under_bullets.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.unloadable.set(false);
        this.no_update_disabled.set(true);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this
    }

    /// `Junction(String name)`
    pub fn new(name: &str) -> &'static Junction {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Junction.JunctionBuild`
pub struct JunctionBuild {
    pub building: Building,
    /// the outer block (`Junction.this`)
    pub outer: &'static Junction,
    pub buffer: RefCell<DirectionalItemBuffer>,
}

impl std::ops::Deref for JunctionBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(JunctionBuild, building, JunctionBuild::VT);

impl JunctionBuild {
    pub const VT: BuildingVt = BuildingVt {
        accept_stack: |_, _, _, _| 0,
        update_tile: Self::update_tile,
        handle_item: Self::handle_item,
        accept_item: Self::accept_item,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "JunctionBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `JunctionBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> JunctionBuild {
        let c: &'static dyn ContentT = outer;
        JunctionBuild {
            building: Building::new_part(),
            outer: c.find_class::<Junction>().expect("ClassCastException: not a Junction"),
            buffer: RefCell::new(DirectionalItemBuffer::new(c.find_class::<Junction>().expect("Junction").capacity.get())),
        }
    }

    /// `new JunctionBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(JunctionBuild)build`
    pub fn of(this: &dyn Buildingc) -> &JunctionBuild {
        this.find_class::<JunctionBuild>().expect("ClassCastException: not a JunctionBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let capacity = me.outer.capacity.get();
        let speed = me.outer.speed.get();
        for i in 0..4usize {
            let l = {
                let mut buffer = me.buffer.borrow_mut();
                if buffer.indexes[i] > 0 {
                    if buffer.indexes[i] > capacity {
                        buffer.indexes[i] = capacity;
                    }
                    Some(buffer.buffers[i][0])
                } else {
                    None
                }
            };
            if let Some(l) = l {
                let time = BufferItem::time(l);
                let now = Time::get().time;
                if now >= time + speed / this.time_scale() || now < time {
                    let item = Vars::content().item(BufferItem::item(l) as i32);
                    let dest = this.nearby(i as i32);
                    let Some(me_rc) = this.rc_buildingc() else { continue };
                    let (Some(item), Some(dest)) = (item, dest) else { continue };
                    if !dest.accept_item(&me_rc, item) || !std::ptr::eq(dest.team(), this.team()) {
                        continue;
                    }
                    dest.handle_item(&me_rc, item);
                    let mut buffer = me.buffer.borrow_mut();
                    let n = (buffer.indexes[i] - 1).max(0) as usize;
                    buffer.buffers[i].copy_within(1..1 + n, 0);
                    buffer.indexes[i] -= 1;
                }
            }
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let relative = source.relative_to_tile(&this.tile()) as i32;
        Self::of(this).buffer.borrow_mut().accept(relative, item);
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let relative = source.relative_to_tile(&this.tile()) as i32;
        if relative == -1 || !Self::of(this).buffer.borrow().accepts(relative) {
            return false;
        }
        let to = this.nearby(relative);
        to.is_some_and(|t| std::ptr::eq(t.team(), this.team()))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        Self::of(this).buffer.borrow().write(write);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        Self::of(this).buffer.borrow_mut().read_legacy(read, revision == 0);
    }
}

#[allow(unused_variables)]
impl Junction {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Junction>().expect("ClassCastException: not a Junction");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), a.displayed_speed.get(), StatUnit::itemsSecond());
        let cap = a.capacity.get() as f32;
        stats.add(Stat::itemCapacity(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            table.add_str(&format!("{} {} {}", arc_core::util::strings::Strings::auto_fixed(cap, 2), StatUnit::items().localized(), StatUnit::perSide().localized()));
        }));
    }

}
