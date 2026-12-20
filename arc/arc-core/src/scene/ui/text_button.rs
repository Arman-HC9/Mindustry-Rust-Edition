// port of: Arc-160.8/arc-core/src/arc/scene/ui/TextButton.java

//! A button with a child `Label` to display text.
//! @author Nathan Sweet

use std::cell::RefCell;
use std::rc::Rc;

use super::button::{Button, ButtonStyle};
use super::label::{Label, LabelStyle};
use super::layout::cell::Cell;
use crate::core::Core;
use crate::graphics::color::Color;
use crate::graphics::g2d::font::Font;
use crate::scene::element::{new_element, Element, ElementExt, ElementVt};
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;
use crate::util::align::Align;

/// The style for a text button, see `TextButton`.
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct TextButtonStyle {
    pub button: ButtonStyle,
    pub font: Option<Rc<Font>>,
    /// Optional.
    pub font_color: Option<Color>,
    pub down_font_color: Option<Color>,
    pub over_font_color: Option<Color>,
    pub checked_font_color: Option<Color>,
    pub checked_over_font_color: Option<Color>,
    pub disabled_font_color: Option<Color>,
}

impl Style for TextButtonStyle {}

impl TextButtonStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TextButtonStyle(Drawable up, Drawable down, Drawable checked, Font font)`
    pub fn new_drawables(up: Option<DrawableRef>, down: Option<DrawableRef>, checked: Option<DrawableRef>, font: Option<Rc<Font>>) -> Self {
        TextButtonStyle { button: ButtonStyle::new_drawables(up, down, checked), font, ..Self::default() }
    }

    /// `TextButtonStyle(TextButtonStyle style)` (the Java copy puts `checkedOverFontColor` into `checkedFontColor` and leaves
    /// `checkedOverFontColor` null)
    pub fn copy(style: &TextButtonStyle) -> Self {
        let mut s = TextButtonStyle {
            button: style.button.clone(),
            font: style.font.clone(),
            font_color: style.font_color,
            down_font_color: style.down_font_color,
            over_font_color: style.over_font_color,
            checked_font_color: style.checked_font_color,
            checked_over_font_color: None,
            disabled_font_color: style.disabled_font_color,
        };
        if style.checked_over_font_color.is_some() {
            s.checked_font_color = style.checked_over_font_color;
        }
        s
    }
}

impl std::ops::Deref for TextButtonStyle {
    type Target = ButtonStyle;

    fn deref(&self) -> &ButtonStyle {
        &self.button
    }
}

impl std::ops::DerefMut for TextButtonStyle {
    fn deref_mut(&mut self) -> &mut ButtonStyle {
        &mut self.button
    }
}

pub struct TextButton {
    pub button: Button,
    label: RefCell<Option<Rc<Label>>>,
    style: RefCell<Option<Rc<TextButtonStyle>>>,
}

impl TextButton {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.TextButton", draw: Self::draw, ..Button::VT };

    pub fn new_part() -> TextButton {
        TextButton { button: Button::new_part(), label: RefCell::new(None), style: RefCell::new(None) }
    }

    /// The body of `TextButton(String text, TextButtonStyle style)`. A `CheckBox` passes its own style (not copied).
    pub fn init(this: &dyn Element, text: &str, style: Rc<TextButtonStyle>, copy: bool) {
        Button::init(this);
        let s = Self::tb(this);
        s.set_style(if copy { Rc::new(TextButtonStyle::copy(&style)) } else { style.clone() });
        *s.style.borrow_mut() = Some(style.clone());

        let label = Label::new_style(Some(text), Some(&LabelStyle::new_font(style.font.clone(), style.font_color)));
        label.set_alignment(Align::center);
        *s.label.borrow_mut() = Some(label.clone());

        s.button.add(label).grow().wrap();
        this.set_size(this.get_pref_width(), this.get_pref_height());
    }

    /// `new TextButton(String text)` (the scene's default `TextButtonStyle`)
    pub fn new(text: &str) -> Rc<TextButton> {
        Self::new_style(text, Core::scene().get_style::<TextButtonStyle>())
    }

    /// `new TextButton(String text, TextButtonStyle style)`
    pub fn new_style(text: &str, style: Rc<TextButtonStyle>) -> Rc<TextButton> {
        let b = new_element(TextButton::new_part());
        Self::init(&*b, text, style, true);
        b
    }

    pub(crate) fn tb(this: &dyn Element) -> &TextButton {
        this.find_class::<TextButton>().unwrap()
    }

    pub fn get_style(&self) -> Rc<TextButtonStyle> {
        self.style.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: style is null"))
    }

    pub fn set_style(&self, style: Rc<TextButtonStyle>) {
        self.button.set_style(Rc::new(style.button.clone()));
        *self.style.borrow_mut() = Some(style.clone());

        if let Some(label) = self.label.borrow().clone() {
            let mut label_style = label.get_style().as_deref().cloned().unwrap_or_default();
            label_style.font = style.font.clone();
            label_style.font_color = style.font_color;
            label.set_style(Rc::new(label_style));
        }
    }

    pub fn draw(this: &dyn Element) {
        let s = Self::tb(this);
        let style = s.get_style();
        let b = &s.button;
        let font_color = if this.disabled() && style.disabled_font_color.is_some() {
            style.disabled_font_color
        } else if b.is_pressed() && style.down_font_color.is_some() {
            style.down_font_color
        } else if b.is_checked.get() && style.checked_font_color.is_some() {
            if b.is_over() && style.checked_over_font_color.is_some() { style.checked_over_font_color } else { style.checked_font_color }
        } else if b.is_over() && style.over_font_color.is_some() {
            style.over_font_color
        } else {
            style.font_color
        };
        if let Some(c) = font_color {
            s.get_label().set_style_font_color(Some(c));
        }
        Button::draw(this);
    }

    pub fn get_label(&self) -> Rc<Label> {
        self.label.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: label is null"))
    }

    pub fn get_label_cell(&self) -> Option<Cell<Label>> {
        self.button.get_cell(&*self.get_label()).map(Cell::from_data)
    }

    pub fn get_text(&self) -> String {
        self.get_label().get_text()
    }

    pub fn set_text(&self, text: &str) {
        self.get_label().set_text(text);
    }
}

crate::impl_element!(TextButton, button, TextButton::VT);

impl std::ops::Deref for TextButton {
    type Target = Button;

    fn deref(&self) -> &Button {
        &self.button
    }
}
