// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/StaticTree.java

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::static_wall::StaticWall;

/// `StaticTree`
pub struct StaticTree {
    pub static_wall: StaticWall,

}

impl std::ops::Deref for StaticTree {
    type Target = StaticWall;

    fn deref(&self) -> &StaticWall {
        &self.static_wall
    }
}

crate::impl_content!(StaticTree, static_wall, StaticTree::VT, unlockable);
crate::impl_block!(StaticTree, StaticTree::BVT);

impl StaticTree {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.StaticTree", ..StaticWall::VT };
    pub const BVT: BlockVt = BlockVt { draw_base: Self::draw_base_vt, ..StaticWall::BVT };

    /// The fields and the constructor body of `StaticTree(String name)`.
    pub fn new_part(name: &str) -> StaticTree {
        let this = StaticTree {
            static_wall: StaticWall::new_part(name),
        };
        this.variants.set(0);
        this
    }

    /// `StaticTree(String name)`
    pub fn new(name: &str) -> &'static StaticTree {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl StaticTree {
    /// `drawBase(Tile tile)`
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        let b = this.block();
        let reg = if b.variants.get() > 0 { let vr = b.variant_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() } else { b.region.borrow().clone() };

        let mut r = reg.clone();
        let tilesize = crate::vars::Vars::tilesize;
        let crop = (r.width - tilesize * 4) / 2;
        let mut ox = 0.0f32;
        let mut oy = 0.0f32;

        for i in 0..4 {
            let near = tile.nearby_rot(i);
            if near.is_some_and(|t| (t.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::static_wall::StaticWall>().is_some()) {
                if i == 0 {
                    r.set_width(r.width - crop);
                    ox -= crop as f32 / 2.0;
                } else if i == 1 {
                    r.set_y(r.get_y() + crop);
                    oy -= crop as f32 / 2.0;
                } else if i == 2 {
                    r.set_x(r.get_x() + crop);
                    ox += crop as f32 / 2.0;
                } else {
                    r.set_height(r.height - crop);
                    oy += crop as f32 / 2.0;
                }
            }
        }
        Draw::rect_region(&r, tile.drawx() + ox * Draw::scl(), tile.drawy() + oy * Draw::scl());
    }
}
