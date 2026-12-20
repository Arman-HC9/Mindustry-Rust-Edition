// port of: Arc-160.8/arc-core/src/arc/scene/ui/Label.java

//! A text label, with optional word wrapping.
//!
//! The preferred size of the label is determined by the actual text bounds, unless `setWrap(boolean) word wrap` is
//! enabled.
//! @author Nathan Sweet
//!
//! Port notes: the text is UTF-16 (`Vec<u16>`, Java `StringBuilder`); `&str` wrappers convert. Styles are shared `Rc`s, copied
//! where the Java code copies them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::core::Core;
use crate::func::prov::Prov;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::g2d::font::Font;
use crate::graphics::g2d::font_cache::FontCache;
use crate::graphics::g2d::glyph_layout::GlyphLayout;
use crate::math::geom::vec2::Vec2;
use crate::rt::java::{from_utf16, utf16};
use crate::rt::throwable::try_catch;
use crate::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;
use crate::util::align::Align;

thread_local! {
    static PREF_SIZE_LAYOUT: RefCell<GlyphLayout> = RefCell::new(GlyphLayout::new());
}

/// The style for a label, see `Label`.
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct LabelStyle {
    pub font: Option<Rc<Font>>,
    /// Optional.
    pub font_color: Option<Color>,
    /// Optional.
    pub background: Option<DrawableRef>,
}

impl Style for LabelStyle {}

impl LabelStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `LabelStyle(Font font, Color fontColor)`
    pub fn new_font(font: Option<Rc<Font>>, font_color: Option<Color>) -> Self {
        LabelStyle { font, font_color, background: None }
    }

    /// `LabelStyle(LabelStyle style)` (the font color is copied)
    pub fn copy(style: &LabelStyle) -> Self {
        style.clone()
    }
}

/// A subclass override of `Label.setText(CharSequence)`.
pub type SetTextHook = fn(&dyn Element, &str);

pub struct Label {
    pub element: BaseElement,
    pub layout: RefCell<GlyphLayout>,
    pub pref_size: Cell<Vec2>,
    pub text: RefCell<Vec<u16>>,
    pub style: RefCell<Option<Rc<LabelStyle>>>,
    pub cache: RefCell<Option<FontCache>>,
    pub label_align: Cell<i32>,
    pub line_align: Cell<i32>,
    pub wrap: Cell<bool>,
    pub wrap_fit: Cell<bool>,
    pub last_pref_height: Cell<f32>,
    pub pref_size_invalid: Cell<bool>,
    pub font_scale_x: Cell<f32>,
    pub font_scale_y: Cell<f32>,
    pub font_scale_changed: Cell<bool>,
    pub ellipsis: RefCell<Option<Vec<u16>>>,
    /// `setText(CharSequence)` overridden by a subclass (FLabel); `None` = [`Label::set_text_base`].
    pub set_text_hook: Cell<Option<SetTextHook>>,
}

impl Label {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.Label",
        invalidate: Self::invalidate,
        layout: Self::layout,
        draw: Self::draw,
        get_min_width: Self::get_min_width,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        to_string: Self::to_string,
        ..BaseElement::VT
    };

    /// The fields of a new label (the constructor body is [`Label::init`]).
    pub fn new_part() -> Label {
        Label {
            element: BaseElement::new(),
            layout: RefCell::new(GlyphLayout::new()),
            pref_size: Cell::new(Vec2::new(0.0, 0.0)),
            text: RefCell::new(Vec::new()),
            style: RefCell::new(None),
            cache: RefCell::new(None),
            label_align: Cell::new(Align::left),
            line_align: Cell::new(Align::left),
            wrap: Cell::new(false),
            wrap_fit: Cell::new(false),
            last_pref_height: Cell::new(0.0),
            pref_size_invalid: Cell::new(true),
            font_scale_x: Cell::new(1.0),
            font_scale_y: Cell::new(1.0),
            font_scale_changed: Cell::new(false),
            ellipsis: RefCell::new(None),
            set_text_hook: Cell::new(None),
        }
    }

    /// The body of the constructor `Label(CharSequence text, LabelStyle style)`.
    pub fn init(this: &dyn Element, text: Option<&str>, style: Option<&LabelStyle>) {
        let s = Self::l(this);
        let Some(style) = style else {
            *s.text.borrow_mut() = text.map(utf16).unwrap_or_else(|| utf16("null"));
            return;
        };
        s.set_style(Rc::new(LabelStyle::copy(style)));
        if let Some(text) = text {
            s.set_text(text);
        }
        if text.is_some_and(|t| !t.is_empty()) {
            this.set_size(this.get_pref_width(), this.get_pref_height());
        }
    }

    /// `new Label(Prov<CharSequence> sup)`: the text is updated from `sup` every frame.
    pub fn new_prov(sup: Prov<String>) -> Rc<Label> {
        let style = Core::scene().get_style::<LabelStyle>();
        let label = new_element(Label::new_part());
        Self::init(&*label, Some(""), Some(&LabelStyle::copy(&style)));
        label.set_text_prov(sup.clone());
        let _ = try_catch(|| label.set_text(&sup()));
        label
    }

    /// `new Label(CharSequence text)` (with the scene's default `LabelStyle`)
    pub fn new(text: &str) -> Rc<Label> {
        let style = Core::scene().get_style::<LabelStyle>();
        Self::new_style(Some(text), Some(&style))
    }

    /// `new Label(CharSequence text, LabelStyle style)`
    pub fn new_style(text: Option<&str>, style: Option<&LabelStyle>) -> Rc<Label> {
        let label = new_element(Label::new_part());
        Self::init(&*label, text, style);
        label
    }

    pub fn l(this: &dyn Element) -> &Label {
        this.find_class::<Label>().unwrap()
    }

    pub fn get_style(&self) -> Option<Rc<LabelStyle>> {
        self.style.borrow().clone()
    }

    /// Sets the style. Passing the same style recomputes the size.
    pub fn set_style(&self, style: Rc<LabelStyle>) {
        let font = style.font.clone().unwrap_or_else(|| panic!("IllegalArgumentException: Missing LabelStyle font."));
        *self.style.borrow_mut() = Some(style);
        *self.cache.borrow_mut() = Some(font.new_font_cache());
        self.self_ref().invalidate_hierarchy();
    }

    /// Java code mutating `getStyle().fontColor` of the label's own style object (no invalidation).
    pub fn set_style_font_color(&self, font_color: Option<Color>) {
        let mut style = self.style.borrow().as_deref().cloned().unwrap_or_default();
        style.font_color = font_color;
        *self.style.borrow_mut() = Some(Rc::new(style));
    }

    /// `setText(Prov<CharSequence> sup)`: sets the text every frame.
    pub fn set_text_prov(&self, sup: Prov<String>) {
        let weak = std::rc::Rc::downgrade(&self.self_ref());
        self.self_ref().update(Rc::new(move || {
            if let Some(e) = weak.upgrade() {
                Self::l(&*e).set_text(&sup());
            }
        }));
    }

    fn set_text_internal(&self, new_text: &[u16]) {
        if self.text_equals_units(new_text) {
            return;
        }
        *self.text.borrow_mut() = new_text.to_vec();
        self.self_ref().invalidate_hierarchy();
    }

    pub fn text_equals_units(&self, other: &[u16]) -> bool {
        *self.text.borrow() == other
    }

    /// `textEquals(CharSequence other)`
    pub fn text_equals(&self, other: &str) -> bool {
        self.text_equals_units(&utf16(other))
    }

    /// The text (Java `getText()`).
    pub fn get_text(&self) -> String {
        from_utf16(&self.text.borrow())
    }

    pub fn get_text_units(&self) -> Vec<u16> {
        self.text.borrow().clone()
    }

    /// `setText(CharSequence newText)` (virtual: a subclass may override it through `set_text_hook`).
    pub fn set_text(&self, new_text: &str) {
        match self.set_text_hook.get() {
            Some(hook) => hook(&*self.self_ref(), new_text),
            None => self.set_text_base(new_text),
        }
    }

    /// `Label.setText(CharSequence newText)`: a text starting with `$` or `@` is a bundle key.
    pub fn set_text_base(&self, new_text: &str) {
        if !new_text.is_empty() && (new_text.starts_with('$') || new_text.starts_with('@')) {
            let out = &new_text[1..];
            self.set_text_internal(&utf16(&Core::bundle().get_or(out, new_text)));
        } else {
            self.set_text_internal(&utf16(new_text));
        }
    }

    pub fn invalidate(this: &dyn Element) {
        BaseElement::invalidate(this);
        Self::l(this).pref_size_invalid.set(true);
    }

    fn font(&self) -> Option<Rc<Font>> {
        self.cache.borrow().as_ref().map(|c| c.get_font())
    }

    fn scale_and_compute_pref_size(&self, this: &dyn Element) {
        let Some(font) = self.font() else { return };
        let old_scale_x = font.get_scale_x();
        let old_scale_y = font.get_scale_y();
        if self.font_scale_changed.get() {
            font.get_data().set_scale_xy(self.font_scale_x.get(), self.font_scale_y.get());
        }

        self.compute_pref_size(this, &font);

        if self.font_scale_changed.get() {
            font.get_data().set_scale_xy(old_scale_x, old_scale_y);
        }
    }

    fn compute_pref_size(&self, this: &dyn Element, font: &Font) {
        self.pref_size_invalid.set(false);
        let text = self.text.borrow().clone();
        let style = self.style.borrow().clone().unwrap();
        let ellipsis = self.ellipsis.borrow().clone();
        let size = PREF_SIZE_LAYOUT.with(|l| {
            let mut l = l.borrow_mut();
            if self.wrap.get() && ellipsis.is_none() {
                let mut width = this.get_width();
                if let Some(bg) = &style.background {
                    width -= bg.get_left_width() + bg.get_right_width();
                }
                l.set_text_units(font, &text, 0, text.len() as i32, &Color::white, width, Align::left, true, None);
            } else {
                l.set_text_units(font, &text, 0, text.len() as i32, &Color::white, this.base().width.get(), self.line_align.get(), self.wrap.get(), ellipsis.as_deref());
            }
            Vec2::new(l.width, l.height)
        });
        self.pref_size.set(size);
    }

    pub fn layout(this: &dyn Element) {
        let s = Self::l(this);
        let Some(font) = s.font() else { return };
        let old_scale_x = font.get_scale_x();
        let old_scale_y = font.get_scale_y();
        if s.font_scale_changed.get() {
            font.get_data().set_scale_xy(s.font_scale_x.get(), s.font_scale_y.get());
        }

        let ellipsis = s.ellipsis.borrow().clone();
        let wrap = s.wrap.get() && ellipsis.is_none();
        if wrap {
            let pref_height = this.get_pref_height();
            if pref_height != s.last_pref_height.get() {
                s.last_pref_height.set(pref_height);
                this.invalidate_hierarchy();
            }
        }

        let mut width = this.get_width();
        let mut height = this.get_height();
        let style = s.style.borrow().clone().unwrap();
        let mut x = 0.0f32;
        let mut y = 0.0f32;
        if let Some(background) = &style.background {
            x = background.get_left_width();
            y = background.get_bottom_height();
            width -= background.get_left_width() + background.get_right_width();
            height -= background.get_bottom_height() + background.get_top_height();
        }

        let text = s.text.borrow().clone();
        let line_align = s.line_align.get();
        let label_align = s.label_align.get();
        let text_width;
        let text_height;
        if wrap || text.contains(&(b'\n' as u16)) {
            // If the text can span multiple lines, determine the text's actual size so it can be aligned within the label.
            let mut layout = s.layout.borrow_mut();
            layout.set_text_units(&font, &text, 0, text.len() as i32, &Color::white, width, line_align, wrap, ellipsis.as_deref());
            text_width = layout.width;
            text_height = layout.height;

            if (label_align & Align::left) == 0 {
                if (label_align & Align::right) != 0 {
                    x += width - text_width;
                } else {
                    x += (width - text_width) / 2.0;
                }
            }
        } else {
            text_width = width;
            text_height = font.get_data().cap_height;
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

        {
            let mut layout = s.layout.borrow_mut();
            layout.set_text_units(&font, &text, 0, text.len() as i32, &Color::white, text_width, line_align, wrap, ellipsis.as_deref());
            s.cache.borrow_mut().as_mut().unwrap().set_text_layout(&layout, x, y);
        }

        if s.font_scale_changed.get() {
            font.get_data().set_scale_xy(old_scale_x, old_scale_y);
        }
    }

    pub fn draw(this: &dyn Element) {
        this.validate();
        let s = Self::l(this);
        let b = this.base();
        let mut color = b.color.get();
        color.a *= b.parent_alpha.get();
        let style = s.style.borrow().clone().unwrap();
        if let Some(background) = &style.background {
            Draw::color_rgba(color.r, color.g, color.b, color.a);
            background.draw(b.x.get(), b.y.get(), b.width.get(), b.height.get());
        }
        if let Some(font_color) = &style.font_color {
            color.mul(font_color);
        }
        let mut cache = s.cache.borrow_mut();
        let cache = cache.as_mut().unwrap();
        cache.tint(&color);
        cache.set_position(b.x.get(), b.y.get());
        cache.draw();
    }

    pub fn get_min_width(this: &dyn Element) -> f32 {
        //wrapped labels don't use their 'pref' width as their min width, as that would be the incorrect, unwrapped width
        if Self::l(this).wrap.get() {
            0.0
        } else {
            BaseElement::get_min_width(this)
        }
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        let s = Self::l(this);
        let Some(style) = s.style.borrow().clone() else { return 0.0 };
        if s.wrap.get() && s.wrap_fit.get() {
            return 0.0;
        }
        if s.pref_size_invalid.get() {
            s.scale_and_compute_pref_size(this);
        }
        let mut width = s.pref_size.get().x;
        if let Some(background) = &style.background {
            width += background.get_left_width() + background.get_right_width();
        }
        width
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let s = Self::l(this);
        let Some(style) = s.style.borrow().clone() else { return 0.0 };
        if s.pref_size_invalid.get() {
            s.scale_and_compute_pref_size(this);
        }
        let font = style.font.clone().unwrap();
        let mut descent_scale_correction = 1.0f32;
        if s.font_scale_changed.get() {
            descent_scale_correction = s.font_scale_y.get() / font.get_scale_y();
        }
        let mut height = s.pref_size.get().y - font.get_descent() * descent_scale_correction * 2.0;
        if let Some(background) = &style.background {
            height += background.get_top_height() + background.get_bottom_height();
        }
        height
    }

    pub fn get_glyph_layout(&self) -> std::cell::Ref<'_, GlyphLayout> {
        self.layout.borrow()
    }

    /// If false, the text will only wrap where it contains newlines (\n). The preferred size of the label will be the text
    /// bounds. If true, the text will word wrap using the width of the label. The preferred width of the label will be 0, it
    /// is expected that something external will set the width of the label. Wrapping will not occur when ellipsis is
    /// enabled. Default is false.
    ///
    /// When wrap is enabled, the label's preferred height depends on the width of the label. In some cases the parent of the
    /// label will need to layout twice: once to set the width of the label and a second time to adjust to the label's new
    /// preferred height.
    pub fn set_wrap(&self, wrap: bool) {
        self.set_wrap_fit(wrap, false);
    }

    /// `setWrap(boolean wrap, boolean wrapFit)`
    pub fn set_wrap_fit(&self, wrap: bool, wrap_fit: bool) {
        self.wrap.set(wrap);
        self.wrap_fit.set(wrap_fit);
        self.self_ref().invalidate_hierarchy();
    }

    pub fn get_label_align(&self) -> i32 {
        self.label_align.get()
    }

    pub fn get_line_align(&self) -> i32 {
        self.line_align.get()
    }

    /// @param alignment Aligns all the text within the label (default left center) and each line of text horizontally
    /// (default left). (Java: `setAlignment(int alignment)`)
    pub fn set_alignment(&self, alignment: i32) {
        self.set_alignment2(alignment, alignment);
    }

    /// @param labelAlign Aligns all the text within the label (default left center).
    /// @param lineAlign Aligns each line of text horizontally (default left).
    pub fn set_alignment2(&self, label_align: i32, line_align: i32) {
        self.label_align.set(label_align);

        if (line_align & Align::left) != 0 {
            self.line_align.set(Align::left);
        } else if (line_align & Align::right) != 0 {
            self.line_align.set(Align::right);
        } else {
            self.line_align.set(Align::center);
        }

        self.self_ref().invalidate();
    }

    /// `setFontScale(float fontScale)`
    pub fn set_font_scale(&self, font_scale: f32) {
        self.set_font_scale_xy(font_scale, font_scale);
    }

    /// `setFontScale(float fontScaleX, float fontScaleY)`
    pub fn set_font_scale_xy(&self, font_scale_x: f32, font_scale_y: f32) {
        self.font_scale_changed.set(true);
        self.font_scale_x.set(font_scale_x);
        self.font_scale_y.set(font_scale_y);
        self.self_ref().invalidate_hierarchy();
    }

    pub fn get_font_scale_x(&self) -> f32 {
        self.font_scale_x.get()
    }

    pub fn set_font_scale_x(&self, font_scale_x: f32) {
        self.set_font_scale_xy(font_scale_x, self.font_scale_y.get());
    }

    pub fn get_font_scale_y(&self) -> f32 {
        self.font_scale_y.get()
    }

    pub fn set_font_scale_y(&self, font_scale_y: f32) {
        self.set_font_scale_xy(self.font_scale_x.get(), font_scale_y);
    }

    /// When non-null the text will be truncated "..." if it does not fit within the width of the label. Wrapping will not
    /// occur when ellipsis is enabled. Default is false. (Java: `setEllipsis(String ellipsis)`)
    pub fn set_ellipsis_str(&self, ellipsis: Option<&str>) {
        *self.ellipsis.borrow_mut() = ellipsis.map(utf16);
    }

    /// When true the text will be truncated "..." if it does not fit within the width of the label. Wrapping will not occur
    /// when ellipsis is true. Default is false. (Java: `setEllipsis(boolean ellipsis)`)
    pub fn set_ellipsis(&self, ellipsis: bool) {
        *self.ellipsis.borrow_mut() = if ellipsis { Some(utf16("...")) } else { None };
    }

    /// Allows subclasses to access the cache in `draw()`.
    pub fn get_font_cache(&self) -> std::cell::RefMut<'_, Option<FontCache>> {
        self.cache.borrow_mut()
    }

    pub fn to_string(this: &dyn Element) -> String {
        format!("{}: {}", BaseElement::to_string(this), from_utf16(&Self::l(this).text.borrow()))
    }
}

crate::impl_element!(Label, element, Label::VT);
