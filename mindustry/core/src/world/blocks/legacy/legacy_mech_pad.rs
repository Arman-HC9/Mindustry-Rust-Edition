// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyMechPad.java

use std::rc::Rc;

use arc_core::util::io::reads::Reads;

use crate::ctype::content::{leak, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::legacy::legacy_block::LegacyBlock;

/// `LegacyMechPad`
pub struct LegacyMechPad {
    pub legacy_block: LegacyBlock,

}

impl std::ops::Deref for LegacyMechPad {
    type Target = LegacyBlock;

    fn deref(&self) -> &LegacyBlock {
        &self.legacy_block
    }
}

crate::impl_content!(LegacyMechPad, legacy_block, LegacyMechPad::VT, unlockable);
crate::impl_block!(LegacyMechPad, LegacyMechPad::BVT);

impl LegacyMechPad {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.legacy.LegacyMechPad", ..LegacyBlock::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LegacyMechPadBuild::create), ..LegacyBlock::BVT };

    /// The fields and the constructor body of `LegacyMechPad(String name)`.
    pub fn new_part(name: &str) -> LegacyMechPad {
        let this = LegacyMechPad {
            legacy_block: LegacyBlock::new_part(name),
        };
        this.update.set(true);
        this.has_power.set(true);
        this
    }

    /// `LegacyMechPad(String name)`
    pub fn new(name: &str) -> &'static LegacyMechPad {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LegacyMechPad.LegacyMechPadBuild`: only reads the data of the old mech pads.
pub struct LegacyMechPadBuild {
    pub building: Building,
}

impl std::ops::Deref for LegacyMechPadBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LegacyMechPadBuild, building, LegacyMechPadBuild::VT);

impl LegacyMechPadBuild {
    pub const VT: BuildingVt = BuildingVt { read_revision: Self::read_revision, simple_class_name: |_| "LegacyMechPadBuild".to_string(), ..Building::VT };

    /// `new LegacyMechPadBuild()` (inner class of `outer`)
    pub fn create(_outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(LegacyMechPadBuild { building: Building::new_part() })
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        // read 3 floats for pad data, and discard them
        read.f();
        read.f();
        read.f();
    }
}
