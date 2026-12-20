// port of: Mindustry-160.8/core/src/mindustry/world/blocks/legacy/LegacyBlock.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `LegacyBlock`
pub struct LegacyBlock {
    pub block: Block,

}

impl std::ops::Deref for LegacyBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LegacyBlock, block, LegacyBlock::VT, unlockable);
crate::impl_block!(LegacyBlock, LegacyBlock::BVT);

impl LegacyBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.legacy.LegacyBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        // removes this block from the world, or replaces it with something else
        remove_self: Some(|_, tile| tile.remove()),
        ..Block::BVT
    };

    /// The fields and the constructor body of `LegacyBlock(String name)`.
    pub fn new_part(name: &str) -> LegacyBlock {
        let this = LegacyBlock {
            block: Block::new_part(name),
        };
        this.in_editor.set(false);
        this.generate_icons.set(false);
        this
    }

    /// `LegacyBlock(String name)`
    pub fn new(name: &str) -> &'static LegacyBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
