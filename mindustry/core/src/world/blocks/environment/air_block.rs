// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/AirBlock.java


use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::floor::Floor;

/// `AirBlock`
pub struct AirBlock {
    pub floor: Floor,

}

impl std::ops::Deref for AirBlock {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(AirBlock, floor, AirBlock::VT, unlockable);
crate::impl_block!(AirBlock, AirBlock::BVT);

impl AirBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.AirBlock", load: |_| {}, init: |this| { let f = crate::world::blocks::environment::floor::Floor::of(this); f.decoration.set(Some(f.this())); }, is_hidden: |_| true, ..Floor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: |_, _| {},
 ..Floor::BVT };

    /// The fields and the constructor body of `AirBlock(String name)`.
    pub fn new_part(name: &str) -> AirBlock {
        let this = AirBlock {
            floor: Floor::new_part(name),
        };
        this.always_replace.set(true);
        this.has_shadow.set(false);
        this.use_color.set(false);
        this.generate_icons.set(false);
        this.needs_surface.set(false);
        this.can_shadow.set(false);
        this.draw_cached.set(false);
        this.draw_dynamic.set(false);
        this
    }

    /// `AirBlock(String name)`
    pub fn new(name: &str) -> &'static AirBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        // wall = this (needs the object: after the constructor's other statements, which do not read it)
        b.wall.set(Some(b as &dyn crate::world::block::BlockT));
        b
    }
}

#[allow(unused_variables)]
impl AirBlock {

}
