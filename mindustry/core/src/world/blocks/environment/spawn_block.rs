// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/SpawnBlock.java


use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `SpawnBlock`
pub struct SpawnBlock {
    pub overlay_floor: OverlayFloor,

}

impl std::ops::Deref for SpawnBlock {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(SpawnBlock, overlay_floor, SpawnBlock::VT, unlockable);
crate::impl_block!(SpawnBlock, SpawnBlock::BVT);

impl SpawnBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.SpawnBlock", ..OverlayFloor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
 ..OverlayFloor::BVT };

    /// The fields and the constructor body of `SpawnBlock(String name)`.
    pub fn new_part(name: &str) -> SpawnBlock {
        let this = SpawnBlock {
            overlay_floor: OverlayFloor::new_part(name),
        };
        this.variants.set(0);
        this.needs_surface.set(false);
        this
    }

    /// `SpawnBlock(String name)`
    pub fn new(name: &str) -> &'static SpawnBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl SpawnBlock {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        // only the editor draws the spawn
        if tile.is_editor_tile() {
            (OverlayFloor::BVT.draw_base)(this, tile);
        }
    }

}
