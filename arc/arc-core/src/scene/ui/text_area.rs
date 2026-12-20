// port of: Arc-160.8/arc-core/src/arc/scene/ui/TextArea.java

//! A multiple-line text input field, entirely based on `TextField`.
//!
//! Port notes: the overridden protected methods are the [`TextFieldVt`] of the class ([`TextArea::FVT`]).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::text_field::{TextField, TextFieldStyle, TextFieldVt, TAB};
use crate::core::Core;
use crate::graphics::g2d::font::Font;
use crate::graphics::g2d::glyph_layout::GlyphLayout;
use crate::input::key_code::KeyCode;
use crate::math::mathf::Mathf;
use crate::scene::element::{new_element, same, Element, ElementExt, ElementVt};
use crate::scene::event::input_event::InputEvent;
use crate::scene::style::drawable::DrawableRef;
use crate::struct_::int_seq::IntSeq;
use crate::util::align::Align;

pub struct TextArea {
    pub field: TextField,
    /// Array storing starting and ending positions of each line.
    pub(crate) lines_break: RefCell<IntSeq>,
    /// Current line for the cursor
    pub(crate) cursor_line: Cell<i32>,
    /// Index of the first line showed by the text area
    pub(crate) first_line_showing: Cell<i32>,
    /// Variable to maintain the x offset of the cursor when moving up and down. If it's set to -1, the offset is reset
    pub(crate) move_offset: Cell<f32>,
    /// Last text processed. This attribute is used to avoid unnecessary computations while calculating offsets
    pub(crate) last_text: RefCell<Option<Vec<u16>>>,
    /// Number of lines showed by the text area
    pub(crate) lines_showing: Cell<i32>,
    pub(crate) pref_rows: Cell<f32>,
}

/// Runs `f` with the `TextArea` that contains the text field `tf`.
fn with_ta<R>(tf: &TextField, f: impl FnOnce(&TextArea) -> R) -> R {
    let e = tf.self_ref();
    f(TextArea::ta(&*e))
}

impl TextArea {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.TextArea",
        get_pref_height: Self::get_pref_height,
        size_changed: Self::size_changed,
        ..TextField::VT
    };

    pub const FVT: TextFieldVt = TextFieldVt {
        letter_under_cursor: Self::letter_under_cursor,
        get_text_y: Self::get_text_y,
        draw_selection: Self::draw_selection,
        draw_text: Self::draw_text,
        draw_cursor: Self::draw_cursor,
        calculate_offsets: Self::calculate_offsets,
        set_selection: Self::set_selection,
        move_cursor: Self::move_cursor,
        continue_cursor: Self::continue_cursor,
        listener_set_cursor_position: Self::listener_set_cursor_position,
        check_focus_traverse: |tf, character| tf.focus_traversal.get() && character == TAB,
        listener_key_down: Self::listener_key_down,
        listener_key_typed: Self::listener_key_typed,
        go_home: Self::go_home,
        go_end: Self::go_end,
    };

    /// The fields of a new text area; `initialize()` of `TextArea` sets `writeEnters` and the line fields, which happens
    /// here (before `setText`, as in Java).
    pub fn new_part() -> TextArea {
        let field = TextField::new_part();
        field.fvt.set(&Self::FVT);
        field.write_enters.set(true);
        TextArea {
            field,
            lines_break: RefCell::new(IntSeq::new()),
            cursor_line: Cell::new(0),
            first_line_showing: Cell::new(0),
            move_offset: Cell::new(-1.0),
            last_text: RefCell::new(None),
            lines_showing: Cell::new(0),
            pref_rows: Cell::new(0.0),
        }
    }

    /// `new TextArea(String text)` (the scene's default `TextFieldStyle`)
    pub fn new(text: Option<&str>) -> Rc<TextArea> {
        Self::new_style(text, Core::scene().get_style::<TextFieldStyle>())
    }

    /// `new TextArea(String text, TextFieldStyle style)`
    pub fn new_style(text: Option<&str>, style: Rc<TextFieldStyle>) -> Rc<TextArea> {
        let t = new_element(Self::new_part());
        TextField::init(&*t, text, style);
        t
    }

    pub(crate) fn ta(this: &dyn Element) -> &TextArea {
        this.find_class::<TextArea>().unwrap()
    }

    fn letter_under_cursor(tf: &TextField, mut x: f32) -> i32 {
        with_ta(tf, |ta| {
            let lb = ta.lines_break.borrow();
            if lb.size > 0 {
                let cursor_line = ta.cursor_line.get();
                if cursor_line * 2 >= lb.size {
                    tf.text.borrow().len() as i32
                } else {
                    let gp = tf.glyph_positions.borrow();
                    let glyph_positions = &gp.items;
                    let start = lb.items[(cursor_line * 2) as usize];
                    x += glyph_positions[start as usize];
                    let end = lb.items[(cursor_line * 2 + 1) as usize];
                    let mut i = start;
                    while i < end {
                        if glyph_positions[i as usize] > x {
                            break;
                        }
                        i += 1;
                    }
                    if i > 0 && glyph_positions[i as usize] - x <= x - glyph_positions[(i - 1) as usize] {
                        return i;
                    }
                    (i - 1).max(0)
                }
            } else {
                0
            }
        })
    }

    /// Sets the preferred number of rows (lines) for this text area. Used to calculate preferred height
    pub fn set_pref_rows(&self, pref_rows: f32) {
        self.pref_rows.set(pref_rows);
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let ta = Self::ta(this);
        if ta.pref_rows.get() <= 0.0 {
            TextField::get_pref_height(this)
        } else {
            let mut pref_height = ta.field.text_height.get() * ta.pref_rows.get();
            if let Some(bg) = &ta.field.style().background {
                pref_height = (pref_height + bg.get_bottom_height() + bg.get_top_height()).max(bg.get_min_height());
            }
            pref_height
        }
    }

    /// Returns total number of lines that the text occupies
    pub fn get_lines(&self) -> i32 {
        self.lines_break.borrow().size / 2 + if self.new_line_at_end() { 1 } else { 0 }
    }

    /// Returns if there's a new line at then end of the text
    pub fn new_line_at_end(&self) -> bool {
        let text = self.field.text.borrow();
        !text.is_empty() && (text[text.len() - 1] == b'\r' as u16 || text[text.len() - 1] == b'\n' as u16)
    }

    /// Moves the cursor to the given number line
    pub fn move_cursor_line(&self, line: i32) {
        let tf = &self.field;
        if line < 0 {
            self.cursor_line.set(0);
            tf.cursor.set(0);
            self.move_offset.set(-1.0);
        } else if line >= self.get_lines() {
            let new_line = self.get_lines() - 1;
            tf.cursor.set(tf.text.borrow().len() as i32);
            if line > self.get_lines() || new_line == self.cursor_line.get() {
                self.move_offset.set(-1.0);
            }
            self.cursor_line.set(new_line);
        } else if line != self.cursor_line.get() {
            {
                let lb = self.lines_break.borrow();
                let gp = tf.glyph_positions.borrow();
                if self.move_offset.get() < 0.0 {
                    self.move_offset.set(if lb.size <= self.cursor_line.get() * 2 {
                        0.0
                    } else {
                        gp.get(tf.cursor.get()) - gp.get(lb.get(self.cursor_line.get() * 2))
                    });
                }
                self.cursor_line.set(line);
                let cl = self.cursor_line.get();
                tf.cursor.set(if cl * 2 >= lb.size { tf.text.borrow().len() as i32 } else { lb.get(cl * 2) });
                let text_len = tf.text.borrow().len() as i32;
                while tf.cursor.get() < text_len
                    && tf.cursor.get() < lb.get(cl * 2 + 1)
                    && gp.get(tf.cursor.get()) - gp.get(lb.get(cl * 2)) < self.move_offset.get()
                {
                    tf.cursor.set(tf.cursor.get() + 1);
                }
            }
            self.show_cursor();
        }
    }

    /// Updates the current line, checking the cursor position in the text
    pub(crate) fn update_current_line(&self) {
        let tf = &self.field;
        let cursor = tf.cursor.get();
        let index = self.calculate_current_line_index(cursor);
        let line = index / 2;
        let lb = self.lines_break.borrow();
        // Special case when cursor moves to the beginning of the line from the end of another and a word
        // wider than the box
        if index % 2 == 0 || index + 1 >= lb.size || cursor != lb.items[index as usize] || lb.items[(index + 1) as usize] != lb.items[index as usize] {
            let text = tf.text.borrow();
            if line < lb.size / 2 || text.is_empty() || text[text.len() - 1] == b'\r' as u16 || text[text.len() - 1] == b'\n' as u16 {
                self.cursor_line.set(line);
            }
        }
    }

    /// Scroll the text area to show the line of the cursor
    pub(crate) fn show_cursor(&self) {
        self.update_current_line();
        let cursor_line = self.cursor_line.get();
        if cursor_line != self.first_line_showing.get() {
            let step = if cursor_line >= self.first_line_showing.get() { 1 } else { -1 };
            while self.first_line_showing.get() > cursor_line || self.first_line_showing.get() + self.lines_showing.get() - 1 < cursor_line {
                self.first_line_showing.set(self.first_line_showing.get() + step);
            }
        }
    }

    /// Calculates the text area line for the given cursor position
    fn calculate_current_line_index(&self, cursor: i32) -> i32 {
        let lb = self.lines_break.borrow();
        let mut index = 0;
        while index < lb.size && cursor > lb.items[index as usize] {
            index += 1;
        }
        index
    }

    // OVERRIDE from TextField

    pub fn size_changed(this: &dyn Element) {
        let ta = Self::ta(this);
        *ta.last_text.borrow_mut() = None; // Cause calculateOffsets to recalculate the line breaks.

        // The number of lines showed must be updated whenever the height is updated
        let style = ta.field.style();
        let font = ta.field.font();
        let available_height = this.get_height() - style.background.as_ref().map_or(0.0, |bg| bg.get_bottom_height() + bg.get_top_height());
        ta.lines_showing.set((available_height / font.get_line_height()).floor() as i32);
    }

    fn get_text_y(tf: &TextField, _font: &Font, background: Option<&DrawableRef>) -> f32 {
        let mut text_y = tf.self_ref().get_height();
        if let Some(bg) = background {
            text_y = (text_y - bg.get_top_height()) as i32 as f32;
        }
        text_y
    }

    fn draw_selection(tf: &TextField, selection: &DrawableRef, font: &Font, x: f32, y: f32) {
        with_ta(tf, |ta| {
            let lb = ta.lines_break.borrow();
            let gp = tf.glyph_positions.borrow();
            let mut i = ta.first_line_showing.get() * 2;
            let mut offset_y = 0.0;
            let min_index = tf.cursor.get().min(tf.selection_start.get());
            let max_index = tf.cursor.get().max(tf.selection_start.get());
            while i + 1 < lb.size && i < (ta.first_line_showing.get() + ta.lines_showing.get()) * 2 {
                let line_start = lb.get(i);
                let line_end = lb.get(i + 1);

                if !((min_index < line_start && min_index < line_end && max_index < line_start && max_index < line_end)
                    || (min_index > line_start && min_index > line_end && max_index > line_start && max_index > line_end))
                {
                    let start = lb.get(i).max(min_index).min(gp.size - 1);
                    let end = lb.get(i + 1).min(max_index).min(gp.size - 1);

                    let selection_x = gp.get(start) - gp.get(lb.get(i).min(gp.size));
                    let selection_width = gp.get(end) - gp.get(start);

                    selection.draw(x + selection_x + tf.font_offset.get(), y - tf.text_height.get() - font.get_descent() - offset_y, selection_width, font.get_line_height());
                }

                offset_y += font.get_line_height();
                i += 2;
            }
        })
    }

    fn draw_text(tf: &TextField, font: &Font, x: f32, y: f32) {
        with_ta(tf, |ta| {
            let had = font.get_data().markup_enabled;
            font.get_data().markup_enabled = false;
            let display_text = tf.display_text.borrow().clone();
            let lb = ta.lines_break.borrow().clone();
            let mut offset_y = 0.0;
            let mut i = ta.first_line_showing.get() * 2;
            while i < (ta.first_line_showing.get() + ta.lines_showing.get()) * 2 && i < lb.size {
                font.draw_range(&display_text, x, y + offset_y, lb.items[i as usize], lb.items[(i + 1) as usize], 0.0, Align::left, false, None);
                offset_y -= font.get_line_height();
                i += 2;
            }
            font.get_data().markup_enabled = had;
        })
    }

    fn draw_cursor(tf: &TextField, cursor_patch: &DrawableRef, font: &Font, x: f32, y: f32) {
        with_ta(tf, |ta| {
            let text_offset = {
                let gp = tf.glyph_positions.borrow();
                let lb = ta.lines_break.borrow();
                if tf.cursor.get() >= gp.size || ta.cursor_line.get() * 2 >= lb.size {
                    0.0
                } else {
                    gp.get(tf.cursor.get()) - gp.get(lb.items[(ta.cursor_line.get() * 2) as usize])
                }
            };
            let cursor_x = font.get_data().cursor_x;
            cursor_patch.draw(
                x + text_offset + tf.font_offset.get() + cursor_x,
                y - font.get_descent() / 2.0 - (ta.cursor_line.get() - ta.first_line_showing.get() + 1) as f32 * font.get_line_height(),
                cursor_patch.get_min_width(),
                font.get_line_height(),
            );
        })
    }

    fn calculate_offsets(tf: &TextField) {
        TextField::calculate_offsets_base(tf);
        with_ta(tf, |ta| {
            let text = tf.text.borrow().clone();
            if ta.last_text.borrow().as_ref() != Some(&text) {
                *ta.last_text.borrow_mut() = Some(text.clone());
                let style = tf.style();
                let font = tf.font();
                let max_width_line = tf.self_ref().get_width() - style.background.as_ref().map_or(0.0, |bg| bg.get_left_width() + bg.get_right_width());
                ta.lines_break.borrow_mut().clear();
                let mut line_start = 0i32;
                let mut last_space = 0i32;
                let mut layout = GlyphLayout::new();
                layout.ignore_markup = true;
                for i in 0..text.len() as i32 {
                    let last_character = text[i as usize];
                    if last_character == b'\n' as u16 || last_character == b'\r' as u16 {
                        let mut lb = ta.lines_break.borrow_mut();
                        lb.add(line_start);
                        lb.add(i);
                        line_start = i + 1;
                    } else {
                        last_space = if tf.continue_cursor(i, 0) { last_space } else { i };
                        let color = font.get_color();
                        let piece = &text[line_start as usize..(i + 1) as usize];
                        layout.set_text_units(&font, piece, 0, piece.len() as i32, &color, 0.0, Align::left, false, None);
                        if layout.width > max_width_line {
                            if line_start >= last_space {
                                last_space = i - 1;
                            }
                            let mut lb = ta.lines_break.borrow_mut();
                            lb.add(line_start);
                            lb.add(last_space + 1);
                            line_start = last_space + 1;
                            last_space = line_start;
                        }
                    }
                }
                // Add last line
                if (line_start as usize) < text.len() {
                    let mut lb = ta.lines_break.borrow_mut();
                    lb.add(line_start);
                    lb.add(text.len() as i32);
                }
                ta.show_cursor();
            }
        })
    }

    fn set_selection(tf: &TextField, selection_start: i32, selection_end: i32) {
        TextField::set_selection_base(tf, selection_start, selection_end);
        with_ta(tf, |ta| ta.update_current_line());
    }

    fn move_cursor(tf: &TextField, forward: bool, jump: bool) {
        with_ta(tf, |ta| {
            let count = if forward { 1 } else { -1 };
            let index = (ta.cursor_line.get() * 2) + count;
            let at_break = {
                let lb = ta.lines_break.borrow();
                index >= 0 && index + 1 < lb.size && lb.items[index as usize] == tf.cursor.get() && lb.items[(index + 1) as usize] == tf.cursor.get()
            };
            if at_break {
                ta.cursor_line.set(ta.cursor_line.get() + count);
                if jump {
                    TextField::move_cursor_base(tf, forward, jump);
                }
                ta.show_cursor();
            } else {
                TextField::move_cursor_base(tf, forward, jump);
            }
            ta.update_current_line();
        })
    }

    fn continue_cursor(tf: &TextField, index: i32, offset: i32) -> bool {
        with_ta(tf, |ta| {
            let pos = ta.calculate_current_line_index(index + offset);
            let lb = ta.lines_break.borrow();
            TextField::continue_cursor_base(tf, index, offset)
                && (pos < 0
                    || pos >= lb.size - 2
                    || (lb.items[(pos + 1) as usize] != index)
                    || (lb.items[(pos + 1) as usize] == lb.items[(pos + 2) as usize]))
        })
    }

    pub fn get_cursor_line(&self) -> i32 {
        self.cursor_line.get()
    }

    pub fn get_first_line_showing(&self) -> i32 {
        self.first_line_showing.get()
    }

    pub fn get_lines_showing(&self) -> i32 {
        self.lines_showing.get()
    }

    pub fn get_cursor_x(&self) -> f32 {
        let cursor_x = self.field.font().get_data().cursor_x;
        self.field.text_offset.get() + self.field.font_offset.get() + cursor_x
    }

    pub fn get_cursor_y(&self) -> f32 {
        let font = self.field.font();
        -(-font.get_descent() / 2.0 - (self.cursor_line.get() - self.first_line_showing.get() + 1) as f32 * font.get_line_height())
    }

    // --- TextAreaListener ---

    fn listener_set_cursor_position(tf: &TextField, mut x: f32, mut y: f32) {
        with_ta(tf, |ta| {
            ta.move_offset.set(-1.0);

            let style = tf.style();
            let background = style.background.clone();
            let font = tf.font();

            let mut height = tf.self_ref().get_height();

            if let Some(bg) = &background {
                height -= bg.get_top_height();
                x -= bg.get_left_width();
            }
            x = x.max(0.0);
            if let Some(bg) = &background {
                y -= bg.get_top_height();
            }

            let mut cursor_line = ((height - y) / font.get_line_height()).floor() as i32 + ta.first_line_showing.get();
            cursor_line = cursor_line.min(ta.get_lines() - 1).max(0);
            cursor_line = Mathf::clamp_int(cursor_line, ta.first_line_showing.get(), ta.first_line_showing.get() + ta.lines_showing.get() - 1);
            ta.cursor_line.set(cursor_line);

            TextField::listener_set_cursor_position_base(tf, x, y);
            ta.update_current_line();
        })
    }

    fn listener_key_down(tf: &TextField, event: Option<&InputEvent>, keycode: KeyCode) -> bool {
        let result = TextField::listener_key_down_base(tf, event, keycode);
        with_ta(tf, |ta| {
            let this = tf.self_ref();
            let focused = this.get_scene().and_then(|s| s.get_keyboard_focus()).is_some_and(|f| same(&*f, &*this));
            if focused {
                let mut repeat = false;
                let shift = Core::input().key_down(KeyCode::shiftLeft) || Core::input().key_down(KeyCode::shiftRight);
                if keycode == KeyCode::down {
                    if shift {
                        if !tf.has_selection.get() {
                            tf.selection_start.set(tf.cursor.get());
                            tf.has_selection.set(true);
                        }
                    } else {
                        tf.clear_selection();
                    }
                    ta.move_cursor_line(ta.cursor_line.get() + 1);
                    repeat = true;
                } else if keycode == KeyCode::up {
                    if shift {
                        if !tf.has_selection.get() {
                            tf.selection_start.set(tf.cursor.get());
                            tf.has_selection.set(true);
                        }
                    } else {
                        tf.clear_selection();
                    }
                    ta.move_cursor_line(ta.cursor_line.get() - 1);
                    repeat = true;
                } else {
                    ta.move_offset.set(-1.0);
                }
                if repeat {
                    tf.schedule_key_repeat_task(keycode);
                }
                ta.show_cursor();
                return true;
            }
            result
        })
    }

    fn listener_key_typed(tf: &TextField, event: &InputEvent, character: u16) -> bool {
        let result = TextField::listener_key_typed_base(tf, event, character);
        with_ta(tf, |ta| ta.show_cursor());
        result
    }

    fn go_home(tf: &TextField, jump: bool) {
        with_ta(tf, |ta| {
            let lb = ta.lines_break.borrow();
            if jump {
                tf.cursor.set(0);
            } else if ta.cursor_line.get() * 2 < lb.size {
                tf.cursor.set(lb.get(ta.cursor_line.get() * 2));
            }
        })
    }

    fn go_end(tf: &TextField, jump: bool) {
        with_ta(tf, |ta| {
            if jump || ta.cursor_line.get() >= ta.get_lines() {
                tf.cursor.set(tf.text.borrow().len() as i32);
            } else {
                let lb = ta.lines_break.borrow();
                if ta.cursor_line.get() * 2 + 1 < lb.size {
                    tf.cursor.set(lb.get(ta.cursor_line.get() * 2 + 1));
                }
            }
        })
    }
}

crate::impl_element!(TextArea, field, TextArea::VT);

impl std::ops::Deref for TextArea {
    type Target = TextField;

    fn deref(&self) -> &TextField {
        &self.field
    }
}
