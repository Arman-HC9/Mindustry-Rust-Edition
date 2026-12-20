// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/PowerDistributor.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_block::PowerBlock;

/// `PowerDistributor`
pub struct PowerDistributor {
    pub power_block: PowerBlock,

}

impl std::ops::Deref for PowerDistributor {
    type Target = PowerBlock;

    fn deref(&self) -> &PowerBlock {
        &self.power_block
    }
}

crate::impl_content!(PowerDistributor, power_block, PowerDistributor::VT, unlockable);
crate::impl_block!(PowerDistributor, PowerDistributor::BVT);

impl PowerDistributor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.power.PowerDistributor", ..PowerBlock::VT };
    pub const BVT: BlockVt = BlockVt { ..PowerBlock::BVT };

    /// The fields and the constructor body of `PowerDistributor(String name)`.
    pub fn new_part(name: &str) -> PowerDistributor {
        let this = PowerDistributor {
            power_block: PowerBlock::new_part(name),
        };
        this.consumes_power.set(false);
        this.outputs_power.set(true);
        this
    }

    /// `PowerDistributor(String name)`
    pub fn new(name: &str) -> &'static PowerDistributor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
