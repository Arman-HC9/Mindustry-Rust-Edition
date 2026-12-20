// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyUnitFactory.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;

use arc_core::util::io::reads::Reads;

use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::legacy::legacy_block::LegacyBlock;

/// `LegacyUnitFactory`
pub struct LegacyUnitFactory {
    pub legacy_block: LegacyBlock,

    pub replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
}

impl std::ops::Deref for LegacyUnitFactory {
    type Target = LegacyBlock;

    fn deref(&self) -> &LegacyBlock {
        &self.legacy_block
    }
}

crate::impl_content!(LegacyUnitFactory, legacy_block, LegacyUnitFactory::VT, unlockable);
crate::impl_block!(LegacyUnitFactory, LegacyUnitFactory::BVT);

impl LegacyUnitFactory {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.legacy.LegacyUnitFactory", ..LegacyBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        build_type: Some(LegacyUnitFactoryBuild::create),
        remove_self: Some(|this, tile| {
            let rot = tile.build().map_or(0, |b| b.rotation());
            let f = (this as &dyn crate::ctype::content::ContentT).find_class::<LegacyUnitFactory>().expect("LegacyUnitFactory");
            tile.set_block_rot(f.replacement.get().expect("NullPointerException: replacement"), tile.team(), rot);
        }),
        ..LegacyBlock::BVT
    };

    /// The fields and the constructor body of `LegacyUnitFactory(String name)`.
    pub fn new_part(name: &str) -> LegacyUnitFactory {
        let this = LegacyUnitFactory {
            legacy_block: LegacyBlock::new_part(name),
            replacement: Cell::new(crate::content::blocks::Blocks::air_opt()),
        };
        this.update.set(true);
        this.has_power.set(true);
        this.has_items.set(true);
        this.solid.set(false);
        this
    }

    /// `LegacyUnitFactory(String name)`
    pub fn new(name: &str) -> &'static LegacyUnitFactory {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LegacyUnitFactory.LegacyUnitFactoryBuild`: only reads the data of the old unit factories.
pub struct LegacyUnitFactoryBuild {
    pub building: Building,
}

impl std::ops::Deref for LegacyUnitFactoryBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LegacyUnitFactoryBuild, building, LegacyUnitFactoryBuild::VT);

impl LegacyUnitFactoryBuild {
    pub const VT: BuildingVt = BuildingVt { read_revision: Self::read_revision, simple_class_name: |_| "LegacyUnitFactoryBuild".to_string(), ..Building::VT };

    /// `new LegacyUnitFactoryBuild()` (inner class of `outer`)
    pub fn create(_outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(LegacyUnitFactoryBuild { building: Building::new_part() })
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        // build time
        read.f();
        if revision == 0 {
            // spawn count
            read.i();
        }
    }
}
