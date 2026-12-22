// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/LongPowerNode.java

#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use crate::world::blocks::power::power_node::PowerNodeBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_node::PowerNode;

/// `LongPowerNode`
#[mindustry_attrs::loads]
pub struct LongPowerNode {
    pub power_node: PowerNode,
    #[load("@-glow")]
    pub glow: RefCell<TextureRegion>,
    pub glow_color: Cell<Color>,
    pub glow_scl: Cell<f32>,
    pub glow_mag: Cell<f32>,
}

impl std::ops::Deref for LongPowerNode {
    type Target = PowerNode;

    fn deref(&self) -> &PowerNode {
        &self.power_node
    }
}

crate::impl_content!(LongPowerNode, power_node, LongPowerNode::VT, unlockable);
crate::impl_block!(LongPowerNode, LongPowerNode::BVT);

impl LongPowerNode {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.power.LongPowerNode", load: Self::load_long_power_node, ..PowerNode::VT };

    /// `load()`
    fn load_long_power_node(this: &dyn ContentT) {
        (PowerNode::VT.load)(this);
        let b = this.find_class::<LongPowerNode>().expect("ClassCastException: not a LongPowerNode");
        let atlas = arc_core::core::Core::atlas();
        *b.laser.borrow_mut() = atlas.find_def(&format!("{}-beam", b.name), "power-beam");
        *b.laser_end.borrow_mut() = atlas.find_def(&format!("{}-beam-end", b.name), "power-beam-end");
    }
    pub const BVT: BlockVt = BlockVt { build_type: Some(LongPowerNodeBuild::create), ..PowerNode::BVT };

    /// The fields and the constructor body of `LongPowerNode(String name)`.
    pub fn new_part(name: &str) -> LongPowerNode {
        let this = LongPowerNode {
            power_node: PowerNode::new_part(name),
            glow: RefCell::new(Default::default()),
            glow_color: Cell::new({ let mut c = Color::value_of("cbfd81"); c.set_a(0.45); c }),
            glow_scl: Cell::new(16.0),
            glow_mag: Cell::new(0.6),
        };
        this.draw_range.set(false);
        this
    }

    /// `LongPowerNode(String name)`
    pub fn new(name: &str) -> &'static LongPowerNode {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LongPowerNode.LongPowerNodeBuild`
pub struct LongPowerNodeBuild {
    pub power_node_build: PowerNodeBuild,
    /// the outer block (`LongPowerNode.this`)
    pub outer: &'static LongPowerNode,
    pub warmup: Cell<f32>,
}

impl std::ops::Deref for LongPowerNodeBuild {
    type Target = PowerNodeBuild;

    fn deref(&self) -> &PowerNodeBuild {
        &self.power_node_build
    }
}

crate::gen_::building::impl_building!(LongPowerNodeBuild, power_node_build, LongPowerNodeBuild::VT);

impl LongPowerNodeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        simple_class_name: |_| "LongPowerNodeBuild".to_string(),
        ..PowerNodeBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (PowerNodeBuild::VT.draw)(this);

        let me = Self::of(this);
        let o = me.outer;
        if me.warmup.get() > 0.001 {
            let mut c = o.glow_color.get();
            c.mula(me.warmup.get());
            c.mula(1.0 - o.glow_mag.get() + Mathf::absin_time(o.glow_scl.get(), o.glow_mag.get()));
            Drawf::additive(&o.glow.borrow(), c, this.x(), this.y());
        }
    }

    /// The fields of a new `LongPowerNodeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LongPowerNodeBuild {
        let c: &'static dyn ContentT = outer;
        LongPowerNodeBuild {
            power_node_build: PowerNodeBuild::new_part(outer),
            outer: c.find_class::<LongPowerNode>().expect("ClassCastException: not a LongPowerNode"),
            warmup: Cell::new(0.0),
        }
    }

    /// `new LongPowerNodeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LongPowerNodeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LongPowerNodeBuild {
        this.find_class::<LongPowerNodeBuild>().expect("ClassCastException: not a LongPowerNodeBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PowerNodeBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let has_links = this.power().as_ref().unwrap().links.size() > 0;
        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), if has_links { 1.0 } else { 0.0 }, 0.05));
    }
}
