// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/UnitBlock.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::payloads::payload_block::PayloadBlockBuild;
use std::cell::Cell;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `UnitBlock`
pub struct UnitBlock {
    pub payload_block: PayloadBlock,

}

impl std::ops::Deref for UnitBlock {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(UnitBlock, payload_block, UnitBlock::VT, unlockable);
crate::impl_block!(UnitBlock, UnitBlock::BVT);

impl UnitBlock {
    /// `unitBlockSpawn(Tile tile)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "UnitBlockSpawnCallPacket")]
    pub fn unit_block_spawn(tile: Option<Rc<crate::world::tile::Tile>>) {
        let Some(build) = tile.and_then(|t| t.build()) else { return };
        let Some(me) = build.find_class::<UnitBuild>() else { return };
        me.spawned();
    }

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.units.UnitBlock", ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(UnitBuild::create), ..PayloadBlock::BVT };

    /// The fields and the constructor body of `UnitBlock(String name)`.
    pub fn new_part(name: &str) -> UnitBlock {
        let this = UnitBlock {
            payload_block: PayloadBlock::new_part(name),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::units);
        this.outputs_payload.set(true);
        this.rotate.set(true);
        this.update.set(true);
        this.solid.set(true);
        this
    }

    /// `UnitBlock(String name)`
    pub fn new(name: &str) -> &'static UnitBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `UnitBlock.UnitBuild`
pub struct UnitBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`UnitBlock.this`)
    pub outer: &'static UnitBlock,
    pub progress: Cell<f32>,
    pub time: Cell<f32>,
    pub speed_scl: Cell<f32>,
}

impl std::ops::Deref for UnitBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(UnitBuild, payload_block_build, UnitBuild::VT);

impl UnitBuild {
    pub const VT: BuildingVt = BuildingVt {
        simple_class_name: |_| "UnitBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// The fields of a new `UnitBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnitBuild {
        let c: &'static dyn ContentT = outer;
        UnitBuild {
            payload_block_build: { let p = PayloadBlockBuild::new_part(outer); p.pvt.set(&UnitBuild::PVT); p },
            outer: c.find_class::<UnitBlock>().expect("ClassCastException: not a UnitBlock"),
            progress: Cell::new(0.0),
            time: Cell::new(0.0),
            speed_scl: Cell::new(0.0),
        }
    }

    /// `new UnitBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnitBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnitBuild {
        this.find_class::<UnitBuild>().expect("ClassCastException: not a UnitBuild")
    }

    pub const PVT: crate::world::blocks::payloads::payload_block::PayloadBlockBuildVt = crate::world::blocks::payloads::payload_block::PayloadBlockBuildVt { dump_payload: Self::dump_payload_unit, ..PayloadBlockBuild::PVT };

    /// `spawned()`
    pub fn spawned(&self) {
        self.progress.set(0.0);
        *self.payload_block_build.payload.borrow_mut() = None;
    }

    /// `dumpPayload()` of `UnitBuild`
    pub fn dump_payload_unit(this: &dyn Buildingc) {
        // (virtual `dumpPayload()` of `UnitBuild`)
        let pb = PayloadBlockBuild::of(this);
        let payload = pb.payload.borrow().clone().expect("payload");
        if payload.dump() {
            crate::gen_::call::Call::unit_block_spawn(Some(this.tile()));
        }
    }
}
