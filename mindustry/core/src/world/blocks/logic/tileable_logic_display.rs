// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/TileableLogicDisplay.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods linkDisplays. public @Load(value = "@-#",
// length = 47) TextureRegion[] tileRegion;.

use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::logic::logic_display::LogicDisplay;

/// `TileableLogicDisplay`
#[mindustry_attrs::loads]
pub struct TileableLogicDisplay {
    pub logic_display: LogicDisplay,
    pub max_display_dimensions: Cell<i32>,
    #[load("@-back")]
    pub back_region: RefCell<TextureRegion>,
    pub frame_size: Cell<i32>,
    #[load("@-#", length = 47)]
    pub tile_region: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for TileableLogicDisplay {
    type Target = LogicDisplay;

    fn deref(&self) -> &LogicDisplay {
        &self.logic_display
    }
}

crate::impl_content!(TileableLogicDisplay, logic_display, TileableLogicDisplay::VT, unlockable);
crate::impl_block!(TileableLogicDisplay, TileableLogicDisplay::BVT);

impl TileableLogicDisplay {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.logic.TileableLogicDisplay", ..LogicDisplay::VT };
    pub const BVT: BlockVt = BlockVt { ..LogicDisplay::BVT };

    /// The fields and the constructor body of `TileableLogicDisplay(String name)`.
    pub fn new_part(name: &str) -> TileableLogicDisplay {
        let this = TileableLogicDisplay {
            logic_display: LogicDisplay::new_part(name),
            max_display_dimensions: Cell::new(16),
            back_region: RefCell::new(Default::default()),
            frame_size: Cell::new(6),
            tile_region: RefCell::new(Default::default()),
        };
        this.display_size.set(32);
        this.allow_rectangle_placement.set(true);
        this
    }

    /// `TileableLogicDisplay(String name)`
    pub fn new(name: &str) -> &'static TileableLogicDisplay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
