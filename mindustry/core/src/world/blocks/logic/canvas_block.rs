// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/CanvasBlock.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods drawPlanRegion, getByte, init, makePixmap,
// public IntIntMap colorToIndex = new IntIntMap();; protected @Nullable
// Pixmap previewPixmap; // please use only for previews; protected @Nullable Texture previewTexture;;
// CanvasBlock(String name): config(byte[].class, (CanvasBuild build, byte[] bytes) -> { if(build.data.length ==
// bytes.length){ System.arraycopy(bytes, 0, build.data, 0, bytes.length); build.invalidated = true; } }).

use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `CanvasBlock`
#[mindustry_attrs::loads]
pub struct CanvasBlock {
    pub block: Block,
    pub padding: Cell<f32>,
    pub canvas_size: Cell<i32>,
    pub bits_per_pixel: Cell<i32>,
    #[load("@-side1")]
    pub side1: RefCell<TextureRegion>,
    #[load("@-side2")]
    pub side2: RefCell<TextureRegion>,
    #[load("@-corner1")]
    pub corner1: RefCell<TextureRegion>,
    #[load("@-corner2")]
    pub corner2: RefCell<TextureRegion>,
    pub temp_blend: Cell<i32>,
    pub palette: RefCell<Vec<i32>>,
}

impl std::ops::Deref for CanvasBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(CanvasBlock, block, CanvasBlock::VT, unlockable);
crate::impl_block!(CanvasBlock, CanvasBlock::BVT);

impl CanvasBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.logic.CanvasBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { ..Block::BVT };

    /// The fields and the constructor body of `CanvasBlock(String name)`.
    pub fn new_part(name: &str) -> CanvasBlock {
        let this = CanvasBlock {
            block: Block::new_part(name),
            padding: Cell::new(0.0),
            canvas_size: Cell::new(8),
            bits_per_pixel: Cell::new(0),
            side1: RefCell::new(Default::default()),
            side2: RefCell::new(Default::default()),
            corner1: RefCell::new(Default::default()),
            corner2: RefCell::new(Default::default()),
            temp_blend: Cell::new(0),
            palette: RefCell::new(vec![0x362944ff, 0xc45d9fff_u32 as i32, 0xe39aacff_u32 as i32, 0xf0dab1ff_u32 as i32, 0x6461c2ff, 0x2ba9b4ff, 0x93d4b5ff_u32 as i32, 0xf0f6e8ff_u32 as i32]),
        };
        this.configurable.set(true);
        this.destructible.set(true);
        this.can_overdrive.set(false);
        this.solid.set(true);
        // PORT-INCOMPLETE: config(byte[].class, (CanvasBuild build, byte[] bytes) -> { if(build.data.length == bytes.length){ System.arraycopy(bytes, 0, build.data, 0, bytes.length); build.invalidated = true; } })
        this
    }

    /// `CanvasBlock(String name)`
    pub fn new(name: &str) -> &'static CanvasBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `setPaletteFromString(String value)`
    pub fn set_palette_from_string(&self, value: &str) {
        let split = arc_core::rt::jregex::split(value, "\n");
        *self.palette.borrow_mut() = split
            .iter()
            .map(|s| (i32::from_str_radix(s, 16).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{s}\"")) << 8) | 0xff)
            .collect();
    }

}
