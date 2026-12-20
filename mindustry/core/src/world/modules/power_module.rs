// port of: Mindustry-160.8/core/src/mindustry/world/modules/PowerModule.java

use std::rc::Rc;

use arc_core::struct_::int_seq::IntSeq;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::world::blocks::power::power_graph::PowerGraph;
use crate::world::modules::block_module::BlockModule;

/// `PowerModule`
pub struct PowerModule {
    /// In case of unbuffered consumers, this is the percentage (1.0f = 100%) of the demanded power which can be
    /// supplied. Blocks will work at a reduced efficiency if this is not equal to 1.0f.
    /// In case of buffered consumers, this is the percentage of power stored in relation to the maximum capacity.
    pub status: f32,
    pub init: bool,
    /// shared by the buildings of a graph
    pub graph: Rc<PowerGraph>,
    pub links: IntSeq,
}

impl Default for PowerModule {
    fn default() -> Self {
        Self::new()
    }
}

impl PowerModule {
    /// `PowerModule()`
    pub fn new() -> PowerModule {
        PowerModule { status: 0.0, init: false, graph: PowerGraph::new(), links: IntSeq::new() }
    }
}

impl BlockModule for PowerModule {
    fn write(&self, write: &mut Writes) {
        write.s(self.links.size);
        for i in 0..self.links.size {
            write.i(self.links.get(i));
        }
        write.f(self.status);
    }

    fn read(&mut self, read: &mut Reads) {
        self.links.clear();
        let amount = read.s();
        for _ in 0..amount {
            self.links.add(read.i());
        }
        self.status = read.f();
        if self.status.is_nan() || self.status.is_infinite() {
            self.status = 0.0;
        }
    }
}
