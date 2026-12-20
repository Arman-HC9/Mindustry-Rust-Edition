// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/SingleBlockProducer.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::payloads::block_producer::BlockProducerBuild;
use std::cell::Cell;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::block_producer::BlockProducer;

/// `SingleBlockProducer`
pub struct SingleBlockProducer {
    pub block_producer: BlockProducer,

    pub result: Cell<&'static dyn crate::world::block::BlockT>,
}

impl std::ops::Deref for SingleBlockProducer {
    type Target = BlockProducer;

    fn deref(&self) -> &BlockProducer {
        &self.block_producer
    }
}

crate::impl_content!(SingleBlockProducer, block_producer, SingleBlockProducer::VT, unlockable);
crate::impl_block!(SingleBlockProducer, SingleBlockProducer::BVT);

impl SingleBlockProducer {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.production.SingleBlockProducer", ..BlockProducer::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(SingleBlockProducerBuild::create), ..BlockProducer::BVT };

    /// The fields and the constructor body of `SingleBlockProducer(String name)`.
    pub fn new_part(name: &str) -> SingleBlockProducer {
        SingleBlockProducer {
            block_producer: BlockProducer::new_part(name),
            result: Cell::new(crate::content::blocks::Blocks::router()),
        }
    }

    /// `SingleBlockProducer(String name)`
    pub fn new(name: &str) -> &'static SingleBlockProducer {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `SingleBlockProducer.SingleBlockProducerBuild`
pub struct SingleBlockProducerBuild {
    pub block_producer_build: BlockProducerBuild,
    /// the outer block (`SingleBlockProducer.this`)
    pub outer: &'static SingleBlockProducer,
}

impl std::ops::Deref for SingleBlockProducerBuild {
    type Target = BlockProducerBuild;

    fn deref(&self) -> &BlockProducerBuild {
        &self.block_producer_build
    }
}

crate::gen_::building::impl_building!(SingleBlockProducerBuild, block_producer_build, SingleBlockProducerBuild::VT);

impl SingleBlockProducerBuild {
    pub const VT: BuildingVt = BuildingVt {
        simple_class_name: |_| "SingleBlockProducerBuild".to_string(),
        ..BlockProducerBuild::VT
    };

    /// The fields of a new `SingleBlockProducerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> SingleBlockProducerBuild {
        let c: &'static dyn ContentT = outer;
        SingleBlockProducerBuild {
            block_producer_build: { let b = BlockProducerBuild::new_part(outer); b.recipe_fn.set(|this| Some(SingleBlockProducerBuild::of(this).outer.result.get())); b },
            outer: c.find_class::<SingleBlockProducer>().expect("ClassCastException: not a SingleBlockProducer"),
        }
    }

    /// `new SingleBlockProducerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(SingleBlockProducerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &SingleBlockProducerBuild {
        this.find_class::<SingleBlockProducerBuild>().expect("ClassCastException: not a SingleBlockProducerBuild")
    }
}
