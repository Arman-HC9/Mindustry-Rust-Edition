// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/EmptyFloor.java


use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::floor::Floor;

/// `EmptyFloor`
pub struct EmptyFloor {
    pub floor: Floor,

}

impl std::ops::Deref for EmptyFloor {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(EmptyFloor, floor, EmptyFloor::VT, unlockable);
crate::impl_block!(EmptyFloor, EmptyFloor::BVT);

impl EmptyFloor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.EmptyFloor", ..Floor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
 ..Floor::BVT };

    /// The fields and the constructor body of `EmptyFloor(String name)`.
    pub fn new_part(name: &str) -> EmptyFloor {
        let this = EmptyFloor {
            floor: Floor::new_part(name),
        };
        this.variants.set(0);
        this.can_shadow.set(false);
        this.placeable_on.set(false);
        this.solid.set(true);
        this.draw_edge_out.set(false);
        this.supports_being_overlaid.set(false);
        this
    }

    /// `EmptyFloor(String name)`
    pub fn new(name: &str) -> &'static EmptyFloor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl EmptyFloor {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        // draws only edges, never itself
        let f = crate::world::blocks::environment::floor::Floor::of(this as &dyn crate::ctype::content::ContentT);
        f.draw_edges(tile);

        let floor = tile.overlay();
        if !floor.is_air() && !std::ptr::addr_eq(floor as *const _, f as *const _) {
            floor.draw_base(tile);
        }
    }

}
