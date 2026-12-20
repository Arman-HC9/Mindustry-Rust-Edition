// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyMechPad.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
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
    pub const BVT: BlockVt = BlockVt { ..LegacyBlock::BVT };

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
