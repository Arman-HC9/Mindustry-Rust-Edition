// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyUnitFactory.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods removeSelf. public Block replacement =
// Blocks.air;.

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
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
    pub const BVT: BlockVt = BlockVt { ..LegacyBlock::BVT };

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
