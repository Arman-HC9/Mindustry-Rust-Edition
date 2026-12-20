// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/GlyphLayout.java

//! Stores `runs` of glyphs for a piece of text. The text may contain newlines and color markup tags.
//!
//! Where wrapping occurs is determined by `FontData#getWrapIndex(Seq, int)`. Additionally, when
//! `FontData#markupEnabled` is true wrapping can occur at color start or end tags.
//!
//! When wrapping occurs, whitespace is removed before and after the wrap position. Whitespace is determined by
//! `FontData#isWhitespace(char)`.
//!
//! Glyphs positions are determined by `FontData#getGlyphs(GlyphRun, CharSequence, int, int, Glyph)`.
//!
//! This class is not thread safe, even if synchronized externally, and must only be used from the game thread.
//! @author Nathan Sweet
//! @author davebaol
//! @author Alexander Dorokhov
//!
//! Port notes: layouts, runs and colors are values (Java pools them: pooling is not observable). Text is UTF-16
//! (`&[u16]`, see `font`); the `&str` methods encode and delegate. The run being laid out is always the last of `runs`.

use std::fmt;

use super::font::{Font, FontData, GlyphRef};
use crate::graphics::color::Color;
use crate::graphics::colors::Colors;
use crate::rt::java::{float_to_string, from_utf16};
use crate::struct_::float_seq::FloatSeq;
use crate::struct_::seq::Seq;
use crate::util::align::Align;
use crate::util::pooling::pool::Poolable;
use crate::util::pooling::pools::Pools;

/// Stores glyphs and positions for a piece of text which is a single color and does not span multiple lines.
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct GlyphRun {
    pub color: Color,
    pub glyphs: Seq<GlyphRef>,
    /// Contains glyphs.size+1 entries: First entry is X offset relative to the drawing position. Subsequent entries are the X
    /// advance relative to previous glyph position. Last entry is the width of the last glyph.
    pub x_advances: FloatSeq,
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

impl GlyphRun {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Poolable for GlyphRun {
    fn reset(&mut self) {
        self.glyphs.clear();
        self.x_advances.clear();
        self.width = 0.0;
    }
}

impl fmt::Display for GlyphRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids: Vec<u16> = self.glyphs.iter().map(|g| g.borrow().id as u16).collect();
        write!(
            f,
            "{}, #{}, {}, {}, {}",
            from_utf16(&ids),
            self.color,
            float_to_string(self.x),
            float_to_string(self.y),
            float_to_string(self.width)
        )
    }
}

#[derive(Clone, Default)]
pub struct GlyphLayout {
    pub runs: Seq<GlyphRun>,
    color_stack: Seq<Color>,
    pub ignore_markup: bool,
    pub width: f32,
    pub height: f32,
}

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

impl GlyphLayout {
    /// Creates an empty GlyphLayout.
    pub fn new() -> Self {
        Self::default()
    }

    /// `GlyphLayout(boolean ignoreMarkup)`
    pub fn new_ignore_markup(ignore_markup: bool) -> Self {
        GlyphLayout { ignore_markup, ..Self::default() }
    }

    /// @see #setText(Font, CharSequence)
    pub fn new_text(font: &Font, s: &str) -> Self {
        let mut l = Self::new();
        l.set_text(font, s);
        l
    }

    /// @see #setText(Font, CharSequence, Color, float, int, boolean)
    pub fn new_text_wrap(font: &Font, s: &str, color: &Color, target_width: f32, halign: i32, wrap: bool) -> Self {
        let mut l = Self::new();
        l.set_text_wrap(font, s, color, target_width, halign, wrap);
        l
    }

    pub fn obtain() -> GlyphLayout {
        Pools::obtain(GlyphLayout::new)
    }

    pub fn free(self) {
        Pools::free(self);
    }

    /// Calls `setText(Font, CharSequence, int, int, Color, float, int, boolean, String)` with the whole
    /// string, the font's current color, and no alignment or wrapping.
    pub fn set_text(&mut self, font: &Font, s: &str) {
        let u = units(s);
        let color = font.get_color();
        self.set_text_units(font, &u, 0, u.len() as i32, &color, 0.0, Align::left, false, None);
    }

    /// Calls `setText(Font, CharSequence, int, int, Color, float, int, boolean, String)` with the whole
    /// string and no truncation.
    pub fn set_text_wrap(&mut self, font: &Font, s: &str, color: &Color, target_width: f32, halign: i32, wrap: bool) {
        let u = units(s);
        self.set_text_units(font, &u, 0, u.len() as i32, color, target_width, halign, wrap, None);
    }

    /// `setText(Font font, CharSequence str, int start, int end, Color color, float targetWidth, int halign, boolean wrap, String truncate)`
    /// @param color The default color to use for the text (the font's color is not used). If `FontData#markupEnabled` is true,
    /// color markup tags in the specified string may change the color for portions of the text.
    /// @param halign Horizontal alignment of the text, see `Align`.
    /// @param targetWidth The width used for alignment, line wrapping, and truncation. May be zero if those features are not used.
    /// @param truncate If not null and the width of the glyphs exceed targetWidth, the glyphs are truncated and the glyphs for the
    /// specified truncate string are placed at the end. Empty string can be used to truncate without adding glyphs. Truncate
    /// should not be used with text that contains multiple lines. Wrap is ignored if truncate is not null.
    #[allow(clippy::too_many_arguments)]
    pub fn set_text_units(
        &mut self,
        font: &Font,
        s: &[u16],
        mut start: i32,
        end: i32,
        color: &Color,
        target_width: f32,
        halign: i32,
        mut wrap: bool,
        truncate: Option<&[u16]>,
    ) {
        let mut font_data = font.data.borrow_mut();
        let fd: &mut FontData = &mut font_data;

        if truncate.is_some() {
            wrap = true; // Causes truncate code to run, doesn't actually cause wrapping.
        } else if target_width <= fd.space_xadvance * 3.0 {
            wrap = false; // Avoid one line per character, which is very inefficient.
        }

        let markup_enabled = fd.markup_enabled && !self.ignore_markup;

        self.runs.clear();

        let mut x = 0.0f32;
        let mut y = 0.0f32;
        let mut width = 0.0f32;
        let mut lines = 0;
        let mut blank_lines = 0;
        let mut last_glyph: Option<GlyphRef> = None;

        let mut color = *color;
        let mut next_color = color;
        self.color_stack.add(color);

        let mut run_start = start;
        'outer: loop {
            // Each run is delimited by newline or left square bracket.
            let mut run_end = -1;
            let mut newline = false;
            if start == end {
                if run_start == end {
                    break; // End of string with no run to process, we're done.
                }
                run_end = end; // End of string, process last run.
            } else {
                let c = s[start as usize];
                start += 1;
                if c == b'\n' as u16 {
                    // End of line.
                    run_end = start - 1;
                    newline = true;
                } else if c == b'[' as u16 {
                    // Possible color tag.
                    if markup_enabled {
                        let length = self.parse_color_markup(s, start, end);
                        if length >= 0 {
                            run_end = start - 1;
                            start += length + 1;
                            next_color = *self.color_stack.peek();
                        } else if length == -2 {
                            start += 1; // Skip first of "[[" escape sequence.
                            continue 'outer;
                        }
                    }
                }
            }

            if run_end != -1 {
                'run_ended: {
                    if run_end == run_start {
                        break 'run_ended; // Eg, when a color tag is at text start or a line is "\n".
                    }
                    // Store the run that has ended.
                    let mut run = GlyphRun::new();
                    run.color = color;
                    let had = fd.markup_enabled;
                    if self.ignore_markup {
                        fd.markup_enabled = false;
                    }
                    fd.get_glyphs(&mut run, s, run_start, run_end, last_glyph.clone());
                    fd.markup_enabled = had;
                    if run.glyphs.size() == 0 {
                        break 'run_ended;
                    }
                    if let Some(lg) = &last_glyph {
                        // Move back the width of the last glyph from the previous run.
                        let lg = lg.borrow();
                        x -= if lg.fixed_width { lg.xadvance as f32 * fd.scale_x } else { (lg.width + lg.xoffset) as f32 * fd.scale_x - fd.pad_right };
                    }
                    last_glyph = Some(run.glyphs.peek().clone());
                    run.x = x;
                    run.y = y;
                    if newline || run_end == end {
                        Self::adjust_last_glyph(fd, &mut run);
                    }
                    self.runs.add(run);
                    let mut ri = self.runs.size() as usize - 1;

                    let mut n = self.runs.items[ri].x_advances.size;
                    if !wrap {
                        // No wrap or truncate.
                        let run = &mut self.runs.items[ri];
                        let mut run_width = 0.0f32;
                        for i in 0..n as usize {
                            run_width += run.x_advances.items[i];
                        }
                        x += run_width;
                        run.width = run_width;
                        break 'run_ended;
                    }

                    // Wrap or truncate.
                    {
                        let run = &mut self.runs.items[ri];
                        x += run.x_advances.items[0];
                        run.width = run.x_advances.items[0];
                        if n < 1 {
                            break 'run_ended;
                        }
                        x += run.x_advances.items[1];
                        run.width += run.x_advances.items[1];
                    }
                    let mut i = 2;
                    while i < n {
                        let glyph_width = {
                            let run = &self.runs.items[ri];
                            let glyph = run.glyphs.get(i - 1).borrow();
                            (glyph.width + glyph.xoffset) as f32 * fd.scale_x - fd.pad_right
                        };
                        if x + glyph_width <= target_width {
                            // Glyph fits.
                            let run = &mut self.runs.items[ri];
                            x += run.x_advances.items[i as usize];
                            run.width += run.x_advances.items[i as usize];
                            i += 1;
                            continue;
                        }

                        if let Some(truncate) = truncate {
                            // Truncate.
                            self.truncate(fd, ri, target_width, truncate, i);
                            let run = &self.runs.items[ri];
                            x = run.x + run.width;
                            break 'outer;
                        }

                        // Wrap.
                        let mut wrap_index = fd.get_wrap_index(&self.runs.items[ri].glyphs, i);
                        {
                            let run = &self.runs.items[ri];
                            if (run.x == 0.0 && wrap_index == 0) // Require at least one glyph per line.
                                || wrap_index >= run.glyphs.size()
                            {
                                // Wrap at least the glyph that didn't fit.
                                wrap_index = i - 1;
                            }
                        }
                        let next_idx;
                        if wrap_index == 0 {
                            // Move entire run to next line.
                            next_idx = ri;
                            let run = &mut self.runs.items[ri];
                            run.width = 0.0;

                            // Remove leading whitespace.
                            let glyph_count = run.glyphs.size();
                            while wrap_index < glyph_count {
                                if !fd.is_whitespace(run.glyphs.get(wrap_index).borrow().id as u16) {
                                    break;
                                }
                                wrap_index += 1;
                            }
                            if wrap_index > 0 {
                                run.glyphs.remove_range(0, wrap_index - 1);
                                run.x_advances.remove_range(1, wrap_index);
                            }
                            let first_xoffset = run.glyphs.first().borrow().xoffset;
                            run.x_advances.set(0, -first_xoffset as f32 * fd.scale_x - fd.pad_left);

                            if self.runs.size() > 1 {
                                // Previous run is now at the end of a line.
                                // Remove trailing whitespace and adjust last glyph.
                                let pi = self.runs.size() as usize - 2;
                                let previous = &mut self.runs.items[pi];
                                let mut last_index = previous.glyphs.size() - 1;
                                while last_index > 0 {
                                    if !fd.is_whitespace(previous.glyphs.get(last_index).borrow().id as u16) {
                                        break;
                                    }
                                    previous.width -= previous.x_advances.get(last_index + 1);
                                    last_index -= 1;
                                }
                                previous.glyphs.truncate(last_index + 1);
                                previous.x_advances.truncate(last_index + 2);
                                Self::adjust_last_glyph(fd, previous);
                                width = width.max(previous.x + previous.width);
                            }
                        } else {
                            let (next, first_x, first_width) = self.wrap(fd, ri, wrap_index, i);
                            width = width.max(first_x + first_width);
                            match next {
                                None => {
                                    // All wrapped glyphs were whitespace.
                                    x = 0.0;
                                    y += fd.down;
                                    lines += 1;
                                    last_glyph = None;
                                    break;
                                }
                                Some(next) => {
                                    self.runs.add(next);
                                    next_idx = self.runs.size() as usize - 1;
                                }
                            }
                        }

                        // Start the loop over with the new run on the next line.
                        let next = &mut self.runs.items[next_idx];
                        n = next.x_advances.size;
                        x = next.x_advances.items[0];
                        if n > 1 {
                            x += next.x_advances.items[1];
                        }
                        next.width += x;
                        y += fd.down;
                        lines += 1;
                        next.x = 0.0;
                        next.y = y;
                        i = 1;
                        ri = next_idx;
                        last_glyph = None;
                        i += 1;
                    }
                }

                if newline {
                    // Next run will be on the next line.
                    width = width.max(x);
                    x = 0.0;
                    let mut down = fd.down;
                    if run_end == run_start {
                        // Blank line.
                        down *= fd.blank_line_scale;
                        blank_lines += 1;
                    } else {
                        lines += 1;
                    }
                    y += down;
                    last_glyph = None;
                }

                run_start = start;
                color = next_color;
            }
        }
        width = width.max(x);

        self.color_stack.clear();

        // Align runs to center or right of targetWidth.
        if (halign & Align::left) == 0 {
            // Not left aligned, so must be center or right aligned.
            let center = (halign & Align::center) != 0;
            let mut line_width = 0.0f32;
            let mut line_y = i32::MIN as f32;
            let mut line_start = 0usize;
            let n = self.runs.size() as usize;
            for i in 0..n {
                let (run_y, run_right) = {
                    let run = &self.runs.items[i];
                    (run.y, run.x + run.width)
                };
                if run_y != line_y {
                    line_y = run_y;
                    let mut shift = target_width - line_width;
                    if center {
                        shift /= 2.0;
                    }
                    while line_start < i {
                        self.runs.items[line_start].x += shift;
                        line_start += 1;
                    }
                    line_width = 0.0;
                }
                line_width = line_width.max(run_right);
            }
            let mut shift = target_width - line_width;
            if center {
                shift /= 2.0;
            }
            while line_start < n {
                self.runs.items[line_start].x += shift;
                line_start += 1;
            }
        }

        self.width = width;
        self.height = fd.cap_height - lines as f32 * fd.down - blank_lines as f32 * fd.down * fd.blank_line_scale;
    }

    /// @param truncate May be empty string.
    fn truncate(&mut self, fd: &mut FontData, ri: usize, mut target_width: f32, truncate: &[u16], _width_index: i32) {
        // Determine truncate string size.
        let mut truncate_run = GlyphRun::new();
        let had = fd.markup_enabled;
        if self.ignore_markup {
            fd.markup_enabled = false;
        }
        fd.get_glyphs(&mut truncate_run, truncate, 0, truncate.len() as i32, None);
        fd.markup_enabled = had;
        let mut truncate_width = 0.0f32;
        if truncate_run.x_advances.size > 0 {
            Self::adjust_last_glyph(fd, &mut truncate_run);
            for i in 1..truncate_run.x_advances.size {
                // Skip first for tight bounds.
                truncate_width += truncate_run.x_advances.get(i);
            }
        }
        target_width -= truncate_width;

        let run = &mut self.runs.items[ri];
        // Determine visible glyphs.
        let mut count = 0;
        let mut width = run.x;
        while count < run.x_advances.size {
            let x_advance = run.x_advances.get(count);
            width += x_advance;
            if width > target_width {
                run.width = width - run.x - x_advance;
                break;
            }
            count += 1;
        }

        if count > 1 {
            // Some run glyphs fit, append truncate glyphs.
            run.glyphs.truncate(count - 1);
            run.x_advances.truncate(count);
            Self::adjust_last_glyph(fd, run);
            if truncate_run.x_advances.size > 0 {
                run.x_advances.add_all_range(&truncate_run.x_advances, 1, truncate_run.x_advances.size - 1);
            }
        } else {
            // No run glyphs fit, use only truncate glyphs.
            run.glyphs.clear();
            run.x_advances.clear();
            run.x_advances.add_all(&truncate_run.x_advances);
            if truncate_run.x_advances.size > 0 {
                run.width += truncate_run.x_advances.get(0);
            }
        }
        run.glyphs.add_all(&truncate_run.glyphs);
        run.width += truncate_width;
    }

    /// Breaks a run into two runs at the specified wrapIndex.
    /// @return May be null if second run is all whitespace. (Also returns the first run's x and width, read by the caller even
    /// when the first run is removed.)
    fn wrap(&mut self, fd: &mut FontData, ri: usize, wrap_index: i32, mut width_index: i32) -> (Option<GlyphRun>, f32, f32) {
        let first = &mut self.runs.items[ri];
        let glyph_count = first.glyphs.size();

        // Skip whitespace before the wrap index.
        let mut first_end = wrap_index;
        while first_end > 0 {
            if !fd.is_whitespace(first.glyphs.get(first_end - 1).borrow().id as u16) {
                break;
            }
            first_end -= 1;
        }

        // Skip whitespace after the wrap index.
        let mut second_start = wrap_index;
        while second_start < glyph_count {
            if !fd.is_whitespace(first.glyphs.get(second_start).borrow().id as u16) {
                break;
            }
            second_start += 1;
        }

        // Increase first run width up to the end index.
        while width_index < first_end {
            first.width += first.x_advances.get(width_index);
            width_index += 1;
        }

        // Reduce first run width by the wrapped glyphs that have contributed to the width.
        let n = first_end + 1;
        while width_index > n {
            width_index -= 1;
            first.width -= first.x_advances.get(width_index);
        }

        // Copy wrapped glyphs and xAdvances to second run.
        // The second run will contain the remaining glyph data, so swap instances rather than copying.
        let mut second = None;
        if second_start < glyph_count {
            let mut s = GlyphRun::new();
            s.color = first.color;

            let mut glyphs1 = Seq::new(); // Starts empty.
            glyphs1.add_all_range(&first.glyphs, 0, first_end);
            let mut glyphs2 = std::mem::take(&mut first.glyphs); // Starts with all the glyphs.
            glyphs2.remove_range(0, second_start - 1);
            first.glyphs = glyphs1;

            let mut x_advances1 = FloatSeq::new(); // Starts empty.
            x_advances1.add_all_range(&first.x_advances, 0, first_end + 1);
            let mut x_advances2 = std::mem::take(&mut first.x_advances); // Starts with all the xAdvances.
            x_advances2.remove_range(1, second_start); // Leave first entry to be overwritten by next line.
            let first_xoffset = glyphs2.first().borrow().xoffset;
            x_advances2.set(0, -first_xoffset as f32 * fd.scale_x - fd.pad_left);
            first.x_advances = x_advances1;

            s.glyphs = glyphs2;
            s.x_advances = x_advances2;
            second = Some(s);
        } else {
            // Second run is empty, just trim whitespace glyphs from end of first run.
            first.glyphs.truncate(first_end);
            first.x_advances.truncate(first_end + 1);
        }

        if first_end == 0 {
            // If the first run is now empty, remove it.
            let removed = self.runs.pop();
            return (second, removed.x, removed.width);
        }
        Self::adjust_last_glyph(fd, first);
        let (fx, fw) = (first.x, first.width);
        (second, fx, fw)
    }

    /// Adjusts the xadvance of the last glyph to use its width instead of xadvance.
    fn adjust_last_glyph(fd: &FontData, run: &mut GlyphRun) {
        let last = run.glyphs.peek().borrow();
        if last.fixed_width {
            return;
        }
        let width = (last.width + last.xoffset) as f32 * fd.scale_x - fd.pad_right;
        run.width += width - run.x_advances.peek(); // Can cause the run width to be > targetWidth, but the problem is minimal.
        let n = run.x_advances.size;
        run.x_advances.set(n - 1, width);
    }

    fn parse_color_markup(&mut self, s: &[u16], start: i32, end: i32) -> i32 {
        if start == end {
            return -1; // String ended with "[".
        }
        let c = s[start as usize];
        if c == b'#' as u16 {
            // Parse hex color RRGGBBAA where AA is optional and defaults to 0xFF if less than 6 chars are used.
            let mut color_int: i32 = 0;
            for i in start + 1..end {
                let ch = s[i as usize];
                if ch == b']' as u16 {
                    if i < start + 2 || i > start + 9 || i == start + 8 {
                        break; // Illegal number of hex digits.
                    }
                    if i - start <= 7 {
                        // RRGGBB or fewer chars.
                        for _ in 0..9 - (i - start) {
                            color_int = color_int.wrapping_shl(4);
                        }
                        color_int |= 0xff;
                    }
                    let mut color = Color::new();
                    color.set_rgba8888(color_int);
                    self.color_stack.add(color);
                    return i - start;
                }
                let ch = ch as i32;
                if (b'0' as i32..=b'9' as i32).contains(&ch) {
                    color_int = color_int.wrapping_mul(16).wrapping_add(ch - b'0' as i32);
                } else if (b'a' as i32..=b'f' as i32).contains(&ch) {
                    color_int = color_int.wrapping_mul(16).wrapping_add(ch - (b'a' as i32 - 10));
                } else if (b'A' as i32..=b'F' as i32).contains(&ch) {
                    color_int = color_int.wrapping_mul(16).wrapping_add(ch - (b'A' as i32 - 10));
                } else {
                    break; // Unexpected character in hex color.
                }
            }
            return -1;
        } else if c == b'[' as u16 {
            // "[[" is an escaped left square bracket.
            return -2;
        } else if c == b']' as u16 {
            // "[]" is a "pop" color tag.
            if self.color_stack.size() > 1 {
                self.color_stack.pop();
            }
            return 0;
        }
        // Parse named color.
        for i in start + 1..end {
            let ch = s[i as usize];
            if ch != b']' as u16 {
                continue;
            }
            let Some(named_color) = Colors::get(&from_utf16(&s[start as usize..i as usize])) else {
                return -1; // Unknown color name.
            };
            self.color_stack.add(named_color);
            return i - start;
        }
        -1 // Unclosed color tag.
    }
}

impl Poolable for GlyphLayout {
    fn reset(&mut self) {
        self.runs.clear();
        self.ignore_markup = false;
        self.width = 0.0;
        self.height = 0.0;
    }
}

impl fmt::Display for GlyphLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.runs.size() == 0 {
            return Ok(());
        }
        let mut buffer = String::with_capacity(128);
        buffer.push_str(&float_to_string(self.width));
        buffer.push('x');
        buffer.push_str(&float_to_string(self.height));
        buffer.push('\n');
        for run in self.runs.iter() {
            buffer.push_str(&run.to_string());
            buffer.push('\n');
        }
        buffer.pop();
        f.write_str(&buffer)
    }
}
