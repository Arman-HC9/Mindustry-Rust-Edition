// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/CharacterOverlay.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods buildEditorConfig, charToData, drawBase,
// drawPlanRegion, editorPicked, getConfig, onPicked, placeEnded. public @Load(value = "character-overlay#", length =
// 64) TextureRegion[] letterRegions;.

use arc_core::graphics::g2d::texture_region::TextureRegion;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `CharacterOverlay`
#[mindustry_attrs::loads]
pub struct CharacterOverlay {
    pub overlay_floor: OverlayFloor,
    pub color: Cell<Color>,
    #[load("character-overlay#", length = 64)]
    pub letter_regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for CharacterOverlay {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(CharacterOverlay, overlay_floor, CharacterOverlay::VT, unlockable);
crate::impl_block!(CharacterOverlay, CharacterOverlay::BVT);

impl CharacterOverlay {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.CharacterOverlay", ..OverlayFloor::VT };
    pub const BVT: BlockVt = BlockVt { ..OverlayFloor::BVT };

    /// The fields and the constructor body of `CharacterOverlay(String name)`.
    pub fn new_part(name: &str) -> CharacterOverlay {
        let this = CharacterOverlay {
            overlay_floor: OverlayFloor::new_part(name),
            color: Cell::new(Color::white),
            letter_regions: RefCell::new(Default::default()),
        };
        this.save_data.set(true);
        this.variants.set(0);
        this.rotate.set(true);
        this.draw_arrow.set(false);
        this.save_config.set(true);
        this.editor_configurable.set(true);
        this
    }

    /// `CharacterOverlay(String name)`
    pub fn new(name: &str) -> &'static CharacterOverlay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
