// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/Prop.java


use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Prop`
pub struct Prop {
    pub block: Block,
    pub layer: Cell<f32>,
}

impl std::ops::Deref for Prop {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Prop, block, Prop::VT, unlockable);
crate::impl_block!(Prop, Prop::BVT);

impl Prop {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.Prop", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
        icons: Self::icons_vt,
 ..Block::BVT };

    /// The fields and the constructor body of `Prop(String name)`.
    pub fn new_part(name: &str) -> Prop {
        let this = Prop {
            block: Block::new_part(name),
            layer: Cell::new(crate::graphics::layer::Layer::blockProp),
        };
        this.breakable.set(true);
        this.always_replace.set(true);
        this.instant_deconstruct.set(true);
        this.unit_move_breakable.set(true);
        this.break_effect.set(crate::content::fx::Fx::break_prop().this());
        *this.break_sound.borrow_mut() = crate::gen_::Sounds::rockBreak();
        this
    }

    /// `Prop(String name)`
    pub fn new(name: &str) -> &'static Prop {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl Prop {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        let b = this.block();
        let p = (this as &dyn crate::ctype::content::ContentT).find_class::<Prop>().expect("Prop");
        Draw::z(p.layer.get());
        let region = if b.variants.get() > 0 { let vr = b.variant_regions.borrow(); vr[Mathf::random_seed_int(tile.pos() as i64, 0, 0.max(vr.len() as i32 - 1)) as usize].clone() } else { b.region.borrow().clone() };
        Draw::rect_region(&region, tile.worldx(), tile.worldy());
    }

    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        if this.block().variants.get() == 0 { (Block::BVT.icons)(this) } else { vec![arc_core::core::Core::atlas().find(&format!("{}1", this.block().name))] }
    }

}
