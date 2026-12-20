// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyCommandCenter.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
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
    pub const BVT: BlockVt = BlockVt { ..LegacyBlock::BVT };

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
