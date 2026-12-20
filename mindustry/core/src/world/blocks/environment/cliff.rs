// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/Cliff.java


use arc_core::graphics::g2d::texture_region::TextureRegion;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Cliff`
#[mindustry_attrs::loads]
pub struct Cliff {
    pub block: Block,
    pub size: Cell<f32>,
    #[load("cliffmask#", length = 256)]
    pub cliffs: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for Cliff {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Cliff, block, Cliff::VT, unlockable);
crate::impl_block!(Cliff, Cliff::BVT);

impl Cliff {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.Cliff", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,

        minimap_color: |_, tile| {
            let mut c = tile.floor().map_color.get();
            c.mul_f(1.2);
            c.rgba()
        },
        ..Block::BVT
    };

    /// The fields and the constructor body of `Cliff(String name)`.
    pub fn new_part(name: &str) -> Cliff {
        let this = Cliff {
            block: Block::new_part(name),
            size: Cell::new(11.0),
            cliffs: RefCell::new(Default::default()),
        };
        this.breakable.set(false);
        this.always_replace.set(false);
        this.solid.set(true);
        this.cache_layer.set(crate::graphics::cache_layer::CacheLayer::walls_opt());
        this.fills_tile.set(false);
        this.has_shadow.set(false);
        this
    }

    /// `Cliff(String name)`
    pub fn new(name: &str) -> &'static Cliff {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl Cliff {
    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        let b = this.block();
        let c = (this as &dyn crate::ctype::content::ContentT).find_class::<Cliff>().expect("Cliff");
        let mut col = tile.floor().map_color.get();
        col.mul_f(1.6);
        Draw::color_c(&col);
        Draw::rect_region(&c.cliffs.borrow()[(tile.data.get() as u8) as usize], tile.worldx(), tile.worldy());
        Draw::color();
    }

}
