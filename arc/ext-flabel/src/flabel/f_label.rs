// port of: Arc-160.8/extensions/flabel/src/arc/flabel/FLabel.java

//! An extension of `Label` that progressively shows the text as if it was being typed in real time, and allows the use of
//! tokens in the following format: `{TOKEN=PARAMETER}`.
//! Code taken and ported from https://github.com/rafaskb/typing-label
//!
//! Port notes: `FLabel extends Label` = [`FLabel::label`] + the class table [`FLabel::VT`] (act, remove, layout, draw);
//! the `setText(CharSequence)` override goes through Label's `set_text_hook`. Listener callbacks run once the label's
//! internal state is no longer borrowed (`onChar` notifications of one draw are sent after the glyphs are added).

use std::cell::{Cell, Ref, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::{from_utf16, utf16};
use arc_core::scene::element::{new_element, Element, ElementExt, ElementVt};
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::align::Align;

use super::f_config::FConfig;
use super::f_effect::FEffectRef;
use super::f_glyph::FGlyph;
use super::f_listener::FListener;
use super::f_parser::{self, TokenCategory, TokenEntry};

pub struct FLabel {
    pub label: Label,

    // Collections
    pub(crate) variables: RefCell<ObjectMap<String, String>>,
    pub(crate) token_entries: RefCell<Vec<TokenEntry>>,

    // Config
    clear_color: Cell<Color>,
    listener: RefCell<Option<Rc<dyn FListener>>>,
    pub(crate) force_markup_color: Cell<bool>,

    // Internal state
    original_text: RefCell<Option<Vec<u16>>>,
    glyph_cache: RefCell<Vec<FGlyph>>,
    glyph_run_capacities: RefCell<Vec<i32>>,
    offset_cache: RefCell<Vec<i32>>,
    layout_line_breaks: RefCell<Vec<i32>>,
    active_effects: RefCell<Vec<FEffectRef>>,
    text_speed: Cell<f32>,
    char_cooldown: Cell<f32>,
    /// All chars, including color codes
    raw_char_index: Cell<i32>,
    /// Only renderable chars, excludes color codes
    glyph_char_index: Cell<i32>,
    glyph_char_compensation: Cell<i32>,
    /// Last glyphCharIndex sent to the cache
    cached_glyph_char_index: Cell<i32>,
    last_layout_x: Cell<f32>,
    last_layout_y: Cell<f32>,
    parsed: Cell<bool>,
    paused: Cell<bool>,
    ended: Cell<bool>,
    skipping: Cell<bool>,
    ignoring_events: Cell<bool>,
    ignoring_effects: Cell<bool>,
    default_token: RefCell<String>,
}

arc_core::impl_element!(FLabel, label, FLabel::VT);

impl std::ops::Deref for FLabel {
    type Target = Label;

    fn deref(&self) -> &Label {
        &self.label
    }
}

impl FLabel {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.flabel.FLabel",
        act: Self::act,
        remove: Self::remove,
        layout: Self::layout,
        draw: Self::draw,
        ..Label::VT
    };

    /// The fields of a new label (the constructor body is [`FLabel::init`]).
    pub fn new_part() -> FLabel {
        let speed = FConfig::with(|c| c.default_speed_per_char);
        let (clear, force) = FConfig::with(|c| (c.default_clear_color, c.force_color_markup_by_default));
        FLabel {
            label: Label::new_part(),
            variables: RefCell::new(ObjectMap::new()),
            token_entries: RefCell::new(Vec::new()),
            clear_color: Cell::new(clear),
            listener: RefCell::new(None),
            force_markup_color: Cell::new(force),
            original_text: RefCell::new(None),
            glyph_cache: RefCell::new(Vec::new()),
            glyph_run_capacities: RefCell::new(Vec::new()),
            offset_cache: RefCell::new(Vec::new()),
            layout_line_breaks: RefCell::new(Vec::new()),
            active_effects: RefCell::new(Vec::new()),
            text_speed: Cell::new(speed),
            char_cooldown: Cell::new(speed),
            raw_char_index: Cell::new(-2),
            glyph_char_index: Cell::new(-1),
            glyph_char_compensation: Cell::new(0),
            cached_glyph_char_index: Cell::new(-1),
            last_layout_x: Cell::new(0.0),
            last_layout_y: Cell::new(0.0),
            parsed: Cell::new(false),
            paused: Cell::new(false),
            ended: Cell::new(false),
            skipping: Cell::new(false),
            ignoring_events: Cell::new(false),
            ignoring_effects: Cell::new(false),
            default_token: RefCell::new(String::new()),
        }
    }

    /// The body of the constructor `FLabel(CharSequence text)` (after `super(text)`).
    pub fn init(this: &dyn Element) {
        let s = Self::f(this);
        s.label.set_text_hook.set(Some(Self::set_text_hook));
        s.save_original_text();
    }

    /// `new FLabel(CharSequence text)` (with the scene's default `LabelStyle`)
    pub fn new(text: &str) -> Rc<FLabel> {
        let style = Core::scene().get_style::<LabelStyle>();
        let label = new_element(FLabel::new_part());
        Label::init(&*label, Some(text), Some(&style));
        Self::init(&*label);
        label
    }

    fn f(this: &dyn Element) -> &FLabel {
        this.find_class::<FLabel>().unwrap()
    }

    fn set_text_hook(this: &dyn Element, new_text: &str) {
        Self::f(this).set_text_full(new_text, true);
    }

    /// Modifies the text of this label. If the char progression is already running, it's highly recommended to use
    /// `restart(CharSequence)` instead.
    pub fn set_text(&self, new_text: &str) {
        self.set_text_full(new_text, true);
    }

    /// Sets the text of this label.
    ///
    /// @param modifyOriginalText Flag determining if the original text should be modified as well. If `false`, only the
    /// display text is changed while the original text is untouched.
    pub fn set_text_full(&self, new_text: &str, modify_original_text: bool) {
        self.label.set_text_base(new_text);
        if modify_original_text && self.original_text.borrow().is_some() {
            self.save_original_text();
        }
    }

    /// Similar to `getText()`, but returns the original text with all the tokens unchanged.
    pub fn get_original_text(&self) -> String {
        from_utf16(self.original_text.borrow().as_deref().unwrap_or_default())
    }

    /// Copies the content of `getText()` to the `StringBuilder` containing the original text with all tokens unchanged.
    pub fn save_original_text(&self) {
        *self.original_text.borrow_mut() = Some(self.label.get_text_units());
    }

    /// Restores the original text with all tokens unchanged to this label. Make sure to call `parseTokens()` to parse the
    /// tokens again.
    pub fn restore_original_text(&self) {
        let original = self.get_original_text();
        self.label.set_text_base(&original);
        self.parsed.set(false);
    }

    /// Returns the `FListener` associated with this label. May be `null`.
    pub fn get_typing_listener(&self) -> Option<Rc<dyn FListener>> {
        self.listener.borrow().clone()
    }

    /// Sets the `FListener` associated with this label, or `null` to remove the current one.
    pub fn set_typing_listener(&self, listener: Option<Rc<dyn FListener>>) {
        *self.listener.borrow_mut() = listener;
    }

    /// Returns the color to be used on `CLEARCOLOR` tokens. Default value is specified by `FConfig`.
    pub fn get_clear_color(&self) -> Color {
        self.clear_color.get()
    }

    /// Changes the color to be used on `CLEARCOLOR` tokens (Java modifies the instance returned by `getClearColor()`).
    pub fn set_clear_color(&self, color: Color) {
        self.clear_color.set(color);
    }

    /// Sets whether or not this instance should enable markup color by force.
    pub fn set_force_markup_color(&self, force_markup_color: bool) {
        self.force_markup_color.set(force_markup_color);
    }

    /// Returns the default token being used in this label. Defaults to empty string.
    pub fn get_default_token(&self) -> String {
        self.default_token.borrow().clone()
    }

    /// Sets the default token being used in this label. This token will be used before the label's text, and after each
    /// {RESET} call. Useful if you want a certain token to be active at all times without having to type it all the time.
    pub fn set_default_token(&self, default_token: Option<&str>) {
        *self.default_token.borrow_mut() = default_token.unwrap_or("").to_string();
        self.parsed.set(false);
    }

    /// Parses all tokens of this label. Use this after setting the text and any variables that should be replaced.
    pub fn parse_tokens(&self) {
        let text = format!("{}{}", self.get_default_token(), self.label.get_text());
        self.set_text_full(&text, false);
        f_parser::parse_tokens(self);
        self.parsed.set(true);
    }

    /// Skips the char progression to the end, showing the entire label. Useful for when users don't want to wait for too
    /// long. Ignores all subsequent events by default.
    pub fn skip_to_the_end(&self) {
        self.skip_to_the_end_full(true, false);
    }

    /// @param ignoreEvents If `true`, skipped events won't be reported to the listener.
    pub fn skip_to_the_end_events(&self, ignore_events: bool) {
        self.skip_to_the_end_full(ignore_events, false);
    }

    /// @param ignoreEvents If `true`, skipped events won't be reported to the listener.
    /// @param ignoreEffects If `true`, all text effects will be instantly cancelled.
    pub fn skip_to_the_end_full(&self, ignore_events: bool, ignore_effects: bool) {
        self.skipping.set(true);
        self.ignoring_events.set(ignore_events);
        self.ignoring_effects.set(ignore_effects);
    }

    /// Cancels calls to `skipToTheEnd()`. Useful if you need to restore the label's normal behavior at some event after
    /// skipping.
    pub fn cancel_skipping(&self) {
        if self.skipping.get() {
            self.skipping.set(false);
            self.ignoring_events.set(false);
            self.ignoring_effects.set(false);
        }
    }

    /// Returns whether or not this label is paused.
    pub fn is_paused(&self) -> bool {
        self.paused.get()
    }

    /// Pauses this label's character progression.
    pub fn pause(&self) {
        self.paused.set(true);
    }

    /// Resumes this label's character progression.
    pub fn resume(&self) {
        self.paused.set(false);
    }

    /// Returns whether or not this label's char progression has ended.
    pub fn has_ended(&self) -> bool {
        self.ended.get()
    }

    /// Restarts this label with the original text and starts the char progression right away. All tokens are automatically
    /// parsed.
    pub fn restart(&self) {
        let original = self.get_original_text();
        self.restart_text(&original);
    }

    /// Restarts this label with the given text and starts the char progression right away. All tokens are automatically
    /// parsed.
    pub fn restart_text(&self, new_text: &str) {
        // Reset cache collections
        self.glyph_cache.borrow_mut().clear();
        self.glyph_run_capacities.borrow_mut().clear();
        self.offset_cache.borrow_mut().clear();
        self.layout_line_breaks.borrow_mut().clear();
        self.active_effects.borrow_mut().clear();

        // Reset state
        let speed = FConfig::with(|c| c.default_speed_per_char);
        self.text_speed.set(speed);
        self.char_cooldown.set(speed);
        self.raw_char_index.set(-2);
        self.glyph_char_index.set(-1);
        self.glyph_char_compensation.set(0);
        self.cached_glyph_char_index.set(-1);
        self.last_layout_x.set(0.0);
        self.last_layout_y.set(0.0);
        self.parsed.set(false);
        self.paused.set(false);
        self.ended.set(false);
        self.skipping.set(false);
        self.ignoring_events.set(false);
        self.ignoring_effects.set(false);

        // Set new text
        self.label.set_text(new_text);
        self.self_ref().invalidate();

        // Parse tokens
        self.token_entries.borrow_mut().clear();
        self.parse_tokens();
    }

    /// Returns an `ObjectMap` with all the variable names and their respective replacement values.
    pub fn get_variables(&self) -> Ref<'_, ObjectMap<String, String>> {
        self.variables.borrow()
    }

    /// Registers a variable and its respective replacement value to this label.
    pub fn set_variable(&self, var: &str, value: &str) {
        self.variables.borrow_mut().put(var.to_uppercase(), value.to_string());
    }

    /// Registers a set of variables and their respective replacement values to this label.
    pub fn set_variables(&self, variable_map: &ObjectMap<String, String>) {
        let mut variables = self.variables.borrow_mut();
        variables.clear();
        variable_map.each(|key, val| {
            variables.put(key.to_uppercase(), val.clone());
        });
    }

    /// Removes all variables from this label.
    pub fn clear_variables(&self) {
        self.variables.borrow_mut().clear();
    }

    /// The color of a glyph run of the layout (`glyph.run.color`).
    pub fn run_color(&self, run: Option<usize>) -> Color {
        let run = run.unwrap_or_else(|| panic!("NullPointerException: glyph.run is null"));
        self.label.layout.borrow().runs.get(run as i32).color
    }

    /// `((FGlyph)glyph).color` for a glyph of the layout (None if it is not one of this label's glyphs or has no color).
    pub fn glyph_color(&self, glyph: &arc_core::graphics::g2d::font::GlyphRef) -> Option<Color> {
        self.glyph_cache.borrow().iter().find(|g| Rc::ptr_eq(&g.glyph, glyph)).and_then(|g| g.color)
    }

    pub fn act(this: &dyn Element, delta: f32) {
        (Label::VT.act)(this, delta);
        let s = Self::f(this);

        // Force token parsing
        if !s.parsed.get() {
            s.parse_tokens();
        }

        // Update cooldown and process char progression
        if s.skipping.get() || (!s.ended.get() && !s.paused.get()) {
            let progress = s.skipping.get() || {
                s.char_cooldown.set(s.char_cooldown.get() - delta);
                s.char_cooldown.get() < 0.0
            };
            if progress {
                s.process_char_progression();
            }
        }

        // Restore glyph offsets
        if !s.active_effects.borrow().is_empty() {
            let offsets = s.offset_cache.borrow();
            for (i, glyph) in s.glyph_cache.borrow().iter().enumerate() {
                let mut g = glyph.glyph.borrow_mut();
                g.xoffset = offsets[i * 2];
                g.yoffset = offsets[i * 2 + 1];
            }
        }

        // Apply effects
        if !s.ignoring_effects.get() {
            let mut i = s.active_effects.borrow().len() as i32 - 1;
            while i >= 0 {
                let effect = s.active_effects.borrow()[i as usize].clone();
                effect.borrow_mut().update(delta);
                let (start, end) = {
                    let e = effect.borrow();
                    let b = e.base();
                    (b.index_start, if b.index_end >= 0 { b.index_end } else { s.glyph_char_index.get() })
                };

                // If effect is finished, remove it
                if effect.borrow().is_finished() {
                    s.active_effects.borrow_mut().remove(i as usize);
                    i -= 1;
                    continue;
                }

                // Apply effect to glyph
                let mut j = start.max(0);
                let mut cache = s.glyph_cache.borrow_mut();
                while j <= s.glyph_char_index.get() && j <= end && (j as usize) < cache.len() {
                    effect.borrow_mut().apply(s, &mut cache[j as usize], j, delta);
                    j += 1;
                }
                i -= 1;
            }
        }
    }

    /// Proccess char progression according to current cooldown and process all tokens in the current index.
    fn process_char_progression(&self) {
        // Keep a counter of how many chars we're processing in this tick.
        let mut char_counter = 0;

        // Process chars while there's room for it
        while self.skipping.get() || self.char_cooldown.get() < 0.0 {
            // Apply compensation to glyph index, if any
            if self.glyph_char_compensation.get() != 0 {
                if self.glyph_char_compensation.get() > 0 {
                    self.glyph_char_index.set(self.glyph_char_index.get() + 1);
                    self.glyph_char_compensation.set(self.glyph_char_compensation.get() - 1);
                } else {
                    self.glyph_char_index.set(self.glyph_char_index.get() - 1);
                    self.glyph_char_compensation.set(self.glyph_char_compensation.get() + 1);
                }

                // Increment cooldown and wait for it
                self.char_cooldown.set(self.char_cooldown.get() + self.text_speed.get());
                continue;
            }

            // Increase raw char index
            self.raw_char_index.set(self.raw_char_index.get() + 1);

            // Get next character and calculate cooldown increment
            let mut primitive_char = 0u16; // Null character by default
            {
                let cache = self.glyph_cache.borrow();
                if !cache.is_empty() {
                    let safe_index = Mathf::clamp_int(self.glyph_char_index.get() + 1, 0, cache.len() as i32 - 1);
                    primitive_char = cache[safe_index as usize].glyph.borrow().id as u16;
                    let interval_multiplier = FConfig::with(|c| c.interval_multipliers_by_char.get_or(&primitive_char, 1.0));
                    self.char_cooldown.set(self.char_cooldown.get() + self.text_speed.get() * interval_multiplier);
                }
            }

            // If char progression is finished, or if text is empty, notify listener and abort routine
            let text_len = self.label.text.borrow().len() as i32;
            if text_len == 0 || self.raw_char_index.get() >= text_len {
                if !self.ended.get() {
                    self.ended.set(true);
                    self.skipping.set(false);
                    if let Some(listener) = self.get_typing_listener() {
                        listener.end();
                    }
                }
                return;
            }

            // Detect layout line breaks
            let mut is_layout_line_break = false;
            {
                let mut breaks = self.layout_line_breaks.borrow_mut();
                if let Some(pos) = breaks.iter().position(|&b| b == self.glyph_char_index.get()) {
                    breaks.remove(pos);
                    is_layout_line_break = true;
                }
            }

            // Increase glyph char index for all characters, except new lines.
            if self.raw_char_index.get() >= 0 && primitive_char != b'\n' as u16 && !is_layout_line_break {
                self.glyph_char_index.set(self.glyph_char_index.get() + 1);
            }

            // Process tokens according to the current index
            loop {
                let entry = {
                    let mut entries = self.token_entries.borrow_mut();
                    if entries.last().is_none_or(|e| e.index != self.raw_char_index.get()) {
                        break;
                    }
                    entries.pop().unwrap()
                };
                let token = entry.token.clone();
                let category = entry.category;

                // Process tokens
                match category {
                    TokenCategory::speed => {
                        self.text_speed.set(entry.float_value);
                    }
                    TokenCategory::wait => {
                        self.glyph_char_index.set(self.glyph_char_index.get() - 1);
                        self.glyph_char_compensation.set(self.glyph_char_compensation.get() + 1);
                        self.char_cooldown.set(self.char_cooldown.get() + entry.float_value);
                    }
                    TokenCategory::skip => {
                        if let Some(sv) = &entry.string_value {
                            self.raw_char_index.set(self.raw_char_index.get() + utf16(sv).len() as i32);
                        }
                    }
                    TokenCategory::event => {
                        if !self.ignoring_events.get() {
                            if let Some(listener) = self.get_typing_listener() {
                                listener.event(entry.string_value.as_deref().unwrap_or("null"));
                            }
                        }
                    }
                    TokenCategory::effectStart | TokenCategory::effectEnd => {
                        // Get effect class
                        let is_start = category == TokenCategory::effectStart;

                        // End all effects of the same type
                        for effect in self.active_effects.borrow().iter() {
                            let mut e = effect.borrow_mut();
                            if e.base().index_end < 0 && e.base().end_token.as_deref() == Some(token.as_str()) {
                                e.base_mut().index_end = self.glyph_char_index.get() - 1;
                            }
                        }

                        // Create new effect if necessary
                        if is_start {
                            let effect = entry.effect.clone().unwrap_or_else(|| panic!("NullPointerException: entry.effect is null"));
                            effect.borrow_mut().base_mut().index_start = self.glyph_char_index.get();
                            self.active_effects.borrow_mut().push(effect);
                        }
                    }
                    _ => {}
                }
            }

            // Increment char counter
            char_counter += 1;

            // Break loop if this was our first glyph to prevent glyph issues.
            if self.glyph_char_index.get() == -1 {
                self.char_cooldown.set(self.text_speed.get());
                break;
            }

            // Break loop if enough chars were processed
            char_counter += 1;
            let char_limit = FConfig::with(|c| c.char_limit_per_frame);
            if !self.skipping.get() && char_limit > 0 && char_counter > char_limit {
                self.char_cooldown.set(self.text_speed.get());
                break;
            }
        }
    }

    pub fn remove(this: &dyn Element) -> bool {
        Self::f(this).glyph_cache.borrow_mut().clear();
        (Label::VT.remove)(this)
    }

    pub fn layout(this: &dyn Element) {
        let s = Self::f(this);
        // --- SUPERCLASS IMPLEMENTATION (but with accessible getters instead) ---
        let text = s.label.get_text_units();
        let line_align = s.label.get_line_align();
        let label_align = s.label.get_label_align();
        let style = s.label.get_style().unwrap();

        let font = s.label.cache.borrow().as_ref().unwrap().get_font();
        let old_scale_x = font.get_scale_x();
        let old_scale_y = font.get_scale_y();
        let font_scale_changed = s.label.font_scale_changed.get();
        if font_scale_changed {
            font.get_data().set_scale_xy(s.label.get_font_scale_x(), s.label.get_font_scale_y());
        }

        let ellipsis = s.label.ellipsis.borrow().clone();
        let wrap = s.label.wrap.get() && ellipsis.is_none();
        if wrap {
            let pref_height = this.get_pref_height();
            if pref_height != s.label.last_pref_height.get() {
                s.label.last_pref_height.set(pref_height);
                this.invalidate_hierarchy();
            }
        }

        let mut width = this.get_width();
        let mut height = this.get_height();
        let mut x = 0.0f32;
        let mut y = 0.0f32;
        if let Some(background) = &style.background {
            x = background.get_left_width();
            y = background.get_bottom_height();
            width -= background.get_left_width() + background.get_right_width();
            height -= background.get_bottom_height() + background.get_top_height();
        }

        let text_height;
        // if(wrap || text.indexOf("\n") != -1)
        {
            // If the text can span multiple lines, determine the text's actual size so it can be aligned within the label.
            let mut layout = s.label.layout.borrow_mut();
            layout.set_text_units(&font, &text, 0, text.len() as i32, &Color::white, width, line_align, wrap, ellipsis.as_deref());
            let text_width = layout.width;
            text_height = layout.height;

            if (label_align & Align::left) == 0 {
                if (label_align & Align::right) != 0 {
                    x += width - text_width;
                } else {
                    x += (width - text_width) / 2.0;
                }
            }
        }

        let style_font = style.font.clone().unwrap();
        if (label_align & Align::top) != 0 {
            y += if font.is_flipped() { 0.0 } else { height - text_height };
            y += style_font.get_descent();
        } else if (label_align & Align::bottom) != 0 {
            y += if font.is_flipped() { height - text_height } else { 0.0 };
            y -= style_font.get_descent();
        } else {
            y += (height - text_height) / 2.0;
        }
        if !font.is_flipped() {
            y += text_height;
        }

        // Don't set the layout or cache now, since we progressively update both over time.
        if font_scale_changed {
            font.get_data().set_scale_xy(old_scale_x, old_scale_y);
        }

        // --- END OF SUPERCLASS IMPLEMENTATION ---

        // Store coordinates passed to FontCache
        s.last_layout_x.set(x);
        s.last_layout_y.set(y);

        // Perform cache layout operation, where the magic happens
        s.glyph_cache.borrow_mut().clear();
        s.layout_cache();
    }

    /// Reallocate glyph clones according to the updated `GlyphLayout`. This should only be called when the text or the
    /// layout changes.
    fn layout_cache(&self) {
        let mut layout = self.label.layout.borrow_mut();
        let font_scale_x = self.label.get_font_scale_x();
        let font_scale_y = self.label.get_font_scale_y();

        // Reset layout line breaks
        let mut line_breaks = self.layout_line_breaks.borrow_mut();
        line_breaks.clear();

        // Store GlyphRun sizes and count how many glyphs we have
        let mut glyph_count = 0;
        {
            let mut capacities = self.glyph_run_capacities.borrow_mut();
            capacities.clear();
            for run in layout.runs.iter() {
                capacities.push(run.glyphs.size());
                glyph_count += run.glyphs.size();
            }
        }

        // Make sure our cache array can hold all glyphs
        let mut glyph_cache = self.glyph_cache.borrow_mut();
        let mut offset_cache = self.offset_cache.borrow_mut();
        if (glyph_cache.len() as i32) < glyph_count {
            offset_cache.resize((glyph_count * 2) as usize, 0);
        }

        // Clone original glyphs with independent instances
        let mut index = -1i32;
        let mut last_y = 0.0f32;
        for i in 0..layout.runs.size() {
            let run = layout.runs.get_mut(i);
            for j in 0..run.glyphs.size() {
                // Detect and store layout line breaks
                if !Mathf::equal(run.y, last_y) {
                    last_y = run.y;
                    line_breaks.push(index);
                }

                // Increment index
                index += 1;

                // Get original glyph
                let original = run.glyphs.get(j).clone();

                // Get clone glyph
                let mut clone = FGlyph::new();
                clone.set(&original.borrow());
                {
                    let mut g = clone.glyph.borrow_mut();
                    g.width = (g.width as f32 * font_scale_x) as i32;
                    g.height = (g.height as f32 * font_scale_y) as i32;
                    g.xoffset = (g.xoffset as f32 * font_scale_x) as i32;
                    g.yoffset = (g.yoffset as f32 * font_scale_y) as i32;
                }
                clone.run = Some(i as usize);

                // Store offset data
                {
                    let g = clone.glyph.borrow();
                    offset_cache[(index * 2) as usize] = g.xoffset;
                    offset_cache[(index * 2 + 1) as usize] = g.yoffset;
                }

                // Replace glyph in original array
                run.glyphs.set(j, clone.glyph.clone());
                if (index as usize) < glyph_cache.len() {
                    glyph_cache[index as usize] = clone;
                } else {
                    glyph_cache.push(clone);
                }
            }
        }

        // Remove exceeding glyphs from original array
        let mut glyph_countdown = self.glyph_char_index.get();
        for i in 0..layout.runs.size() {
            let glyphs = &mut layout.runs.get_mut(i).glyphs;
            if glyphs.size() < glyph_countdown {
                glyph_countdown -= glyphs.size();
                continue;
            }

            let mut j = 0;
            while j < glyphs.size() {
                if glyph_countdown < 0 {
                    let last = glyphs.size() - 1;
                    glyphs.remove_range(j, last);
                    break;
                }
                glyph_countdown -= 1;
                j += 1;
            }
        }

        // Pass new layout with custom glyphs to FontCache
        self.label.cache.borrow_mut().as_mut().unwrap().set_text_layout(&layout, self.last_layout_x.get(), self.last_layout_y.get());
    }

    /// Adds cached glyphs to the active FontCache as the char index progresses.
    fn add_missing_glyphs(&self) {
        // Add additional glyphs to layout array, if any
        let mut glyph_left = self.glyph_char_index.get() - self.cached_glyph_char_index.get();
        if glyph_left < 1 {
            return;
        }

        let mut chars = Vec::new();
        {
            // Get runs
            let mut layout = self.label.layout.borrow_mut();
            let capacities = self.glyph_run_capacities.borrow();
            let mut glyph_cache = self.glyph_cache.borrow_mut();

            // Iterate through GlyphRuns to find the next glyph spot
            let mut glyph_count = 0;
            for (run_index, &run_capacity) in capacities.iter().enumerate() {
                if (glyph_count + run_capacity) < self.cached_glyph_char_index.get() {
                    glyph_count += run_capacity;
                    continue;
                }

                // Get run and increase glyphCount up to its current size
                let glyphs = &mut layout.runs.get_mut(run_index as i32).glyphs;
                glyph_count += glyphs.size();

                // Next glyphs go here
                while glyph_left > 0 {
                    // Skip run if this one is full
                    let run_size = glyphs.size();
                    if run_capacity == run_size {
                        break;
                    }

                    // Put new glyph to this run
                    self.cached_glyph_char_index.set(self.cached_glyph_char_index.get() + 1);
                    let glyph = &mut glyph_cache[self.cached_glyph_char_index.get() as usize];
                    glyphs.add(glyph.glyph.clone());

                    // Cache glyph's vertex index
                    glyph.internal_index = glyph_count;

                    // Advance glyph count
                    glyph_count += 1;
                    glyph_left -= 1;

                    // Notify listener about char progression
                    chars.push(glyph.glyph.borrow().id as u16);
                }
            }
        }

        if let Some(listener) = self.get_typing_listener() {
            for c in chars {
                listener.on_char(c);
            }
        }
    }

    pub fn draw(this: &dyn Element) {
        this.validate();
        let s = Self::f(this);
        s.add_missing_glyphs();

        // Update cache with new glyphs
        {
            let layout = s.label.layout.borrow();
            let mut cache = s.label.cache.borrow_mut();
            let cache = cache.as_mut().unwrap();
            cache.set_text_layout(&layout, s.last_layout_x.get(), s.last_layout_y.get());

            // Tint glyphs
            for glyph in s.glyph_cache.borrow().iter() {
                if glyph.internal_index >= 0 {
                    if let Some(color) = &glyph.color {
                        cache.set_colors_range(color, glyph.internal_index, glyph.internal_index + 1);
                    }
                }
            }
        }

        (Label::VT.draw)(this);
    }
}
