// port of: Mindustry-160.8/core/src/mindustry/world/blocks/sandbox/PowerVoid.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_block::PowerBlock;

/// `PowerVoid`
pub struct PowerVoid {
    pub power_block: PowerBlock,

}

impl std::ops::Deref for PowerVoid {
    type Target = PowerBlock;

    fn deref(&self) -> &PowerBlock {
        &self.power_block
    }
}

crate::impl_content!(PowerVoid, power_block, PowerVoid::VT, unlockable);
crate::impl_block!(PowerVoid, PowerVoid::BVT);

impl PowerVoid {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.sandbox.PowerVoid", ..PowerBlock::VT };
    pub const BVT: BlockVt = BlockVt { ..PowerBlock::BVT };

    /// The fields and the constructor body of `PowerVoid(String name)`.
    pub fn new_part(name: &str) -> PowerVoid {
        let this = PowerVoid {
            power_block: PowerBlock::new_part(name),
        };
        this.consume_power(f32::MAX);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.enable_draw_status.set(false);
        this
    }

    /// `PowerVoid(String name)`
    pub fn new(name: &str) -> &'static PowerVoid {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl PowerVoid {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PowerVoid>().expect("ClassCastException: not a PowerVoid");
        (PowerBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.remove(Stat::powerUse());
    }

}
