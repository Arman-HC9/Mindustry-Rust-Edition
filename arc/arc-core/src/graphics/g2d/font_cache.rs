// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/FontCache.java

//! Caches glyph geometry for a Font, providing a fast way to render static text. This saves needing to compute the glyph
//! geometry each frame.
//! @author Nathan Sweet
//! @author davebaol
//! @author Alexander Dorokhov
//!
//! Port notes: the cache belongs to a `Font` (it is created by the font and refers back to it through a `Weak`). Added layouts
//! are stored by value (Java stores references; only `tint` reads them back). `glyphCount` is never reset by `clear()`, as in
//! Java. A null page array is an empty `Vec`.

use std::rc::{Rc, Weak};

use super::draw::Draw;
use super::font::{Font, GlyphRef};
use super::glyph_layout::GlyphLayout;
use crate::graphics::color::{whiteFloatBits, Color};
use crate::math::mathf;
use crate::rt::fdlibm;
use crate::rt::java::math_round_f;
use crate::struct_::int_seq::IntSeq;
use crate::struct_::seq::Seq;
use crate::util::align::Align;

pub struct FontCache {
    font: Weak<Font>,
    layouts: Seq<GlyphLayout>,
    color: Color,
    integer: bool,
    glyph_count: i32,
    x: f32,
    y: f32,
    current_tint: f32,
    /// Vertex data per page.
    page_vertices: Vec<Vec<f32>>,
    /// Number of vertex data entries per page.
    idx: Vec<i32>,
    /// For each page, an array with a value for each glyph from that page, where the value is the index of the character in the
    /// full text being cached.
    page_glyph_indices: Option<Vec<IntSeq>>,
    /// Used internally to ensure a correct capacity for multi-page font vertex data.
    temp_glyph_count: Vec<i32>,
}

impl FontCache {
    /// `FontCache(Font font)`
    pub fn new(font: &Rc<Font>) -> Self {
        Self::new_integer(font, font.uses_integer_positions())
    }

    /// @param integer If true, rendering positions will be at integer values to avoid filtering artifacts.
    pub fn new_integer(font: &Rc<Font>, integer: bool) -> Self {
        let page_count = font.regions.borrow().size();
        Self::with_pages(Rc::downgrade(font), integer, page_count)
    }

    /// The constructor body, with the font's page count (used while the font itself is being built).
    pub(crate) fn with_pages(font: Weak<Font>, integer: bool, page_count: i32) -> Self {
        if page_count == 0 {
            panic!("IllegalArgumentException: The specified font must contain at least one texture page.");
        }
        let n = page_count as usize;
        FontCache {
            font,
            layouts: Seq::new(),
            color: Color::rgbaf(1.0, 1.0, 1.0, 1.0),
            integer,
            glyph_count: 0,
            x: 0.0,
            y: 0.0,
            current_tint: 0.0,
            page_vertices: vec![Vec::new(); n],
            idx: vec![0; n],
            // Contains the indices of the glyph in the cache as they are added.
            page_glyph_indices: if n > 1 { Some((0..n).map(|_| IntSeq::new()).collect()) } else { None },
            temp_glyph_count: vec![0; n],
        }
    }

    fn font(&self) -> Rc<Font> {
        self.font.upgrade().unwrap_or_else(|| panic!("NullPointerException: the font of this cache was dropped"))
    }

    /// Sets the position of the text, relative to the position when the cached text was created.
    /// @param x The x coordinate
    /// @param y The y coordinate
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.translate(x - self.x, y - self.y);
    }

    /// Sets the position of the text, relative to its current position.
    /// @param xAmount The amount in x to move the text
    /// @param yAmount The amount in y to move the text
    pub fn translate(&mut self, mut x_amount: f32, mut y_amount: f32) {
        if x_amount == 0.0 && y_amount == 0.0 {
            return;
        }
        if self.integer {
            x_amount = math_round_f(x_amount) as f32;
            y_amount = math_round_f(y_amount) as f32;
        }
        self.x += x_amount;
        self.y += y_amount;

        for (i, vertices) in self.page_vertices.iter_mut().enumerate() {
            let mut ii = 0;
            while ii < self.idx[i] as usize {
                vertices[ii] += x_amount;
                vertices[ii + 1] += y_amount;
                ii += 6;
            }
        }
    }

    /// Rotates the cached vertices around an anchor point.
    pub fn set_rotation(&mut self, angle_deg: f32, anchor_x: f32, anchor_y: f32) {
        if angle_deg == 0.0 {
            return;
        }
        let rad = angle_deg * mathf::degreesToRadians;
        let cos = fdlibm::cos(rad as f64) as f32;
        let sin = fdlibm::sin(rad as f64) as f32;

        for (i, vertices) in self.page_vertices.iter_mut().enumerate() {
            let mut ii = 0;
            while ii < self.idx[i] as usize {
                let dx = vertices[ii] - anchor_x;
                let dy = vertices[ii + 1] - anchor_y;
                vertices[ii] = anchor_x + dx * cos - dy * sin;
                vertices[ii + 1] = anchor_y + dx * sin + dy * cos;
                ii += 6;
            }
        }
    }

    /// Tints all text currently in the cache. Does not affect subsequently added text.
    pub fn tint(&mut self, tint: &Color) {
        let new_tint = tint.to_float_bits();
        if self.current_tint == new_tint {
            return;
        }
        self.current_tint = new_tint;

        for c in self.temp_glyph_count.iter_mut() {
            *c = 0;
        }

        for layout in self.layouts.iter() {
            for run in layout.runs.iter() {
                let mut temp_color = run.color;
                let color_float = temp_color.mul(tint).to_float_bits();
                for glyph in run.glyphs.iter() {
                    let page = glyph.borrow().page as usize;
                    let offset = (self.temp_glyph_count[page] * 24 + 2) as usize;
                    self.temp_glyph_count[page] += 1;
                    let vertices = &mut self.page_vertices[page];
                    let mut v = 0;
                    while v < 24 {
                        vertices[offset + v] = color_float;
                        v += 6;
                    }
                }
            }
        }
    }

    /// Sets the alpha component of all text currently in the cache. Does not affect subsequently added text.
    pub fn set_alphas(&mut self, alpha: f32) {
        let alpha_bits = ((254.0 * alpha) as i32).wrapping_shl(24);
        let mut prev = 0.0f32;
        let mut new_color = 0.0f32;
        for (j, vertices) in self.page_vertices.iter_mut().enumerate() {
            let mut i = 2;
            let n = self.idx[j] as usize;
            while i < n {
                let c = vertices[i];
                if c == prev && i != 2 {
                    vertices[i] = new_color;
                } else {
                    prev = c;
                    let mut rgba = Color::float_to_int_color(c);
                    rgba = (rgba & 0x00FFFFFF) | alpha_bits;
                    new_color = Color::int_to_float_color(rgba);
                    vertices[i] = new_color;
                }
                i += 6;
            }
        }
    }

    /// Sets the color of all text currently in the cache. Does not affect subsequently added text.
    /// (Java: `setColors(float color)`)
    pub fn set_colors_packed(&mut self, color: f32) {
        for (j, vertices) in self.page_vertices.iter_mut().enumerate() {
            let mut i = 2;
            let n = self.idx[j] as usize;
            while i < n {
                vertices[i] = color;
                i += 6;
            }
        }
    }

    /// Sets the color of all text currently in the cache. Does not affect subsequently added text.
    pub fn set_colors(&mut self, tint: &Color) {
        self.set_colors_packed(tint.to_float_bits());
    }

    /// Sets the color of all text currently in the cache. Does not affect subsequently added text.
    pub fn set_colors_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) {
        let int_bits = ((255.0 * a) as i32).wrapping_shl(24) | ((255.0 * b) as i32) << 16 | ((255.0 * g) as i32) << 8 | ((255.0 * r) as i32);
        self.set_colors_packed(Color::int_to_float_color(int_bits));
    }

    /// Sets the color of the specified characters. This may only be called after `setText(CharSequence, float, float)` and
    /// is reset every time setText is called.
    pub fn set_colors_range(&mut self, tint: &Color, start: i32, end: i32) {
        self.set_colors_packed_range(tint.to_float_bits(), start, end);
    }

    /// Sets the color of the specified characters. This may only be called after `setText(CharSequence, float, float)` and
    /// is reset every time setText is called.
    pub fn set_colors_packed_range(&mut self, color: f32, start: i32, end: i32) {
        if self.page_vertices.len() == 1 {
            // One page.
            let vertices = &mut self.page_vertices[0];
            let mut i = (start * 24 + 2) as usize;
            let n = (end * 24) as usize;
            while i < n {
                vertices[i] = color;
                i += 6;
            }
            return;
        }

        let indices = self.page_glyph_indices.as_ref().unwrap();
        for (i, vertices) in self.page_vertices.iter_mut().enumerate() {
            let glyph_indices = &indices[i];
            // Loop through the indices and determine whether the glyph is inside begin/end.
            for j in 0..glyph_indices.size as usize {
                let glyph_index = glyph_indices.items[j];

                // Break early if the glyph is out of bounds.
                if glyph_index >= end {
                    break;
                }

                // If inside start and end, change its colour.
                if glyph_index >= start {
                    // && glyphIndex < end
                    let mut off = 0;
                    while off < 24 {
                        vertices[off + (j * 24 + 2)] = color;
                        off += 6;
                    }
                }
            }
        }
    }

    /// Returns the color used for subsequently added text. Modifying the color affects text subsequently added to the cache, but
    /// does not affect existing text currently in the cache.
    pub fn get_color(&self) -> &Color {
        &self.color
    }

    /// The live color (Java `getColor()` returns the instance).
    pub fn get_color_mut(&mut self) -> &mut Color {
        &mut self.color
    }

    /// A convenience method for setting the cache color. The color can also be set by modifying `getColor()`.
    pub fn set_color(&mut self, color: &Color) {
        self.color = *color;
    }

    /// A convenience method for setting the cache color. The color can also be set by modifying `getColor()`.
    pub fn set_color_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.color.set(r, g, b, a);
    }

    pub fn draw(&self) {
        let font = self.font();
        let regions = font.regions.borrow();
        for (j, vertices) in self.page_vertices.iter().enumerate() {
            if self.idx[j] > 0 {
                // ignore if this texture has no glyphs
                if let Some(t) = &regions.get(j as i32).texture {
                    Draw::vert(t, vertices, 0, self.idx[j]);
                }
            }
        }
    }

    /// `draw(int start, int end)`
    pub fn draw_range(&self, start: i32, end: i32) {
        let font = self.font();
        if self.page_vertices.len() == 1 {
            // 1 page.
            if let Some(t) = &font.get_region().texture {
                Draw::vert(t, &self.page_vertices[0][(start * 24) as usize..], 0, (end - start) * 24);
            }
            return;
        }

        // Determine vertex offset and count to render for each page. Some pages might not need to be rendered at all.
        let regions = font.regions.borrow();
        let indices = self.page_glyph_indices.as_ref().unwrap();
        for i in 0..self.page_vertices.len() {
            let mut offset = -1;
            let mut count = 0;

            // For each set of glyph indices, determine where to begin within the start/end bounds.
            let glyph_indices = &indices[i];
            for ii in 0..glyph_indices.size {
                let glyph_index = glyph_indices.get(ii);

                // Break early if the glyph is out of bounds.
                if glyph_index >= end {
                    break;
                }

                // Determine if this glyph is within bounds. Use the first match of that for the offset.
                if offset == -1 && glyph_index >= start {
                    offset = ii;
                }

                // Determine the vertex count by counting glyphs within bounds.
                if glyph_index >= start {
                    // && gInd < end
                    count += 1;
                }
            }

            // Page doesn't need to be rendered.
            if offset == -1 || count == 0 {
                continue;
            }

            // Render the page vertex data with the offset and count.
            if let Some(t) = &regions.get(i as i32).texture {
                Draw::vert(t, &self.page_vertices[i], offset * 24, count * 24);
            }
        }
    }

    /// `draw(float alphaModulation)`
    pub fn draw_alpha(&mut self, alpha_modulation: f32) {
        if alpha_modulation == 1.0 {
            self.draw();
            return;
        }
        let mut color = self.color;
        let old_alpha = color.a;
        color.a *= alpha_modulation;
        self.color = color;
        self.set_colors(&color);
        self.draw();
        color.a = old_alpha;
        self.color = color;
        self.set_colors(&color);
    }

    /// Removes all glyphs in the cache.
    pub fn clear(&mut self) {
        self.x = 0.0;
        self.y = 0.0;
        self.layouts.clear();
        for i in 0..self.idx.len() {
            if let Some(p) = &mut self.page_glyph_indices {
                p[i].clear();
            }
            self.idx[i] = 0;
        }
    }

    fn require_glyphs(&mut self, layout: &GlyphLayout) {
        if self.page_vertices.len() == 1 {
            // Simpler counting if we just have one page.
            let mut new_glyph_count = 0;
            for run in layout.runs.iter() {
                new_glyph_count += run.glyphs.size();
            }
            self.require_page_glyphs(0, new_glyph_count);
        } else {
            for c in self.temp_glyph_count.iter_mut() {
                *c = 0;
            }

            // Determine # of glyphs in each page.
            for run in layout.runs.iter() {
                for glyph in run.glyphs.iter() {
                    self.temp_glyph_count[glyph.borrow().page as usize] += 1;
                }
            }
            // Require that many for each page.
            for i in 0..self.temp_glyph_count.len() {
                self.require_page_glyphs(i, self.temp_glyph_count[i]);
            }
        }
    }

    fn require_page_glyphs(&mut self, page: usize, glyph_count: i32) {
        if let Some(p) = &mut self.page_glyph_indices {
            let len = p[page].items.len() as i32;
            if glyph_count > len {
                p[page].ensure_capacity(glyph_count - len);
            }
        }

        let vertex_count = (self.idx[page] + glyph_count * 24) as usize;
        let vertices = &mut self.page_vertices[page];
        if vertices.is_empty() {
            *vertices = vec![0.0; vertex_count];
        } else if vertices.len() < vertex_count {
            let mut new_vertices = vec![0.0; vertex_count];
            let n = self.idx[page] as usize;
            new_vertices[..n].copy_from_slice(&vertices[..n]);
            *vertices = new_vertices;
        }
    }

    fn add_to_cache(&mut self, layout: &GlyphLayout, x: f32, y: f32) {
        let font = self.font();
        // Check if the number of font pages has changed.
        let page_count = font.regions.borrow().size() as usize;
        if self.page_vertices.len() < page_count {
            self.page_vertices.resize(page_count, Vec::new());
            self.idx.resize(page_count, 0);
            let indices = self.page_glyph_indices.get_or_insert_with(Vec::new);
            while indices.len() < page_count {
                indices.push(IntSeq::new());
            }
            self.temp_glyph_count = vec![0; page_count];
        }

        self.layouts.add(layout.clone());
        self.require_glyphs(layout);
        let (scale_x, scale_y) = {
            let d = font.data.borrow();
            (d.scale_x, d.scale_y)
        };
        for run in layout.runs.iter() {
            let color = run.color.to_float_bits();
            let mut gx = x + run.x;
            let gy = y + run.y;
            for (ii, glyph) in run.glyphs.iter().enumerate() {
                gx += run.x_advances.get(ii as i32);
                self.add_glyph(glyph, gx, gy, color, scale_x, scale_y);
            }
        }

        self.current_tint = whiteFloatBits(); // Cached glyphs have changed, reset the current tint.
    }

    fn add_glyph(&mut self, glyph: &GlyphRef, mut x: f32, mut y: f32, color: f32, scale_x: f32, scale_y: f32) {
        let glyph = glyph.borrow();
        x += glyph.xoffset as f32 * scale_x;
        y += glyph.yoffset as f32 * scale_y;
        let mut width = glyph.width as f32 * scale_x;
        let mut height = glyph.height as f32 * scale_y;
        let (u, u2, v, v2) = (glyph.u, glyph.u2, glyph.v, glyph.v2);

        if self.integer {
            x = math_round_f(x) as f32;
            y = math_round_f(y) as f32;
            width = math_round_f(width) as f32;
            height = math_round_f(height) as f32;
        }
        let x2 = x + width;
        let y2 = y + height;

        let page = glyph.page as usize;
        let idx = self.idx[page] as usize;
        self.idx[page] += 24;

        if let Some(p) = &mut self.page_glyph_indices {
            p[page].add(self.glyph_count);
            self.glyph_count += 1;
        }

        let vertices = &mut self.page_vertices[page];
        vertices[idx] = x;
        vertices[idx + 1] = y;
        vertices[idx + 2] = color;
        vertices[idx + 3] = u;
        vertices[idx + 4] = v;
        //mix color = 0
        vertices[idx + 6] = x;
        vertices[idx + 7] = y2;
        vertices[idx + 8] = color;
        vertices[idx + 9] = u;
        vertices[idx + 10] = v2;
        //mix color = 0
        vertices[idx + 12] = x2;
        vertices[idx + 13] = y2;
        vertices[idx + 14] = color;
        vertices[idx + 15] = u2;
        vertices[idx + 16] = v2;
        //mix color = 0
        vertices[idx + 18] = x2;
        vertices[idx + 19] = y;
        vertices[idx + 20] = color;
        vertices[idx + 21] = u2;
        vertices[idx + 22] = v;
        //mix color = 0
    }

    /// Clears any cached glyphs and adds glyphs for the specified text.
    /// @see #addText(CharSequence, float, float, int, int, float, int, boolean, String)
    pub fn set_text(&mut self, s: &str, x: f32, y: f32) -> GlyphLayout {
        self.clear();
        let u: Vec<u16> = s.encode_utf16().collect();
        self.add_text_full(&u, x, y, 0, u.len() as i32, 0.0, Align::left, false, None)
    }

    /// Clears any cached glyphs and adds glyphs for the specified text.
    /// @see #addText(CharSequence, float, float, int, int, float, int, boolean, String)
    pub fn set_text_wrap(&mut self, s: &str, x: f32, y: f32, target_width: f32, halign: i32, wrap: bool) -> GlyphLayout {
        self.clear();
        let u: Vec<u16> = s.encode_utf16().collect();
        self.add_text_full(&u, x, y, 0, u.len() as i32, target_width, halign, wrap, None)
    }

    /// Clears any cached glyphs and adds glyphs for the specified text.
    /// @see #addText(CharSequence, float, float, int, int, float, int, boolean, String)
    #[allow(clippy::too_many_arguments)]
    pub fn set_text_full(
        &mut self,
        s: &[u16],
        x: f32,
        y: f32,
        start: i32,
        end: i32,
        target_width: f32,
        halign: i32,
        wrap: bool,
        truncate: Option<&[u16]>,
    ) -> GlyphLayout {
        self.clear();
        self.add_text_full(s, x, y, start, end, target_width, halign, wrap, truncate)
    }

    /// Clears any cached glyphs and adds the specified glyphs.
    /// @see #addText(CharSequence, float, float, int, int, float, int, boolean, String)
    pub fn set_text_layout(&mut self, layout: &GlyphLayout, x: f32, y: f32) {
        self.clear();
        self.add_layout(layout, x, y);
    }

    /// Adds glyphs for the specified text.
    /// @see #addText(CharSequence, float, float, int, int, float, int, boolean, String)
    pub fn add_text(&mut self, s: &str, x: f32, y: f32) -> GlyphLayout {
        let u: Vec<u16> = s.encode_utf16().collect();
        self.add_text_units(&u, x, y)
    }

    /// `addText(CharSequence str, float x, float y)`
    pub fn add_text_units(&mut self, s: &[u16], x: f32, y: f32) -> GlyphLayout {
        self.add_text_full(s, x, y, 0, s.len() as i32, 0.0, Align::left, false, None)
    }

    /// Adds glyphs for the specified text.
    /// @see #addText(CharSequence, float, float, int, int, float, int, boolean, String)
    pub fn add_text_wrap(&mut self, s: &str, x: f32, y: f32, target_width: f32, halign: i32, wrap: bool) -> GlyphLayout {
        let u: Vec<u16> = s.encode_utf16().collect();
        self.add_text_full(&u, x, y, 0, u.len() as i32, target_width, halign, wrap, None)
    }

    /// Adds glyphs for the the specified text.
    /// @param x The x position for the left most character.
    /// @param y The y position for the top of most capital letters in the font (the `FontData#capHeight cap height`).
    /// @param start The first character of the string to draw.
    /// @param end The last character of the string to draw (exclusive).
    /// @param targetWidth The width of the area the text will be drawn, for wrapping or truncation.
    /// @param halign Horizontal alignment of the text, see `Align`.
    /// @param wrap If true, the text will be wrapped within targetWidth.
    /// @param truncate If not null, the text will be truncated within targetWidth with this string appended. May be an empty
    /// string.
    /// @return The glyph layout for the cached string (the layout's height is the distance from y to the baseline).
    #[allow(clippy::too_many_arguments)]
    pub fn add_text_full(
        &mut self,
        s: &[u16],
        x: f32,
        y: f32,
        start: i32,
        end: i32,
        target_width: f32,
        halign: i32,
        wrap: bool,
        truncate: Option<&[u16]>,
    ) -> GlyphLayout {
        let font = self.font();
        let mut layout = GlyphLayout::new();
        let color = self.color;
        layout.set_text_units(&font, s, start, end, &color, target_width, halign, wrap, truncate);
        self.add_layout(&layout, x, y);
        layout
    }

    /// Adds the specified glyphs. (Java: `addText(GlyphLayout layout, float x, float y)`)
    pub fn add_layout(&mut self, layout: &GlyphLayout, x: f32, y: f32) {
        let ascent = self.font().data.borrow().ascent;
        self.add_to_cache(layout, x, y + ascent);
    }

    /// Returns the x position of the cached string, relative to the position when the string was cached.
    pub fn get_x(&self) -> f32 {
        self.x
    }

    /// Returns the y position of the cached string, relative to the position when the string was cached.
    pub fn get_y(&self) -> f32 {
        self.y
    }

    pub fn get_font(&self) -> Rc<Font> {
        self.font()
    }

    /// Specifies whether to use integer positions or not. Default is to use them so filtering doesn't kick in as badly.
    pub fn set_use_integer_positions(&mut self, use_: bool) {
        self.integer = use_;
    }

    /// @return whether this font uses integer positions for drawing.
    pub fn uses_integer_positions(&self) -> bool {
        self.integer
    }

    /// `getVertices()`
    pub fn get_vertices(&self) -> &[f32] {
        self.get_vertices_page(0)
    }

    /// `getVertices(int page)`
    pub fn get_vertices_page(&self, page: i32) -> &[f32] {
        &self.page_vertices[page as usize]
    }

    pub fn get_vertex_count(&self, page: i32) -> i32 {
        self.idx[page as usize]
    }

    pub fn get_layouts(&self) -> &Seq<GlyphLayout> {
        &self.layouts
    }
}
