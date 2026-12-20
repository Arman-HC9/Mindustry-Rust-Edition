// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/TreeBlock.java


use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `TreeBlock`
#[mindustry_attrs::loads]
pub struct TreeBlock {
    pub block: Block,
    pub shadow_offset: Cell<f32>,
    #[load("@-shadow")]
    pub shadow: RefCell<TextureRegion>,
}

impl std::ops::Deref for TreeBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(TreeBlock, block, TreeBlock::VT, unlockable);
crate::impl_block!(TreeBlock, TreeBlock::BVT);

impl TreeBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.TreeBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
        draw_shadow: |_, _| {},
 ..Block::BVT };

    /// The fields and the constructor body of `TreeBlock(String name)`.
    pub fn new_part(name: &str) -> TreeBlock {
        let this = TreeBlock {
            block: Block::new_part(name),
            shadow_offset: Cell::new(-4.0),
            shadow: RefCell::new(Default::default()),
        };
        this.solid.set(true);
        this.clip_size.set(90.0);
        this.custom_shadow.set(true);
        this
    }

    /// `TreeBlock(String name)`
    pub fn new(name: &str) -> &'static TreeBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl TreeBlock {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        use arc_core::util::time::Time;
        let b = this.block();
        let tb = (this as &dyn crate::ctype::content::ContentT).find_class::<TreeBlock>().expect("TreeBlock");
        let region = b.region.borrow().clone();
        let (x, y) = (tile.worldx(), tile.worldy());
        let t = Time::get().time;
        let rot = Mathf::random_seed_int(tile.pos() as i64, 0, 4) as f32 * 90.0 + Mathf::sin_scl(t + x, 50.0, 0.5) + Mathf::sin_scl(t - y, 65.0, 0.9) + Mathf::sin_scl(t + y - x, 85.0, 0.9);
        let (w, h) = (region.width as f32 * region.scl(), region.height as f32 * region.scl());
        let (scl, mag) = (30.0f32, 0.2f32);

        let shad = if b.variants.get() == 0 { b.custom_shadow_region.borrow().clone() } else { let vr = b.variant_shadow_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() };

        if shad.found() {
            Draw::z(crate::graphics::layer::Layer::power - 1.0);
            Draw::rect_rot(&shad, tile.worldx() + tb.shadow_offset.get(), tile.worldy() + tb.shadow_offset.get(), rot);
        }

        let reg = if b.variants.get() == 0 { region.clone() } else { let vr = b.variant_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() };

        Draw::z(crate::graphics::layer::Layer::power + 1.0);
        Draw::rectv_rot(&reg, x, y, w, h, rot, &|vec| {
            let t = Time::get().time;
            vec.add_xy(Mathf::sin_scl(vec.y * 3.0 + t, scl, mag) + Mathf::sin_scl(vec.x * 3.0 - t, 70.0, 0.8), Mathf::cos_scl(vec.x * 3.0 + t + 8.0, scl + 6.0, mag * 1.1) + Mathf::sin_scl(vec.y * 3.0 - t, 50.0, 0.2));
        });
    }

}
