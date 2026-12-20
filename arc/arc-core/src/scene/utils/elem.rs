// port of: Arc-160.8/arc-core/src/arc/scene/utils/Elem.java

//! Shortcuts to create widgets with a change listener.

use std::rc::Rc;

use crate::func::boolc::Boolc;
use crate::func::cons::Cons;
use crate::graphics::color::Color;
use crate::scene::element::ElementExt;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::ui::check_box::CheckBox;
use crate::scene::ui::image_button::{ImageButton, ImageButtonStyle};
use crate::scene::ui::text_button::{TextButton, TextButtonStyle};
use crate::scene::ui::text_field::TextField;

pub struct Elem;

impl Elem {
    pub fn new_check(text: &str, listener: Option<Boolc>) -> Rc<CheckBox> {
        let button = CheckBox::new(text);
        if let Some(listener) = listener {
            let w = Rc::downgrade(&button);
            button.changed(Rc::new(move || {
                if let Some(b) = w.upgrade() {
                    listener(b.is_checked());
                }
            }));
        }
        button
    }

    pub fn new_button(text: &str, listener: Option<Rc<dyn Fn()>>) -> Rc<TextButton> {
        let button = TextButton::new(text);
        if let Some(listener) = listener {
            button.changed(listener);
        }
        button
    }

    /// `newButton(String text, TextButtonStyle style, Runnable listener)`
    pub fn new_button_style(text: &str, style: Rc<TextButtonStyle>, listener: Option<Rc<dyn Fn()>>) -> Rc<TextButton> {
        let button = TextButton::new_style(text, style);
        if let Some(listener) = listener {
            button.changed(listener);
        }
        button
    }

    pub fn new_image_button(icon: Option<DrawableRef>, listener: Option<Rc<dyn Fn()>>) -> Rc<ImageButton> {
        let button = ImageButton::new_icon(icon);
        if let Some(listener) = listener {
            button.changed(listener);
        }
        button
    }

    /// `newImageButton(Drawable icon, float size, Runnable listener)`
    pub fn new_image_button_size(icon: Option<DrawableRef>, size: f32, listener: Option<Rc<dyn Fn()>>) -> Rc<ImageButton> {
        let button = ImageButton::new_icon(icon);
        button.resize_image(size);
        if let Some(listener) = listener {
            button.changed(listener);
        }
        button
    }

    /// `newImageButton(ImageButtonStyle style, Drawable icon, float size, Runnable listener)`
    pub fn new_image_button_style(style: Rc<ImageButtonStyle>, icon: Option<DrawableRef>, size: f32, listener: Option<Rc<dyn Fn()>>) -> Rc<ImageButton> {
        let button = ImageButton::new_icon_style(icon, style);
        button.resize_image(size);
        if let Some(listener) = listener {
            button.changed(listener);
        }
        button
    }

    /// `newImageButton(Drawable icon, float size, Color color, Runnable listener)`
    pub fn new_image_button_color(icon: Option<DrawableRef>, size: f32, color: Color, listener: Option<Rc<dyn Fn()>>) -> Rc<ImageButton> {
        let button = ImageButton::new_icon(icon);
        button.resize_image(size);
        button.get_image().set_color(&color);
        if let Some(listener) = listener {
            button.changed(listener);
        }
        button
    }

    pub fn new_field(text: Option<&str>, listener: Option<Cons<String>>) -> Rc<TextField> {
        let field = TextField::new(text);
        if let Some(listener) = listener {
            let w = Rc::downgrade(&field);
            field.changed(Rc::new(move || {
                if let Some(f) = w.upgrade() {
                    if f.is_valid() {
                        listener(f.get_text());
                    }
                }
            }));
        }
        field
    }
}
