// port of: Arc-160.8/arc-core/src/arc/scene/ui/CheckBox.java

//! A checkbox is a button that contains an image indicating the checked or unchecked state and a label.
//! @author Nathan Sweet

use std::cell::RefCell;
use std::rc::Rc;

use super::image::Image;
use super::layout::cell::Cell;
use super::text_button::{TextButton, TextButtonStyle};
use crate::core::Core;
use crate::scene::element::{new_element, Element, ElementExt, ElementVt};
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;
use crate::util::align::Align;
use crate::util::scaling::Scaling;

/// The style for a select box, see `CheckBox`.
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct CheckBoxStyle {
    pub text: TextButtonStyle,
    pub checkbox_on: Option<DrawableRef>,
    pub checkbox_off: Option<DrawableRef>,
    /// Optional.
    pub checkbox_over: Option<DrawableRef>,
    pub checkbox_on_disabled: Option<DrawableRef>,
    pub checkbox_off_disabled: Option<DrawableRef>,
    pub checkbox_on_over: Option<DrawableRef>,
}

impl Style for CheckBoxStyle {}

impl std::ops::Deref for CheckBoxStyle {
    type Target = TextButtonStyle;

    fn deref(&self) -> &TextButtonStyle {
        &self.text
    }
}

impl std::ops::DerefMut for CheckBoxStyle {
    fn deref_mut(&mut self) -> &mut TextButtonStyle {
        &mut self.text
    }
}

pub struct CheckBox {
    pub text_button: TextButton,
    image: RefCell<Option<Rc<Image>>>,
    image_cell: RefCell<Option<Cell<Image>>>,
    style: RefCell<Option<Rc<CheckBoxStyle>>>,
}

impl CheckBox {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.CheckBox", draw: Self::draw, ..TextButton::VT };

    /// `new CheckBox(String text)` (the scene's default `CheckBoxStyle`)
    pub fn new(text: &str) -> Rc<CheckBox> {
        Self::new_style(text, Core::scene().get_style::<CheckBoxStyle>())
    }

    /// `new CheckBox(String text, CheckBoxStyle style)`
    pub fn new_style(text: &str, style: Rc<CheckBoxStyle>) -> Rc<CheckBox> {
        let c = new_element(CheckBox { text_button: TextButton::new_part(), image: RefCell::new(None), image_cell: RefCell::new(None), style: RefCell::new(None) });
        *c.style.borrow_mut() = Some(style.clone());
        TextButton::init(&*c, text, Rc::new(style.text.clone()), false);
        c.clear_children();
        let label = c.text_button.get_label();
        let image = Image::new_scaling(style.checkbox_off.clone(), Scaling::stretch);
        *c.image.borrow_mut() = Some(image.clone());
        *c.image_cell.borrow_mut() = Some(c.text_button.button.add(image));
        c.text_button.button.add(label.clone()).pad_left(4.0).get().set_wrap(false);
        label.set_alignment(Align::left);
        c.set_size(c.get_pref_width(), c.get_pref_height());
        c
    }

    pub fn get_style(&self) -> Rc<CheckBoxStyle> {
        self.style.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: style is null"))
    }

    pub fn set_style(&self, style: Rc<CheckBoxStyle>) {
        self.text_button.set_style(Rc::new(style.text.clone()));
        *self.style.borrow_mut() = Some(style);
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<CheckBox>().unwrap();
        let style = s.get_style();
        let b = &s.text_button.button;
        let mut checkbox = None;
        if this.disabled() {
            checkbox = if b.is_checked.get() && style.checkbox_on_disabled.is_some() { style.checkbox_on_disabled.clone() } else { style.checkbox_off_disabled.clone() };
        }
        if checkbox.is_none() {
            checkbox = if b.is_checked.get() && b.is_over() && style.checkbox_on_over.is_some() {
                style.checkbox_on_over.clone()
            } else if b.is_checked.get() && style.checkbox_on.is_some() {
                style.checkbox_on.clone()
            } else if b.is_over() && style.checkbox_over.is_some() && !this.disabled() {
                style.checkbox_over.clone()
            } else {
                style.checkbox_off.clone()
            };
        }
        s.get_image().set_drawable(checkbox);
        TextButton::draw(this);
    }

    pub fn get_image(&self) -> Rc<Image> {
        self.image.borrow().clone().unwrap()
    }

    pub fn get_image_cell(&self) -> Cell<Image> {
        self.image_cell.borrow().clone().unwrap()
    }
}

crate::impl_element!(CheckBox, text_button, CheckBox::VT);

impl std::ops::Deref for CheckBox {
    type Target = TextButton;

    fn deref(&self) -> &TextButton {
        &self.text_button
    }
}
