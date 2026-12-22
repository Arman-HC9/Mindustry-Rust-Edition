// port of: Mindustry-160.8/core/src/mindustry/world/modules/PowerModule.java

//! Port notes: `PowerModule` is a reference to the module (a Java object: `clone()` shares it) and its fields are cells, so that a building
//! can be asked for its power while something else uses its module.

use std::cell::{Cell, RefCell};
use std::ops::Deref;
use std::rc::Rc;

use arc_core::struct_::int_seq::IntSeq;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::world::blocks::power::power_graph::PowerGraph;
use crate::world::modules::block_module::BlockModule;

/// The fields of a `PowerModule`.
pub struct PowerModuleData {
    /// In case of unbuffered consumers, this is the percentage (1.0f = 100%) of the demanded power which can be
    /// supplied. Blocks will work at a reduced efficiency if this is not equal to 1.0f.
    /// In case of buffered consumers, this is the percentage of power stored in relation to the maximum capacity.
    pub status: Cell<f32>,
    pub init: Cell<bool>,
    /// shared by the buildings of a graph
    graph: RefCell<Rc<PowerGraph>>,
    pub links: PowerLinks,
}

/// `PowerModule`
#[derive(Clone)]
pub struct PowerModule(Rc<PowerModuleData>);

impl Deref for PowerModule {
    type Target = PowerModuleData;

    fn deref(&self) -> &PowerModuleData {
        &self.0
    }
}

impl Default for PowerModule {
    fn default() -> Self {
        Self::new()
    }
}

impl PowerModule {
    /// `PowerModule()`
    pub fn new() -> PowerModule {
        PowerModule(Rc::new(PowerModuleData { status: Cell::new(0.0), init: Cell::new(false), graph: RefCell::new(PowerGraph::new()), links: PowerLinks::default() }))
    }
}

impl PowerModuleData {
    /// `graph`
    pub fn graph(&self) -> Rc<PowerGraph> {
        self.graph.borrow().clone()
    }

    /// `graph = value`
    pub fn set_graph(&self, value: Rc<PowerGraph>) {
        *self.graph.borrow_mut() = value;
    }
}

/// `links`: the `IntSeq` of the linked positions (never borrowed longer than one call).
#[derive(Default)]
pub struct PowerLinks(RefCell<IntSeq>);

impl PowerLinks {
    /// `links.size`
    pub fn size(&self) -> i32 {
        self.0.borrow().size
    }

    pub fn get(&self, index: i32) -> i32 {
        self.0.borrow().get(index)
    }

    pub fn contains(&self, value: i32) -> bool {
        self.0.borrow().contains(value)
    }

    pub fn add(&self, value: i32) {
        self.0.borrow_mut().add(value);
    }

    pub fn add_unique(&self, value: i32) -> bool {
        self.0.borrow_mut().add_unique(value)
    }

    pub fn remove_value(&self, value: i32) -> bool {
        self.0.borrow_mut().remove_value(value)
    }

    pub fn remove_index(&self, index: i32) -> i32 {
        self.0.borrow_mut().remove_index(index)
    }

    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }

    pub fn to_array(&self) -> Vec<i32> {
        self.0.borrow().to_array()
    }
}

impl BlockModule for PowerModule {
    fn write(&self, write: &mut Writes) {
        write.s(self.links.size());
        for i in 0..self.links.size() {
            write.i(self.links.get(i));
        }
        write.f(self.status.get());
    }

    fn read(&mut self, read: &mut Reads) {
        self.links.clear();
        let amount = read.s();
        for _ in 0..amount {
            self.links.add(read.i());
        }
        self.status.set(read.f());
        if self.status.get().is_nan() || self.status.get().is_infinite() {
            self.status.set(0.0);
        }
    }
}
