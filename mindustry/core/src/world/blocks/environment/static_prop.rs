// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/StaticProp.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::prop::Prop;

/// `StaticProp`
pub struct StaticProp {
    pub prop: Prop,

}

impl std::ops::Deref for StaticProp {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.prop
    }
}

crate::impl_content!(StaticProp, prop, StaticProp::VT, unlockable);
crate::impl_block!(StaticProp, StaticProp::BVT);

impl StaticProp {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.StaticProp", ..Prop::VT };
    pub const BVT: BlockVt = BlockVt { ..Prop::BVT };

    /// The fields and the constructor body of `StaticProp(String name)`.
    pub fn new_part(name: &str) -> StaticProp {
        let this = StaticProp {
            prop: Prop::new_part(name),
        };
        this.draw_dynamic.set(false);
        this.draw_cached.set(true);
        this
    }

    /// `StaticProp(String name)`
    pub fn new(name: &str) -> &'static StaticProp {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
