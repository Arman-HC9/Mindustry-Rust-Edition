// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/RuneOverlay.java

// PORT-INCOMPLETE: skeleton (fields and constructors). Missing: methods buildEditorConfig, bytesToString, drawBase,
// drawPlanRegion, editorPicked, getConfig, onPicked, placeEnded, stringToBytes. public @Load(value = "@#", fallback =
// "rune-overlay#", length = characters) TextureRegion[] letterRegions;.

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `RuneOverlay`
pub struct RuneOverlay {
    pub overlay_floor: OverlayFloor,
    pub color: Cell<Color>,
}

impl std::ops::Deref for RuneOverlay {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(RuneOverlay, overlay_floor, RuneOverlay::VT, unlockable);
crate::impl_block!(RuneOverlay, RuneOverlay::BVT);

impl RuneOverlay {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.RuneOverlay", ..OverlayFloor::VT };
    pub const BVT: BlockVt = BlockVt { ..OverlayFloor::BVT };

    /// The fields and the constructor body of `RuneOverlay(String name)`.
    pub fn new_part(name: &str) -> RuneOverlay {
        let this = RuneOverlay {
            overlay_floor: OverlayFloor::new_part(name),
            color: Cell::new(Color::white),
        };
        this.save_data.set(true);
        this.variants.set(0);
        this.save_config.set(true);
        this.editor_configurable.set(true);
        this
    }

    /// `RuneOverlay(String name)`
    pub fn new(name: &str) -> &'static RuneOverlay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
