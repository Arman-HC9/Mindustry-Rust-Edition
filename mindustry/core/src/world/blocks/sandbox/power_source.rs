// port of: Mindustry-160.8/core/src/mindustry/world/blocks/sandbox/PowerSource.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::power::power_node::PowerNodeBuild;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_node::PowerNode;

/// `PowerSource`
pub struct PowerSource {
    pub power_node: PowerNode,
    pub power_production: Cell<f32>,
}

impl std::ops::Deref for PowerSource {
    type Target = PowerNode;

    fn deref(&self) -> &PowerNode {
        &self.power_node
    }
}

crate::impl_content!(PowerSource, power_node, PowerSource::VT, unlockable);
crate::impl_block!(PowerSource, PowerSource::BVT);

impl PowerSource {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.sandbox.PowerSource", ..PowerNode::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(PowerSourceBuild::create), ..PowerNode::BVT };

    /// The fields and the constructor body of `PowerSource(String name)`.
    pub fn new_part(name: &str) -> PowerSource {
        let this = PowerSource {
            power_node: PowerNode::new_part(name),
            power_production: Cell::new(10000.0),
        };
        this.max_nodes.set(100);
        this.outputs_power.set(true);
        this.consumes_power.set(false);
        this.draw_disabled.set(true);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this
    }

    /// `PowerSource(String name)`
    pub fn new(name: &str) -> &'static PowerSource {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PowerSource.PowerSourceBuild`
pub struct PowerSourceBuild {
    pub power_node_build: PowerNodeBuild,
    /// the outer block (`PowerSource.this`)
    pub outer: &'static PowerSource,
}

impl std::ops::Deref for PowerSourceBuild {
    type Target = PowerNodeBuild;

    fn deref(&self) -> &PowerNodeBuild {
        &self.power_node_build
    }
}

crate::gen_::building::impl_building!(PowerSourceBuild, power_node_build, PowerSourceBuild::VT);

impl PowerSourceBuild {
    pub const VT: BuildingVt = BuildingVt {
        on_proximity_update: Self::on_proximity_update,
        get_power_production: |this| if this.enabled() { Self::of(this).outer.power_production.get() } else { 0.0 },
        simple_class_name: |_| "PowerSourceBuild".to_string(),
        ..PowerNodeBuild::VT
    };

    /// The fields of a new `PowerSourceBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PowerSourceBuild {
        let c: &'static dyn ContentT = outer;
        PowerSourceBuild {
            power_node_build: PowerNodeBuild::new_part(outer),
            outer: c.find_class::<PowerSource>().expect("ClassCastException: not a PowerSource"),
        }
    }

    /// `new PowerSourceBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PowerSourceBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PowerSourceBuild {
        this.find_class::<PowerSourceBuild>().expect("ClassCastException: not a PowerSourceBuild")
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (PowerNodeBuild::VT.on_proximity_update)(this);
        if !this.allow_update() {
            this.set_enabled(false);
        }
    }
}
