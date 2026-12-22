// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/MemoryBlock.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::ctype::content::{leak, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::io::type_io::{JObj, TypeIO};
use crate::logic::l_access::LAccess;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_readable::LReadable;
use crate::logic::l_var::{jobj_to_lvalue, lobj_to_jobj, LObj, LVarRef};
use crate::logic::l_writable::LWritable;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

/// `MemoryBlock`
pub struct MemoryBlock {
    pub block: Block,
    pub memory_capacity: Cell<i32>,
}

impl std::ops::Deref for MemoryBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(MemoryBlock, block, MemoryBlock::VT, unlockable);
crate::impl_block!(MemoryBlock, MemoryBlock::BVT);

impl MemoryBlock {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.logic.MemoryBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(MemoryBuild::create), can_break: |this, _| Self::accessible_of(this), ..Block::BVT };

    /// `accessible()`
    pub fn accessible_of(block: &dyn BlockT) -> bool {
        let state = Vars::state();
        !block.privileged.get() || state.rules.editor || state.rules.allow_edit_world_processors
    }

    /// The fields and the constructor body of `MemoryBlock(String name)`.
    pub fn new_part(name: &str) -> MemoryBlock {
        let this = MemoryBlock {
            block: Block::new_part(name),
            memory_capacity: Cell::new(32),
        };
        this.destructible.set(true);
        this.solid.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::logic);
        this.draw_disabled.set(false);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.can_overdrive.set(false);
        this
    }

    /// `MemoryBlock(String name)`
    pub fn new(name: &str) -> &'static MemoryBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// A memory slot: `sentinel` (the number in `number_memory`) or an object.
#[derive(Clone)]
enum Slot {
    Number,
    Obj(Option<LObj>),
}

/// `MemoryBlock.MemoryBuild`
pub struct MemoryBuild {
    pub building: Building,
    /// the outer block (`MemoryBlock.this`)
    pub outer: &'static MemoryBlock,
    object_memory: RefCell<Vec<Slot>>,
    number_memory: RefCell<Vec<f64>>,
    /// the objects read from a save that must be resolved once everything is read (`Boxed` in Java)
    boxed: RefCell<Vec<(usize, JObj)>>,
}

impl std::ops::Deref for MemoryBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(MemoryBuild, building, MemoryBuild::VT);

impl MemoryBuild {
    /// The slots in use (for the comparison with the original game, see `ui_tour`).
    pub(crate) fn describe(&self) -> Vec<(usize, String)> {
        let nums = self.number_memory.borrow();
        self.object_memory
            .borrow()
            .iter()
            .enumerate()
            .filter_map(|(i, o)| match o {
                Slot::Number => (nums[i] != 0.0).then(|| (i, arc_core::rt::java::double_to_string(nums[i]))),
                Slot::Obj(o) => Some((i, crate::logic::l_executor::PrintI::to_string(o.as_ref()))),
            })
            .collect()
    }

    pub const VT: BuildingVt = BuildingVt {
        as_readable: |this| Some(Self::of(this)),
        as_writable: |this| Some(Self::of(this)),
        // massive byte size means picking up causes sync issues
        can_pickup: |_| false,
        collide: |this, _| !this.block().privileged.get(),
        displayable: |this| MemoryBlock::accessible_of(this.block()),
        damage: Self::damage,
        sense: Self::sense,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        after_read_all: Self::after_read_all,
        simple_class_name: |_| "MemoryBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `MemoryBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> MemoryBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        let outer = c.find_class::<MemoryBlock>().expect("ClassCastException: not a MemoryBlock");
        let cap = outer.memory_capacity.get().max(0) as usize;
        MemoryBuild {
            building: Building::new_part(),
            outer,
            // all memory slots contain 0 when first initialized
            object_memory: RefCell::new(vec![Slot::Number; cap]),
            number_memory: RefCell::new(vec![0.0; cap]),
            boxed: RefCell::new(Vec::new()),
        }
    }

    /// `new MemoryBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(MemoryBuild)build`
    pub fn of(this: &dyn Buildingc) -> &MemoryBuild {
        this.find_class::<MemoryBuild>().expect("ClassCastException: not a MemoryBuild")
    }

    /// `damage(float damage)`
    pub fn damage(this: &dyn Buildingc, damage: f32) {
        if this.block().privileged.get() {
            return;
        }
        (Building::VT.damage)(this, damage);
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::memoryCapacity {
            return Self::of(this).outer.memory_capacity.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        let objs = me.object_memory.borrow();
        let nums = me.number_memory.borrow();
        write.i(objs.len() as i32);
        for i in 0..objs.len() {
            match &objs[i] {
                Slot::Number => TypeIO::write_object(write, Some(&JObj::Double(nums[i]))),
                Slot::Obj(o) => TypeIO::write_object(write, lobj_to_jobj(o.as_ref()).as_ref()),
            }
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        let amount = read.i();
        let len = me.object_memory.borrow().len();

        if revision == 0 {
            for i in 0..amount as usize {
                let val = read.d();
                if i < len {
                    me.object_memory.borrow_mut()[i] = Slot::Number;
                    me.number_memory.borrow_mut()[i] = val;
                }
            }
            return;
        }

        // read all data, but ignore anything not fitting inside this memory building
        for i in 0..amount as usize {
            let type_ = read.b();
            if type_ == TypeIO::doubleType {
                // same logic as readObject, but prevents boxing
                let value = read.d();
                if i < len {
                    me.object_memory.borrow_mut()[i] = Slot::Number;
                    me.number_memory.borrow_mut()[i] = value;
                }
            } else {
                let value = TypeIO::read_object_typed(read, true, None, false, true, type_);
                if i < len {
                    if let Some(boxed @ (JObj::BuildingBox(_) | JObj::UnitBox(_))) = value {
                        me.object_memory.borrow_mut()[i] = Slot::Obj(None);
                        me.boxed.borrow_mut().push((i, boxed));
                        continue;
                    }
                    me.object_memory.borrow_mut()[i] = match jobj_to_lvalue(value) {
                        Ok(n) => {
                            me.number_memory.borrow_mut()[i] = n;
                            Slot::Number
                        }
                        Err(o) => Slot::Obj(o),
                    };
                }
            }
        }
    }
}

impl MemoryBuild {
    /// `afterReadAll()`: unbox any memory contents which require it
    pub fn after_read_all(this: &dyn Buildingc) {
        (Building::VT.after_read_all)(this);
        let me = Self::of(this);
        for (i, boxed) in me.boxed.take() {
            if let Err(o) = jobj_to_lvalue(Some(boxed)) {
                me.object_memory.borrow_mut()[i] = Slot::Obj(o);
            }
        }
    }
}

impl LReadable for MemoryBuild {
    /// `readable(LExecutor exec)`
    fn readable(&self, exec: &LExecutor) -> bool {
        let me = self.building.self_ref.borrow().upgrade().expect("building");
        me.is_valid() && (exec.privileged || (std::ptr::eq(me.team(), exec.team) && !me.block().privileged.get()))
    }

    /// `read(LVar position, LVar output)`
    fn read(&self, position: &LVarRef, output: &LVarRef) {
        let address = position.borrow().numi();
        let objs = self.object_memory.borrow();
        // Return null when out of bounds. (instead of 0)
        if address < 0 || address as usize >= objs.len() {
            output.borrow_mut().setobj(None);
            return;
        }

        match &objs[address as usize] {
            Slot::Number => output.borrow_mut().setnum(self.number_memory.borrow()[address as usize]),
            Slot::Obj(o) => output.borrow_mut().setobj(o.clone()),
        }
    }
}

impl LWritable for MemoryBuild {
    /// `writable(LExecutor exec)`
    fn writable(&self, exec: &LExecutor) -> bool {
        self.readable(exec)
    }

    /// `write(LVar position, LVar value)`
    fn write(&self, position: &LVarRef, value: &LVarRef) {
        let address = position.borrow().numi();
        let mut objs = self.object_memory.borrow_mut();
        if address < 0 || address as usize >= objs.len() {
            return;
        }

        let v = value.borrow();
        if v.isobj {
            objs[address as usize] = Slot::Obj(v.objval.clone());
        } else {
            objs[address as usize] = Slot::Number;
            self.number_memory.borrow_mut()[address as usize] = v.numval;
        }
    }
}

#[allow(unused_variables)]
impl MemoryBlock {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<MemoryBlock>().expect("ClassCastException: not a MemoryBlock");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::memoryCapacity(), a.memory_capacity.get(), StatUnit::none());
    }

}
