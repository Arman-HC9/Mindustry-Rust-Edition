// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Font.java

//! Renders bitmap fonts. The font consists of 2 files: an image file or `TextureRegion` containing the glyphs and a file in
//! the AngleCode BMFont text format that describes where each glyph is on the image.
//!
//! Text is drawn using a `Batch`. Text can be cached in a `FontCache` for faster rendering of static text, which saves
//! needing to compute the location of each glyph each frame.
//!
//! The texture for a Font loaded from a file is managed. `dispose()` must be called to free the texture when no longer
//! needed. A Font loaded using a `TextureRegion` is managed if the region's texture is managed. Disposing the Font
//! disposes the region's texture, which may not be desirable if the texture is still being used elsewhere.
//!
//! The code was originally based on Matthias Mann's TWL BitmapFont class. Thanks for sharing, Matthias! :)
//! @author Nathan Sweet
//! @author Matthias Mann
//!
//! Port notes:
//! - Text is UTF-16 (`&[u16]`, Java `CharSequence`; indices are UTF-16 units); `&str` methods encode and delegate.
//! - A `Glyph` is shared and mutated through several references in Java (font pages, layouts, `setGlyphRegion`,
//!   `setFixedWidthGlyphs`): [`GlyphRef`] = `Rc<RefCell<Glyph>>`.
//! - `Font` is always handled as `Rc<Font>`: its `FontCache` points back to it (`Weak`). `data` is shared
//!   (`Rc<RefCell<FontData>>`, the FreeType generator keeps it too) and `regions` too (FreeType adds pages to it).
//! - `FontData` subclasses (FreeType's `FreeTypeFontData`) override `getGlyph`, `getGlyphs`, `setOverride` and `addFallback`
//!   through [`FontDataHooks`].

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::{Rc, Weak};

use super::font_cache::FontCache;
use super::glyph_layout::{GlyphLayout, GlyphRun};
use super::texture_region::TextureRegion;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::graphics::color::Color;
use crate::graphics::texture::Texture;
use crate::rt::java::{from_utf16, parse_int};
use crate::rt::throwable::try_catch;
use crate::struct_::seq::Seq;

const LOG2_PAGE_SIZE: usize = 9;
const PAGE_SIZE: usize = 1 << LOG2_PAGE_SIZE;
const PAGES: usize = 0x10000 / PAGE_SIZE;

/// A shared, mutable glyph (Java `Glyph` reference).
pub type GlyphRef = Rc<RefCell<Glyph>>;

/// Represents a single character in a font page.
#[derive(Clone, Debug, Default)]
pub struct Glyph {
    pub id: i32,
    pub src_x: i32,
    pub src_y: i32,
    pub width: i32,
    pub height: i32,
    pub u: f32,
    pub v: f32,
    pub u2: f32,
    pub v2: f32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub xadvance: i32,
    pub kerning: Option<Vec<Option<Box<[i8]>>>>,
    pub fixed_width: bool,
    /// The index to the texture page that holds this glyph.
    pub page: i32,
}

impl Glyph {
    pub fn new() -> Self {
        Self::default()
    }

    /// A new shared glyph.
    pub fn new_ref() -> GlyphRef {
        Rc::new(RefCell::new(Glyph::default()))
    }

    pub fn get_kerning(&self, ch: u16) -> i32 {
        if let Some(kerning) = &self.kerning {
            if let Some(page) = &kerning[(ch as usize) >> LOG2_PAGE_SIZE] {
                return page[(ch as usize) & (PAGE_SIZE - 1)] as i32;
            }
        }
        0
    }

    pub fn set_kerning(&mut self, ch: i32, value: i32) {
        let kerning = self.kerning.get_or_insert_with(|| vec![None; PAGES]);
        let page = kerning[(ch as u32 as usize) >> LOG2_PAGE_SIZE].get_or_insert_with(|| vec![0i8; PAGE_SIZE].into_boxed_slice());
        page[(ch as usize) & (PAGE_SIZE - 1)] = value as i8;
    }
}

impl fmt::Display for Glyph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&from_utf16(&[self.id as u16]))
    }
}

/// The overridable methods of `FontData` (Java subclasses, i.e. FreeType's generated fonts). The defaults are the
/// `FontData` implementations (`*_base`).
pub trait FontDataHooks {
    /// `getGlyph(char ch)`
    fn get_glyph(&self, data: &mut FontData, ch: u16) -> Option<GlyphRef> {
        data.get_glyph_base(ch)
    }

    /// `getGlyphs(GlyphRun run, CharSequence str, int start, int end, Glyph lastGlyph)`
    fn get_glyphs(&self, data: &mut FontData, run: &mut GlyphRun, s: &[u16], start: i32, end: i32, last_glyph: Option<GlyphRef>) {
        data.get_glyphs_base(run, s, start, end, last_glyph)
    }

    /// `setOverride(FontData override)`
    fn set_override(&self, _data: &mut FontData, _override: Rc<RefCell<FontData>>) {}

    /// `addFallback(FontData data)`
    fn add_fallback(&self, _data: &mut FontData, _fallback: Rc<RefCell<FontData>>) {}
}

/// Backing data for a `Font`.
pub struct FontData {
    /// The glyphs, indexed by page then char.
    pub glyphs: Vec<Option<Vec<Option<GlyphRef>>>>,
    /// An array of the image paths, for multiple texture pages.
    pub image_paths: Option<Vec<String>>,
    pub font_file: Option<Fi>,
    pub flipped: bool,
    pub pad_top: f32,
    pub pad_right: f32,
    pub pad_bottom: f32,
    pub pad_left: f32,
    /// The distance from one line of text to the next. To set this value, use `setLineHeight(float)`.
    pub line_height: f32,
    /// The distance from the top of most uppercase characters to the baseline. Since the drawing position is the cap height of
    /// the first line, the cap height can be used to get the location of the baseline.
    pub cap_height: f32,
    /// The distance from the cap height to the top of the tallest glyph.
    pub ascent: f32,
    /// The distance from the bottom of the glyph that extends the lowest to the baseline. This number is negative.
    pub descent: f32,
    /// The distance to move down when \n is encountered.
    pub down: f32,
    /// Multiplier for the line height of blank lines. down * blankLineHeight is used as the distance to move down for a blank
    /// line.
    pub blank_line_scale: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub markup_enabled: bool,
    /// The amount to add to the glyph X position when drawing a cursor between glyphs. This field is not set by the BMFont
    /// file, it needs to be set manually depending on how the glyphs are rendered on the backing textures.
    pub cursor_x: f32,
    /// The glyph to display for characters not in the font. May be null.
    pub missing_glyph: Option<GlyphRef>,
    /// The width of the space character.
    pub space_xadvance: f32,
    /// The x-height, which is the distance from the top of most lowercase characters to the baseline.
    pub x_height: f32,
    /// Additional characters besides whitespace where text is wrapped. Eg, a hypen (-).
    pub break_chars: Option<Vec<u16>>,
    pub x_chars: Vec<u16>,
    pub cap_chars: Vec<u16>,
    /// The subclass behavior, if any (see [`FontDataHooks`]).
    pub hooks: Option<Rc<dyn FontDataHooks>>,
}

impl Default for FontData {
    /// Creates an empty FontData for configuring a Font manually.
    fn default() -> Self {
        FontData {
            glyphs: vec![None; PAGES],
            image_paths: None,
            font_file: None,
            flipped: false,
            pad_top: 0.0,
            pad_right: 0.0,
            pad_bottom: 0.0,
            pad_left: 0.0,
            line_height: 0.0,
            cap_height: 1.0,
            ascent: 0.0,
            descent: 0.0,
            down: 0.0,
            blank_line_scale: 1.0,
            scale_x: 1.0,
            scale_y: 1.0,
            markup_enabled: false,
            cursor_x: 0.0,
            missing_glyph: None,
            space_xadvance: 0.0,
            x_height: 1.0,
            break_chars: None,
            x_chars: "xeaonsrcumvwz\u{F15C}".encode_utf16().collect(),
            cap_chars: "MNBDCEFKAGHIJLOPQRSTUVWXYZ".encode_utf16().collect(),
            hooks: None,
        }
    }
}

/// `line.split(sep, limit)` for a single-character separator (Java keeps empty strings when limit > 0).
fn split_limit(s: &str, sep: char, limit: usize) -> Vec<&str> {
    s.splitn(limit, sep).collect()
}

/// `new StringTokenizer(line, " =")`
fn tokens(line: &str) -> std::collections::VecDeque<&str> {
    line.split([' ', '=']).filter(|t| !t.is_empty()).collect()
}

/// `Integer.parseInt` with the Java exception as a panic (caught by `load`).
fn int(s: &str) -> i32 {
    parse_int(s, 10).unwrap_or_else(|e| panic!("{e}"))
}

/// Java `Pattern.compile(".*id=(\\d+)").matcher(line).find()` (greedy: the last match), group 1.
fn match_id(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    let mut p = line.len();
    while p > 0 {
        p -= 1;
        if line[p..].starts_with("id=") {
            let digits = b[p + 3..].iter().take_while(|c| c.is_ascii_digit()).count();
            if digits > 0 {
                return Some(&line[p + 3..p + 3 + digits]);
            }
        }
    }
    None
}

/// Java `Pattern.compile(".*file=\"?([^\"]+)\"?").matcher(line).find()` (greedy: the last match), group 1.
fn match_file(line: &str) -> Option<&str> {
    let mut p = line.len();
    while p > 0 {
        p -= 1;
        if !line.is_char_boundary(p) || !line[p..].starts_with("file=") {
            continue;
        }
        let rest = &line[p + 5..];
        // "? greedy: try with the quote first, then without
        let candidates: &[usize] = if rest.starts_with('"') { &[1, 0] } else { &[0] };
        for &skip in candidates {
            let body = &rest[skip..];
            let len = body.find('"').unwrap_or(body.len());
            if len > 0 {
                return Some(&body[..len]);
            }
        }
    }
    None
}

impl FontData {
    pub fn new() -> Self {
        Self::default()
    }

    /// `FontData(Fi fontFile, boolean flip)`
    pub fn new_file(font_file: &Fi, flip: bool) -> Self {
        let mut d = FontData { font_file: Some(font_file.clone()), flipped: flip, ..FontData::default() };
        d.load(font_file, flip);
        d
    }

    /// Shared font data (the `font.data` of a `Font`).
    pub fn into_ref(self) -> Rc<RefCell<FontData>> {
        Rc::new(RefCell::new(self))
    }

    /// `setOverride(FontData override)`: not implemented for non-freetype fonts.
    pub fn set_override(&mut self, override_: Rc<RefCell<FontData>>) {
        if let Some(h) = self.hooks.clone() {
            h.set_override(self, override_);
        }
    }

    /// `addFallback(FontData data)`: not implemented for non-freetype fonts.
    pub fn add_fallback(&mut self, data: Rc<RefCell<FontData>>) {
        if let Some(h) = self.hooks.clone() {
            h.add_fallback(self, data);
        }
    }

    pub fn load(&mut self, font_file: &Fi, flip: bool) {
        if self.image_paths.is_some() {
            panic!("IllegalStateException: Already loaded.");
        }
        let r = try_catch(|| self.load_lines(font_file, flip));
        if r.is_err() {
            panic!("ArcRuntimeException: Error loading font file: {font_file}");
        }
    }

    fn load_lines(&mut self, font_file: &Fi, flip: bool) {
        let text = font_file.read_string();
        // BufferedReader.readLine: \n, \r or \r\n
        let mut lines: std::collections::VecDeque<&str> = std::collections::VecDeque::new();
        {
            let mut rest = text.as_str();
            while !rest.is_empty() {
                match rest.find(['\n', '\r']) {
                    None => {
                        lines.push_back(rest);
                        rest = "";
                    }
                    Some(i) => {
                        lines.push_back(&rest[..i]);
                        let skip = if rest[i..].starts_with("\r\n") { 2 } else { 1 };
                        rest = &rest[i + skip..];
                    }
                }
            }
        }

        let line = lines.pop_front().unwrap_or_else(|| panic!("ArcRuntimeException: File is empty.")); // info
        // Java: line.substring(line.indexOf("padding=") + 8) (indexOf is -1 when absent)
        let start = line.find("padding=").map_or(7, |i| i + 8);
        let line = line.get(start..).unwrap_or_else(|| panic!("StringIndexOutOfBoundsException: begin {start}, length {}", line.len()));
        let sp = line.find(' ').unwrap_or_else(|| panic!("StringIndexOutOfBoundsException"));
        let padding = split_limit(&line[..sp], ',', 4);
        if padding.len() != 4 {
            panic!("ArcRuntimeException: Invalid padding.");
        }
        self.pad_top = int(padding[0]) as f32;
        self.pad_right = int(padding[1]) as f32;
        self.pad_bottom = int(padding[2]) as f32;
        self.pad_left = int(padding[3]) as f32;
        let pad_y = self.pad_top + self.pad_bottom;

        let line = lines.pop_front().unwrap_or_else(|| panic!("ArcRuntimeException: Missing common header."));
        let common = split_limit(line, ' ', 7); // At most we want the 6th element; i.e. "page=N"

        // At least lineHeight and base are required.
        if common.len() < 3 {
            panic!("ArcRuntimeException: Invalid common header.");
        }

        if !common[1].starts_with("lineHeight=") {
            panic!("ArcRuntimeException: Missing: lineHeight");
        }
        self.line_height = int(&common[1][11..]) as f32;

        if !common[2].starts_with("base=") {
            panic!("ArcRuntimeException: Missing: base");
        }
        let base_line = int(&common[2][5..]) as f32;

        let mut page_count = 1;
        if common.len() >= 6 && common[5].starts_with("pages=") {
            if let Ok(v) = parse_int(&common[5][6..], 10) {
                page_count = v.max(1);
            } // Use one page.
        }

        let mut image_paths = vec![String::new(); page_count as usize];

        // Read each page definition.
        for (p, path) in image_paths.iter_mut().enumerate() {
            // Read each "page" info line.
            let line = lines.pop_front().unwrap_or_else(|| panic!("ArcRuntimeException: Missing additional page definitions."));

            // Expect ID to mean "index".
            if let Some(id) = match_id(line) {
                match parse_int(id, 10) {
                    Ok(page_id) => {
                        if page_id != p as i32 {
                            panic!("ArcRuntimeException: Page IDs must be indices starting at 0: {id}");
                        }
                    }
                    Err(_) => panic!("ArcRuntimeException: Invalid page id: {id}"),
                }
            }

            let file_name = match_file(line).unwrap_or_else(|| panic!("ArcRuntimeException: Missing: file"));

            *path = font_file.parent().child(file_name).path().replace('\\', "/");
        }
        self.image_paths = Some(image_paths);
        self.descent = 0.0;

        // EOF ends the loop
        while let Some(line) = lines.pop_front() {
            if line.starts_with("kernings ") {
                break; // Starting kernings block.
            }
            if !line.starts_with("char ") {
                continue;
            }

            let glyph = Glyph::new_ref();

            let mut t = tokens(line);
            t.pop_front();
            t.pop_front();
            let ch = int(t.pop_front().unwrap());
            if ch <= 0 {
                self.missing_glyph = Some(glyph.clone());
            } else if ch <= 0xFFFF {
                self.set_glyph(ch, glyph.clone());
            } else {
                continue;
            }
            let mut g = glyph.borrow_mut();
            g.id = ch;
            t.pop_front();
            g.src_x = int(t.pop_front().unwrap());
            t.pop_front();
            g.src_y = int(t.pop_front().unwrap());
            t.pop_front();
            g.width = int(t.pop_front().unwrap());
            t.pop_front();
            g.height = int(t.pop_front().unwrap());
            t.pop_front();
            g.xoffset = int(t.pop_front().unwrap());
            t.pop_front();
            if flip {
                g.yoffset = int(t.pop_front().unwrap());
            } else {
                g.yoffset = -(g.height + int(t.pop_front().unwrap()));
            }
            t.pop_front();
            g.xadvance = int(t.pop_front().unwrap());

            // Check for page safely, it could be omitted or invalid.
            t.pop_front();
            if let Some(p) = t.pop_front() {
                if let Ok(p) = parse_int(p, 10) {
                    g.page = p;
                }
            }

            if g.width > 0 && g.height > 0 {
                self.descent = (base_line + g.yoffset as f32).min(self.descent);
            }
        }
        self.descent += self.pad_bottom;

        while let Some(line) = lines.pop_front() {
            if !line.starts_with("kerning ") {
                break;
            }

            let mut t = tokens(line);
            t.pop_front();
            t.pop_front();
            let first = int(t.pop_front().unwrap());
            t.pop_front();
            let second = int(t.pop_front().unwrap());
            if !(0..=0xFFFF).contains(&first) || !(0..=0xFFFF).contains(&second) {
                continue;
            }
            let glyph = self.get_glyph(first as u16);
            t.pop_front();
            let amount = int(t.pop_front().unwrap());
            if let Some(glyph) = glyph {
                // Kernings may exist for glyph pairs not contained in the font.
                glyph.borrow_mut().set_kerning(second, amount);
            }
        }

        let space_glyph = match self.get_glyph(b' ' as u16) {
            Some(g) => g,
            None => {
                let space_glyph = Glyph::new_ref();
                space_glyph.borrow_mut().id = b' ' as i32;
                let xadvance_glyph = match self.get_glyph(b'l' as u16) {
                    Some(g) => g,
                    None => self.get_first_glyph(),
                };
                let xa = xadvance_glyph.borrow().xadvance;
                space_glyph.borrow_mut().xadvance = xa;
                self.set_glyph(b' ' as i32, space_glyph.clone());
                space_glyph
            }
        };
        {
            let mut sg = space_glyph.borrow_mut();
            if sg.width == 0 {
                sg.width = (self.pad_left + sg.xadvance as f32 + self.pad_right) as i32;
                sg.xoffset = (-self.pad_left) as i32;
            }
            self.space_xadvance = sg.xadvance as f32;
        }

        let mut x_glyph = None;
        for &x_char in &self.x_chars.clone() {
            x_glyph = self.get_glyph(x_char);
            if x_glyph.is_some() {
                break;
            }
        }
        let x_glyph = x_glyph.unwrap_or_else(|| self.get_first_glyph());
        self.x_height = x_glyph.borrow().height as f32 - pad_y;

        let mut cap_glyph = None;
        for &cap_char in &self.cap_chars.clone() {
            cap_glyph = self.get_glyph(cap_char);
            if cap_glyph.is_some() {
                break;
            }
        }
        match cap_glyph {
            None => {
                for page in self.glyphs.iter().flatten() {
                    for glyph in page.iter().flatten() {
                        let g = glyph.borrow();
                        if g.height == 0 || g.width == 0 {
                            continue;
                        }
                        self.cap_height = self.cap_height.max(g.height as f32);
                    }
                }
            }
            Some(g) => self.cap_height = g.borrow().height as f32,
        }
        self.cap_height -= pad_y;

        self.ascent = base_line - self.cap_height;
        self.down = -self.line_height;
        if flip {
            self.ascent = -self.ascent;
            self.down = -self.down;
        }
    }

    pub fn set_glyph_region(&self, glyph: &GlyphRef, region: &TextureRegion) {
        let texture = region.texture.as_ref().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        let inv_tex_width = 1.0 / texture.width() as f32;
        let inv_tex_height = 1.0 / texture.height() as f32;

        let mut offset_x = 0.0;
        let mut offset_y = 0.0;
        let u = region.u;
        let v = region.v;
        let region_width = region.width as f32;
        let region_height = region.height as f32;
        if let Some(atlas_region) = &region.atlas {
            // Compensate for whitespace stripped from left and top edges.
            offset_x = atlas_region.offset_x.get();
            offset_y = (atlas_region.original_height - atlas_region.packed_height) as f32 - atlas_region.offset_y.get();
        }

        let mut g = glyph.borrow_mut();
        let mut x = g.src_x as f32;
        let mut x2 = (g.src_x + g.width) as f32;
        let mut y = g.src_y as f32;
        let mut y2 = (g.src_y + g.height) as f32;

        // Shift glyph for left and top edge stripped whitespace. Clip glyph for right and bottom edge stripped whitespace.
        // Note if the font region has padding, whitespace stripping must not be used.
        if offset_x > 0.0 {
            x -= offset_x;
            if x < 0.0 {
                g.width = (g.width as f32 + x) as i32;
                g.xoffset = (g.xoffset as f32 - x) as i32;
                x = 0.0;
            }
            x2 -= offset_x;
            if x2 > region_width {
                g.width = (g.width as f32 - (x2 - region_width)) as i32;
                x2 = region_width;
            }
        }
        if offset_y > 0.0 {
            y -= offset_y;
            if y < 0.0 {
                g.height = (g.height as f32 + y) as i32;
                if g.height < 0 {
                    g.height = 0;
                }
                y = 0.0;
            }
            y2 -= offset_y;
            if y2 > region_height {
                let amount = y2 - region_height;
                g.height = (g.height as f32 - amount) as i32;
                g.yoffset = (g.yoffset as f32 + amount) as i32;
                y2 = region_height;
            }
        }

        g.u = u + x * inv_tex_width;
        g.u2 = u + x2 * inv_tex_width;
        if self.flipped {
            g.v = v + y * inv_tex_height;
            g.v2 = v + y2 * inv_tex_height;
        } else {
            g.v2 = v + y * inv_tex_height;
            g.v = v + y2 * inv_tex_height;
        }
    }

    /// Sets the line height, which is the distance from one line of text to the next.
    pub fn set_line_height(&mut self, height: f32) {
        self.line_height = height * self.scale_y;
        self.down = if self.flipped { self.line_height } else { -self.line_height };
    }

    pub fn set_glyph(&mut self, ch: i32, glyph: GlyphRef) {
        let page = self.glyphs[ch as usize / PAGE_SIZE].get_or_insert_with(|| vec![None; PAGE_SIZE]);
        page[(ch as usize) & (PAGE_SIZE - 1)] = Some(glyph);
    }

    pub fn get_first_glyph(&self) -> GlyphRef {
        for page in self.glyphs.iter().flatten() {
            for glyph in page.iter().flatten() {
                let g = glyph.borrow();
                if g.height == 0 || g.width == 0 {
                    continue;
                }
                return glyph.clone();
            }
        }
        panic!("ArcRuntimeException: No glyphs found.");
    }

    /// Returns true if the font has the glyph, or if the font has a `missingGlyph`.
    pub fn has_glyph(&mut self, ch: u16) -> bool {
        if self.missing_glyph.is_some() {
            return true;
        }
        self.get_glyph(ch).is_some()
    }

    /// Returns the glyph for the specified character, or null if no such glyph exists. Note that
    /// `getGlyphs(GlyphRun, CharSequence, int, int, Glyph)` should be be used to shape a string of characters into a list
    /// of glyphs.
    pub fn get_glyph(&mut self, ch: u16) -> Option<GlyphRef> {
        match self.hooks.clone() {
            Some(h) => h.get_glyph(self, ch),
            None => self.get_glyph_base(ch),
        }
    }

    /// `FontData.getGlyph` (the `super` implementation).
    pub fn get_glyph_base(&self, ch: u16) -> Option<GlyphRef> {
        self.glyphs[ch as usize / PAGE_SIZE].as_ref().and_then(|page| page[(ch as usize) & (PAGE_SIZE - 1)].clone())
    }

    /// Using the specified string, populates the glyphs and positions of the specified glyph run.
    /// @param str Characters to convert to glyphs. Will not contain newline or color tags. May contain "[[" for an escaped left
    /// square bracket.
    /// @param lastGlyph The glyph immediately before this run, or null if this is run is the first on a line of text.
    pub fn get_glyphs(&mut self, run: &mut GlyphRun, s: &[u16], start: i32, end: i32, last_glyph: Option<GlyphRef>) {
        match self.hooks.clone() {
            Some(h) => h.get_glyphs(self, run, s, start, end, last_glyph),
            None => self.get_glyphs_base(run, s, start, end, last_glyph),
        }
    }

    /// `FontData.getGlyphs` (the `super` implementation).
    pub fn get_glyphs_base(&mut self, run: &mut GlyphRun, s: &[u16], mut start: i32, end: i32, mut last_glyph: Option<GlyphRef>) {
        let markup_enabled = self.markup_enabled;
        let scale_x = self.scale_x;
        let missing_glyph = self.missing_glyph.clone();

        // Guess at number of glyphs needed.
        run.glyphs.ensure_capacity(end - start);
        run.x_advances.ensure_capacity(end - start + 1);

        while start < end {
            let ch = s[start as usize];
            start += 1;
            let glyph = match self.get_glyph(ch) {
                Some(g) => g,
                None => match &missing_glyph {
                    None => continue,
                    Some(m) => m.clone(),
                },
            };
            run.glyphs.add(glyph.clone());

            {
                let g = glyph.borrow();
                match &last_glyph {
                    // First glyph on line, adjust the position so it isn't drawn left of 0.
                    None => run.x_advances.add(if g.fixed_width { 0.0 } else { -g.xoffset as f32 * scale_x - self.pad_left }),
                    Some(last) => {
                        let l = last.borrow();
                        run.x_advances.add((l.xadvance + l.get_kerning(ch)) as f32 * scale_x);
                    }
                }
            }
            last_glyph = Some(glyph);

            // "[[" is an escaped left square bracket, skip second character.
            if markup_enabled && ch == b'[' as u16 && start < end && s[start as usize] == b'[' as u16 {
                start += 1;
            }
        }
        if let Some(last) = last_glyph {
            let l = last.borrow();
            let last_glyph_width =
                if l.fixed_width { l.xadvance as f32 * scale_x } else { (l.width + l.xoffset) as f32 * scale_x - self.pad_right };
            run.x_advances.add(last_glyph_width);
        }
    }

    /// Returns the first valid glyph index to use to wrap to the next line, starting at the specified start index and
    /// (typically) moving toward the beginning of the glyphs array.
    pub fn get_wrap_index(&self, glyphs: &Seq<GlyphRef>, start: i32) -> i32 {
        let id = |i: i32| glyphs.get(i).borrow().id as u16;
        let mut i = start - 1;
        if self.is_whitespace(id(i)) {
            return i;
        }
        while i > 0 {
            if !self.is_whitespace(id(i)) {
                break;
            }
            i -= 1;
        }
        while i > 0 {
            let ch = id(i);
            if self.is_whitespace(ch) || self.is_break_char(ch) {
                return i + 1;
            }
            i -= 1;
        }
        0
    }

    pub fn is_break_char(&self, c: u16) -> bool {
        match &self.break_chars {
            None => false,
            Some(chars) => chars.contains(&c),
        }
    }

    pub fn is_whitespace(&self, c: u16) -> bool {
        matches!(c, 0x0A | 0x0D | 0x09 | 0x20)
    }

    /// Returns the image path for the texture page at the given index (the "id" in the BMFont file).
    pub fn get_image_path(&self, index: i32) -> &str {
        &self.image_paths.as_ref().unwrap_or_else(|| panic!("NullPointerException: imagePaths is null"))[index as usize]
    }

    pub fn get_image_paths(&self) -> Option<&[String]> {
        self.image_paths.as_deref()
    }

    pub fn get_font_file(&self) -> Option<&Fi> {
        self.font_file.as_ref()
    }

    /// Scales the font by the specified amounts on both axes
    ///
    /// Note that smoother scaling can be achieved if the texture backing the Font is using `TextureFilter#Linear`.
    /// @throws IllegalArgumentException if scaleX or scaleY is zero.
    pub fn set_scale_xy(&mut self, scale_x: f32, scale_y: f32) {
        if scale_x == 0.0 {
            panic!("IllegalArgumentException: scaleX cannot be 0.");
        }
        if scale_y == 0.0 {
            panic!("IllegalArgumentException: scaleY cannot be 0.");
        }
        let x = scale_x / self.scale_x;
        let y = scale_y / self.scale_y;
        self.line_height *= y;
        self.space_xadvance *= x;
        self.x_height *= y;
        self.cap_height *= y;
        self.ascent *= y;
        self.descent *= y;
        self.down *= y;
        self.pad_left *= x;
        self.pad_right *= x;
        self.pad_top *= y;
        self.pad_bottom *= y;
        self.scale_x = scale_x;
        self.scale_y = scale_y;
    }

    /// Scales the font by the specified amount in both directions.
    /// @throws IllegalArgumentException if scaleX or scaleY is zero.
    pub fn set_scale(&mut self, scale_xy: f32) {
        self.set_scale_xy(scale_xy, scale_xy);
    }

    /// Sets the font's scale relative to the current scale.
    /// @throws IllegalArgumentException if the resulting scale is zero.
    pub fn scale(&mut self, amount: f32) {
        self.set_scale_xy(self.scale_x + amount, self.scale_y + amount);
    }
}

pub struct Font {
    pub data: Rc<RefCell<FontData>>,
    cache: RefCell<FontCache>,
    pub regions: Rc<RefCell<Seq<TextureRegion>>>,
    integer: Cell<bool>,
    flipped: bool,
    owns_texture: Cell<bool>,
}

impl Font {
    /// Creates a Font with the glyphs relative to the specified region. If the region is null, the glyph textures are loaded
    /// from the image file given in the font file. The `dispose()` method will not dispose the region's texture in this
    /// case!
    ///
    /// The font data is not flipped.
    /// @param fontFile the font definition file
    /// @param region The texture region containing the glyphs. The glyphs must be relative to the lower left corner (ie, the region
    /// should not be flipped). If the region is null the glyph images are loaded from the image path in the font file.
    pub fn new_file_region(font_file: &Fi, region: Option<TextureRegion>) -> Rc<Font> {
        Self::new_file_region_flip(font_file, region, false)
    }

    /// Creates a Font with the glyphs relative to the specified region. If the region is null, the glyph textures are loaded
    /// from the image file given in the font file. The `dispose()` method will not dispose the region's texture in this
    /// case!
    /// @param region The texture region containing the glyphs. The glyphs must be relative to the lower left corner (ie, the region
    /// should not be flipped). If the region is null the glyph images are loaded from the image path in the font file.
    /// @param flip If true, the glyphs will be flipped for use with a perspective where 0,0 is the upper left corner.
    pub fn new_file_region_flip(font_file: &Fi, region: Option<TextureRegion>, flip: bool) -> Rc<Font> {
        Self::new_data_region(FontData::new_file(font_file, flip).into_ref(), region, true)
    }

    /// Creates a Font from a BMFont file. The image file name is read from the BMFont file and the image is loaded from the same
    /// directory. The font data is not flipped.
    pub fn new_file(font_file: &Fi) -> Rc<Font> {
        Self::new_file_flip(font_file, false)
    }

    /// Creates a Font from a BMFont file. The image file name is read from the BMFont file and the image is loaded from the same
    /// directory.
    /// @param flip If true, the glyphs will be flipped for use with a perspective where 0,0 is the upper left corner.
    pub fn new_file_flip(font_file: &Fi, flip: bool) -> Rc<Font> {
        Self::new_data_region(FontData::new_file(font_file, flip).into_ref(), None, true)
    }

    /// Creates a Font from a BMFont file, using the specified image for glyphs. Any image specified in the BMFont file is
    /// ignored.
    /// @param flip If true, the glyphs will be flipped for use with a perspective where 0,0 is the upper left corner.
    pub fn new_file_image(font_file: &Fi, image_file: &Fi, flip: bool) -> Rc<Font> {
        Self::new_file_image_integer(font_file, image_file, flip, true)
    }

    /// Creates a Font from a BMFont file, using the specified image for glyphs. Any image specified in the BMFont file is
    /// ignored.
    /// @param flip If true, the glyphs will be flipped for use with a perspective where 0,0 is the upper left corner.
    /// @param integer If true, rendering positions will be at integer values to avoid filtering artifacts.
    pub fn new_file_image_integer(font_file: &Fi, image_file: &Fi, flip: bool, integer: bool) -> Rc<Font> {
        let region = TextureRegion::new_texture(&Rc::new(Texture::new_file_mipmaps(image_file, false)));
        let font = Self::new_data_region(FontData::new_file(font_file, flip).into_ref(), Some(region), integer);
        font.owns_texture.set(true);
        font
    }

    /// Constructs a new Font from the given `FontData` and `TextureRegion`. If the TextureRegion is null, the image
    /// path(s) will be read from the FontData. The dispose() method will not dispose the texture of the region(s) if the region is
    /// != null.
    ///
    /// Passing a single TextureRegion assumes that your font only needs a single texture page. If you need to support multiple
    /// pages, either let the Font read the images themselves (by specifying null as the TextureRegion), or by specifying
    /// each page manually with the TextureRegion[] constructor.
    /// @param integer If true, rendering positions will be at integer values to avoid filtering artifacts.
    pub fn new_data_region(data: Rc<RefCell<FontData>>, region: Option<TextureRegion>, integer: bool) -> Rc<Font> {
        Self::new_data_regions(data, region.map(|r| Seq::with([r])), integer)
    }

    /// Constructs a new Font from the given `FontData` and array of `TextureRegion`. If the TextureRegion is null
    /// or empty, the image path(s) will be read from the FontData. The dispose() method will not dispose the texture of the
    /// region(s) if the regions array is != null and not empty.
    /// @param integer If true, rendering positions will be at integer values to avoid filtering artifacts.
    pub fn new_data_regions(data: Rc<RefCell<FontData>>, page_regions: Option<Seq<TextureRegion>>, integer: bool) -> Rc<Font> {
        let page_regions = page_regions.map(|r| Rc::new(RefCell::new(r)));
        Self::new_shared_regions(data, page_regions, integer)
    }

    /// `Font(FontData data, Seq<TextureRegion> pageRegions, boolean integer)` with a `Seq` shared with the caller (FreeType keeps
    /// adding pages to it).
    pub fn new_shared_regions(data: Rc<RefCell<FontData>>, page_regions: Option<Rc<RefCell<Seq<TextureRegion>>>>, integer: bool) -> Rc<Font> {
        let flipped = data.borrow().flipped;
        let (regions, owns_texture) = match page_regions.filter(|r| r.borrow().size() != 0) {
            Some(r) => (r, false),
            None => {
                let d = data.borrow();
                let image_paths = d
                    .image_paths
                    .as_ref()
                    .unwrap_or_else(|| panic!("IllegalArgumentException: If no regions are specified, the font data must have an images path."));

                // Load each path.
                let mut regions = Seq::with_capacity(image_paths.len() as i32);
                for path in image_paths {
                    let file = match &d.font_file {
                        None => Core::files().internal(path),
                        Some(f) => Core::files().get(path, f.type_()),
                    };
                    regions.add(TextureRegion::new_texture(&Rc::new(Texture::new_file_mipmaps(&file, false))));
                }
                (Rc::new(RefCell::new(regions)), true)
            }
        };

        let page_count = regions.borrow().size();
        let font = Rc::new_cyclic(|weak: &Weak<Font>| Font {
            data: data.clone(),
            cache: RefCell::new(FontCache::with_pages(weak.clone(), integer, page_count)),
            regions,
            integer: Cell::new(integer),
            flipped,
            owns_texture: Cell::new(owns_texture),
        });

        font.load();
        font
    }

    /// `indexOf(CharSequence text, char ch, int start)`
    pub fn index_of(text: &[u16], ch: u16, mut start: i32) -> i32 {
        let n = text.len() as i32;
        while start < n {
            if text[start as usize] == ch {
                return start;
            }
            start += 1;
        }
        n
    }

    fn load(&self) {
        let data = self.data.borrow();
        let regions = self.regions.borrow();
        for page in data.glyphs.iter().flatten() {
            for glyph in page.iter().flatten() {
                let p = glyph.borrow().page;
                data.set_glyph_region(glyph, regions.get(p));
            }
        }
        if let Some(missing) = &data.missing_glyph {
            let p = missing.borrow().page;
            data.set_glyph_region(missing, regions.get(p));
        }
    }

    /// Draws text at the specified position.
    pub fn draw(&self, s: &str, x: f32, y: f32) -> GlyphLayout {
        let u: Vec<u16> = s.encode_utf16().collect();
        self.draw_units(&u, x, y)
    }

    /// `draw(CharSequence str, float x, float y)`
    pub fn draw_units(&self, s: &[u16], x: f32, y: f32) -> GlyphLayout {
        let mut cache = self.cache.borrow_mut();
        cache.clear();
        let layout = cache.add_text_units(s, x, y);
        cache.draw();
        layout
    }

    /// `draw(CharSequence str, float x, float y, Color color, float scale, boolean integer, int halign)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_scaled(&self, s: &str, x: f32, y: f32, color: &Color, scale: f32, integer: bool, halign: i32) -> GlyphLayout {
        let pscale = self.data.borrow().scale_x;
        let pint = self.uses_integer_positions();
        self.set_color(color);
        self.data.borrow_mut().set_scale(scale);
        self.set_use_integer_positions(integer);
        let result = self.draw_wrap(s, x, y, 0.0, halign, false);
        self.data.borrow_mut().set_scale(pscale);
        self.set_use_integer_positions(pint);
        self.set_color(&Color::white);
        result
    }

    /// `draw(CharSequence str, float x, float y, int halign)`
    pub fn draw_align(&self, s: &str, x: f32, y: f32, halign: i32) -> GlyphLayout {
        self.draw_wrap(s, x, y, 0.0, halign, false)
    }

    /// Draws text at the specified position.
    /// (Java: `draw(CharSequence str, float x, float y, float targetWidth, int halign, boolean wrap)`)
    pub fn draw_wrap(&self, s: &str, x: f32, y: f32, target_width: f32, halign: i32, wrap: bool) -> GlyphLayout {
        let u: Vec<u16> = s.encode_utf16().collect();
        self.draw_range(&u, x, y, 0, u.len() as i32, target_width, halign, wrap, None)
    }

    /// Draws text at the specified position.
    /// (Java: `draw(CharSequence str, float x, float y, int start, int end, float targetWidth, int halign, boolean wrap, String truncate)`)
    #[allow(clippy::too_many_arguments)]
    pub fn draw_range(
        &self,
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
        let mut cache = self.cache.borrow_mut();
        cache.clear();
        let layout = cache.add_text_full(s, x, y, start, end, target_width, halign, wrap, truncate);
        cache.draw();
        layout
    }

    /// Draws text at the specified position.
    /// (Java: `draw(GlyphLayout layout, float x, float y)`)
    pub fn draw_layout(&self, layout: &GlyphLayout, x: f32, y: f32) {
        let mut cache = self.cache.borrow_mut();
        cache.clear();
        cache.add_layout(layout, x, y);
        cache.draw();
    }

    /// Returns the color of text drawn with this font.
    pub fn get_color(&self) -> Color {
        *self.cache.borrow().get_color()
    }

    /// A direct reference to the color may be modified with `getColor()` in Java; here use `set_color`.
    pub fn set_color(&self, color: &Color) {
        self.cache.borrow_mut().set_color(color);
    }

    /// `setColor(float r, float g, float b, float a)`
    pub fn set_color_rgba(&self, r: f32, g: f32, b: f32, a: f32) {
        self.cache.borrow_mut().set_color_rgba(r, g, b, a);
    }

    pub fn get_scale_x(&self) -> f32 {
        self.data.borrow().scale_x
    }

    pub fn get_scale_y(&self) -> f32 {
        self.data.borrow().scale_y
    }

    /// Returns the first texture region. This is included for backwards compatibility, and for convenience since most fonts only
    /// use one texture page. For multi-page fonts, use `getRegions()`.
    pub fn get_region(&self) -> TextureRegion {
        self.regions.borrow().first().clone()
    }

    /// Returns the array of TextureRegions that represents each texture page of glyphs.
    pub fn get_regions(&self) -> Rc<RefCell<Seq<TextureRegion>>> {
        self.regions.clone()
    }

    /// Returns the texture page at the given index.
    pub fn get_region_at(&self, index: i32) -> TextureRegion {
        self.regions.borrow().get(index).clone()
    }

    /// Returns the line height, which is the distance from one line of text to the next.
    pub fn get_line_height(&self) -> f32 {
        self.data.borrow().line_height
    }

    /// Returns the x-advance of the space character.
    pub fn get_space_xadvance(&self) -> f32 {
        self.data.borrow().space_xadvance
    }

    /// Returns the x-height, which is the distance from the top of most lowercase characters to the baseline.
    pub fn get_x_height(&self) -> f32 {
        self.data.borrow().x_height
    }

    /// Returns the cap height, which is the distance from the top of most uppercase characters to the baseline. Since the drawing
    /// position is the cap height of the first line, the cap height can be used to get the location of the baseline.
    pub fn get_cap_height(&self) -> f32 {
        self.data.borrow().cap_height
    }

    /// Returns the ascent, which is the distance from the cap height to the top of the tallest glyph.
    pub fn get_ascent(&self) -> f32 {
        self.data.borrow().ascent
    }

    /// Returns the descent, which is the distance from the bottom of the glyph that extends the lowest to the baseline. This
    /// number is negative.
    pub fn get_descent(&self) -> f32 {
        self.data.borrow().descent
    }

    /// Returns true if this Font has been flipped for use with a y-down coordinate system.
    pub fn is_flipped(&self) -> bool {
        self.flipped
    }

    /// Disposes the texture used by this Font's texture region IF this Font created the texture.
    pub fn dispose(&self) {
        if self.owns_texture.get() {
            for region in self.regions.borrow().iter() {
                if let Some(t) = &region.texture {
                    t.dispose();
                }
            }
        }
    }

    pub fn is_disposed(&self) -> bool {
        if self.owns_texture.get() {
            //it's a fair assumption to say that if one region is disposed, the whole font is disposed
            return self.regions.borrow().contains_by(|t| t.texture.as_ref().is_some_and(|t| t.is_disposed()));
        }
        false
    }

    /// Makes the specified glyphs fixed width. This can be useful to make the numbers in a font fixed width. Eg, when horizontally
    /// centering a score or loading percentage text, it will not jump around as different numbers are shown.
    pub fn set_fixed_width_glyphs(&self, glyphs: &str) {
        let units: Vec<u16> = glyphs.encode_utf16().collect();
        let mut data = self.data.borrow_mut();
        let mut max_advance = 0;
        for &c in &units {
            if let Some(g) = data.get_glyph(c) {
                let g = g.borrow();
                if g.xadvance > max_advance {
                    max_advance = g.xadvance;
                }
            }
        }
        for &c in &units {
            let Some(g) = data.get_glyph(c) else { continue };
            let mut g = g.borrow_mut();
            g.xoffset += (max_advance - g.xadvance) / 2;
            g.xadvance = max_advance;
            g.kerning = None;
            g.fixed_width = true;
        }
    }

    /// Specifies whether to use integer positions. Default is to use them so filtering doesn't kick in as badly.
    pub fn set_use_integer_positions(&self, integer: bool) {
        self.integer.set(integer);
        self.cache.borrow_mut().set_use_integer_positions(integer);
    }

    /// Checks whether this font uses integer positions for drawing.
    pub fn uses_integer_positions(&self) -> bool {
        self.integer.get()
    }

    /// For expert usage -- returns the FontCache used by this font, for rendering to a sprite batch. This can be used, for
    /// example, to manipulate glyph colors within a specific index.
    pub fn get_cache(&self) -> std::cell::RefMut<'_, FontCache> {
        self.cache.borrow_mut()
    }

    /// Gets the underlying `FontData` for this Font.
    pub fn get_data(&self) -> std::cell::RefMut<'_, FontData> {
        self.data.borrow_mut()
    }

    /// @return whether the texture is owned by the font, font disposes the texture itself if true
    pub fn owns_texture(&self) -> bool {
        self.owns_texture.get()
    }

    /// Sets whether the font owns the texture. In case it does, the font will also dispose of the texture when `dispose()`
    /// is called. Use with care!
    /// @param ownsTexture whether the font owns the texture
    pub fn set_owns_texture(&self, owns_texture: bool) {
        self.owns_texture.set(owns_texture);
    }

    /// Creates a new FontCache for this font. Using this method allows the font to provide the FontCache implementation to
    /// customize rendering.
    ///
    /// Note this method is called by the Font constructors. If a subclass overrides this method, it will be called before the
    /// subclass constructors.
    pub fn new_font_cache(self: &Rc<Self>) -> FontCache {
        FontCache::new_integer(self, self.integer.get())
    }

    pub fn add_fallback(&self, other: &Font) {
        self.data.borrow_mut().add_fallback(other.data.clone());
    }
}

impl fmt::Display for Font {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.data.borrow().font_file {
            Some(file) => f.write_str(&file.name_without_extension()),
            None => write!(f, "arc.graphics.g2d.Font@{:x}", self as *const Font as usize as u32),
        }
    }
}
