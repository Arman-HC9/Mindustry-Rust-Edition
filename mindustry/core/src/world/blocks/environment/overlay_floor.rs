// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/OverlayFloor.java


use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::floor::Floor;

/// `OverlayFloor`
pub struct OverlayFloor {
    pub floor: Floor,

}

impl std::ops::Deref for OverlayFloor {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(OverlayFloor, floor, OverlayFloor::VT, unlockable);
crate::impl_block!(OverlayFloor, OverlayFloor::BVT);

impl OverlayFloor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.OverlayFloor", ..Floor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
        can_place_on: Self::can_place_on_vt,
 is_overlay: |_| true, ..Floor::BVT };

    /// The fields and the constructor body of `OverlayFloor(String name)`.
    pub fn new_part(name: &str) -> OverlayFloor {
        let this = OverlayFloor {
            floor: Floor::new_part(name),
        };
        this.use_color.set(false);
        this
    }

    /// `OverlayFloor(String name)`
    pub fn new(name: &str) -> &'static OverlayFloor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl OverlayFloor {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        let b = this.block();
        let vr = b.variant_regions.borrow();
        Draw::rect_region(&vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize], tile.worldx(), tile.worldy());
    }

    fn can_place_on_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>, team: &'static crate::game::team::Team, rotation: i32) -> bool {
        let f = crate::world::blocks::environment::floor::Floor::of(this as &dyn crate::ctype::content::ContentT);
        !f.wall_ore.get() || tile.block().solid.get()
    }

}
