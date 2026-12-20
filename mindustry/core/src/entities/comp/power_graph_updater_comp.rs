// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PowerGraphUpdaterComp.java

//! Port notes: the graph is held weakly (see `PowerGraph`).

use std::rc::Weak;

use mindustry_attrs::*;

use crate::gen_::*;
use crate::world::blocks::power::power_graph::PowerGraph;

#[implements(Entityc)]
#[entity_def(PowerGraphUpdaterc; serialize = false, genio = false)]
#[component]
pub struct PowerGraphUpdaterComp {
    #[transient]
    graph: Weak<PowerGraph>,
}

impl PowerGraphUpdaterComp {
    /// `update()`
    pub fn update<E: PowerGraphUpdaterc + ?Sized>(this: &E) {
        if let Some(g) = this.graph().upgrade() {
            g.update();
        }
    }
}
