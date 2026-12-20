// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/TallBlock.java


use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `TallBlock`
pub struct TallBlock {
    pub block: Block,
    pub shadow_offset: Cell<f32>,
    pub layer: Cell<f32>,
    pub shadow_layer: Cell<f32>,
    pub rotation_rand: Cell<f32>,
    pub shadow_alpha: Cell<f32>,
}

impl std::ops::Deref for TallBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(TallBlock, block, TallBlock::VT, unlockable);
crate::impl_block!(TallBlock, TallBlock::BVT);

impl TallBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.TallBlock", init: |this| { Block::init_block(this); this.find_class::<Block>().expect("Block").has_shadow.set(true); }, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
        draw_shadow: |_, _| {},
        icons: Self::icons_vt,
 ..Block::BVT };

    /// The fields and the constructor body of `TallBlock(String name)`.
    pub fn new_part(name: &str) -> TallBlock {
        let this = TallBlock {
            block: Block::new_part(name),
            shadow_offset: Cell::new(-3.0),
            layer: Cell::new(crate::graphics::layer::Layer::power + 1.0),
            shadow_layer: Cell::new(crate::graphics::layer::Layer::power - 1.0),
            rotation_rand: Cell::new(20.0),
            shadow_alpha: Cell::new(0.6),
        };
        this.solid.set(true);
        this.clip_size.set(90.0);
        this.custom_shadow.set(true);
        this
    }

    /// `TallBlock(String name)`
    pub fn new(name: &str) -> &'static TallBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl TallBlock {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        let b = this.block();
        let t = (this as &dyn crate::ctype::content::ContentT).find_class::<TallBlock>().expect("TallBlock");
        let rot = Mathf::random_seed_range_sym(tile.pos() as i64 + 1, t.rotation_rand.get());

        Draw::z(t.shadow_layer.get());
        Draw::color_rgba(0.0, 0.0, 0.0, t.shadow_alpha.get());
        let shadow = if b.variants.get() > 0 { let vr = b.variant_shadow_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() } else { b.custom_shadow_region.borrow().clone() };
        Draw::rect_rot(&shadow, tile.worldx() + t.shadow_offset.get(), tile.worldy() + t.shadow_offset.get(), rot);

        Draw::color();

        Draw::z(t.layer.get());
        let region = if b.variants.get() > 0 { let vr = b.variant_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() } else { b.region.borrow().clone() };
        Draw::rect_rot(&region, tile.worldx(), tile.worldy(), rot);
    }

    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        if this.block().variants.get() == 0 { (Block::BVT.icons)(this) } else { vec![arc_core::core::Core::atlas().find(&format!("{}1", this.block().name))] }
    }

}
