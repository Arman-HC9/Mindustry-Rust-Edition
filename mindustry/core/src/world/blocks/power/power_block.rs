// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/PowerBlock.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `PowerBlock`
pub struct PowerBlock {
    pub block: Block,

}

impl std::ops::Deref for PowerBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(PowerBlock, block, PowerBlock::VT, unlockable);
crate::impl_block!(PowerBlock, PowerBlock::BVT);

impl PowerBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.power.PowerBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { ..Block::BVT };

    /// The fields and the constructor body of `PowerBlock(String name)`.
    pub fn new_part(name: &str) -> PowerBlock {
        let this = PowerBlock {
            block: Block::new_part(name),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_power.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::power);
        this
    }

    /// `PowerBlock(String name)`
    pub fn new(name: &str) -> &'static PowerBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
