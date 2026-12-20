// port of: Arc-160.8/extensions/flabel/src/arc/flabel/FGlyph.java

//! Extension of `Glyph` with additional data exposed to the user.
//!
//! Port notes: the glyph itself is a shared [`GlyphRef`] (it is put into the layout's glyph runs in place of the font's
//! glyph); the run is referenced by its index in the label's `GlyphLayout`. FGlyphs are not pooled (they are fully
//! reinitialized by `set` on reuse in Java).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::font::{Glyph, GlyphRef};

pub struct FGlyph {
    /// The glyph data (`super`).
    pub glyph: GlyphRef,
    /// `GlyphRun` this glyph belongs to (index into the label's layout runs).
    pub run: Option<usize>,
    /// Internal index associated with this glyph. Internal use only. Defaults to -1.
    pub(crate) internal_index: i32,
    /// Color of this glyph. If set to null, the run's color will be used. Defaults to null.
    pub color: Option<Color>,
}

impl Default for FGlyph {
    fn default() -> Self {
        FGlyph { glyph: Rc::new(RefCell::new(Glyph::new())), run: None, internal_index: -1, color: None }
    }
}

impl FGlyph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, from: &Glyph) {
        {
            let mut g = self.glyph.borrow_mut();
            g.id = from.id;
            g.src_x = from.src_x;
            g.src_y = from.src_y;
            g.width = from.width;
            g.height = from.height;
            g.u = from.u;
            g.v = from.v;
            g.u2 = from.u2;
            g.v2 = from.v2;
            g.xoffset = from.xoffset;
            g.yoffset = from.yoffset;
            g.xadvance = from.xadvance;
            g.kerning = from.kerning.clone(); // Keep the same instance, there's no reason to deep clone it
            g.fixed_width = from.fixed_width;
        }

        self.run = None;
        self.internal_index = -1;
        self.color = None;
    }

    pub fn reset(&mut self) {
        *self.glyph.borrow_mut() = Glyph::new();

        self.run = None;
        self.internal_index = -1;
        self.color = None;
    }
}
