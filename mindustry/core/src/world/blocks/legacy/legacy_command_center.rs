// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyCommandCenter.java

use std::rc::Rc;

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ctype::content::{leak, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::legacy::legacy_block::LegacyBlock;

/// `LegacyCommandCenter`
pub struct LegacyCommandCenter {
    pub legacy_block: LegacyBlock,

}

impl std::ops::Deref for LegacyCommandCenter {
    type Target = LegacyBlock;

    fn deref(&self) -> &LegacyBlock {
        &self.legacy_block
    }
}

crate::impl_content!(LegacyCommandCenter, legacy_block, LegacyCommandCenter::VT, unlockable);
crate::impl_block!(LegacyCommandCenter, LegacyCommandCenter::BVT);

impl LegacyCommandCenter {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.legacy.LegacyCommandCenter", ..LegacyBlock::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LegacyCommandBuild::create), ..LegacyBlock::BVT };

    /// The fields and the constructor body of `LegacyCommandCenter(String name)`.
    pub fn new_part(name: &str) -> LegacyCommandCenter {
        let this = LegacyCommandCenter {
            legacy_block: LegacyBlock::new_part(name),
        };
        this.update.set(true);
        this
    }

    /// `LegacyCommandCenter(String name)`
    pub fn new(name: &str) -> &'static LegacyCommandCenter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LegacyCommandCenter.LegacyCommandBuild`
pub struct LegacyCommandBuild {
    pub building: Building,
}

impl std::ops::Deref for LegacyCommandBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LegacyCommandBuild, building, LegacyCommandBuild::VT);

impl LegacyCommandBuild {
    pub const VT: BuildingVt = BuildingVt { write: Self::write, read_revision: Self::read_revision, simple_class_name: |_| "LegacyCommandBuild".to_string(), ..Building::VT };

    /// `new LegacyCommandBuild()` (inner class of `outer`)
    pub fn create(_outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(LegacyCommandBuild { building: Building::new_part() })
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.b(0);
    }

    /// `read(Reads read, byte version)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, version: i8) {
        (Building::VT.read_revision)(this, read, version);
        read.b();
    }
}
