// port of: Arc-160.8/arc-core/src/arc/scene/ui/ImageButton.java

//! A button with a child `Image` to display an image. This is useful when the button must be larger than the image and
//! the image centered on the button. If the image is the size of the button, a `Button` without any children can be used,
//! where the `Button.ButtonStyle#up`, `Button.ButtonStyle#down`, and `Button.ButtonStyle#checked` nine patches define the
//! image.
//! @author Nathan Sweet

use std::cell::RefCell;
use std::rc::Rc;

use super::button::{Button, ButtonStyle};
use super::image::Image;
use super::layout::cell::Cell;
use crate::core::Core;
use crate::graphics::color::Color;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::style::Style;
use crate::scene::style::texture_region_drawable::TextureRegionDrawable;
use crate::util::scaling::Scaling;

/// The style for an image button, see `ImageButton`.
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct ImageButtonStyle {
    pub button: ButtonStyle,
    /// Optional.
    pub image_up: Option<DrawableRef>,
    pub image_down: Option<DrawableRef>,
    pub image_over: Option<DrawableRef>,
    pub image_checked: Option<DrawableRef>,
    pub image_checked_over: Option<DrawableRef>,
    pub image_disabled: Option<DrawableRef>,
    /// Optional.
    pub image_up_color: Option<Color>,
    pub image_checked_color: Option<Color>,
    pub image_down_color: Option<Color>,
    pub image_over_color: Option<Color>,
    pub image_disabled_color: Option<Color>,
}

impl Style for ImageButtonStyle {}

impl ImageButtonStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ImageButtonStyle(Drawable up, Drawable down, Drawable checked, Drawable imageUp, Drawable imageDown, Drawable imageChecked)`
    pub fn new_drawables(
        up: Option<DrawableRef>,
        down: Option<DrawableRef>,
        checked: Option<DrawableRef>,
        image_up: Option<DrawableRef>,
        image_down: Option<DrawableRef>,
        image_checked: Option<DrawableRef>,
    ) -> Self {
        ImageButtonStyle { button: ButtonStyle::new_drawables(up, down, checked), image_up, image_down, image_checked, ..Self::default() }
    }

    /// `ImageButtonStyle(ImageButtonStyle style)`
    pub fn copy(style: &ImageButtonStyle) -> Self {
        style.clone()
    }
}

impl std::ops::Deref for ImageButtonStyle {
    type Target = ButtonStyle;

    fn deref(&self) -> &ButtonStyle {
        &self.button
    }
}

impl std::ops::DerefMut for ImageButtonStyle {
    fn deref_mut(&mut self) -> &mut ButtonStyle {
        &mut self.button
    }
}

pub struct ImageButton {
    pub button: Button,
    image: RefCell<Option<Rc<Image>>>,
    style: RefCell<Option<Rc<ImageButtonStyle>>>,
}

impl ImageButton {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.ImageButton", draw: Self::draw, ..Button::VT };

    pub fn new_part() -> ImageButton {
        ImageButton { button: Button::new_part(), image: RefCell::new(None), style: RefCell::new(None) }
    }

    /// The body of `ImageButton(ImageButtonStyle style)`.
    pub fn init(this: &dyn Element, style: Rc<ImageButtonStyle>) {
        let s = Self::ib(this);
        // `super(style)`: Button(ButtonStyle) calls the overridden setStyle while `image` is still null.
        crate::scene::ui::layout::table::Table::init(this);
        Button::init_part(this);
        s.set_style(style.clone());
        this.set_size(this.get_pref_width(), this.get_pref_height());

        let image = Image::new();
        image.set_scaling(Scaling::fit);
        *s.image.borrow_mut() = Some(image.clone());
        s.button.add(image);
        s.set_style(style);
        this.set_size(this.get_pref_width(), this.get_pref_height());
    }

    /// `new ImageButton(ImageButtonStyle style)`
    pub fn new_style(style: Rc<ImageButtonStyle>) -> Rc<ImageButton> {
        let b = new_element(ImageButton::new_part());
        Self::init(&*b, style);
        b
    }

    /// `new ImageButton()` (the scene's default `ImageButtonStyle`)
    pub fn new() -> Rc<ImageButton> {
        Self::new_style(Core::scene().get_style::<ImageButtonStyle>())
    }

    /// `new ImageButton(Drawable icon, ImageButtonStyle stylen)`
    pub fn new_icon_style(icon: Option<DrawableRef>, stylen: Rc<ImageButtonStyle>) -> Rc<ImageButton> {
        let b = Self::new_style(stylen.clone());
        let mut style = ImageButtonStyle::copy(&stylen);
        style.image_up = icon;
        b.set_style(Rc::new(style));
        b
    }

    /// `new ImageButton(TextureRegion region)`
    pub fn new_region(region: &TextureRegion) -> Rc<ImageButton> {
        let default = Core::scene().get_style::<ImageButtonStyle>();
        let b = Self::new_style(default.clone());
        let mut style = ImageButtonStyle::copy(&default);
        style.image_up = Some(Rc::new(TextureRegionDrawable::new_region(region)));
        b.set_style(Rc::new(style));
        b
    }

    /// `new ImageButton(TextureRegion region, ImageButtonStyle stylen)`
    pub fn new_region_style(region: &TextureRegion, stylen: Rc<ImageButtonStyle>) -> Rc<ImageButton> {
        let b = Self::new_style(stylen.clone());
        let mut style = ImageButtonStyle::copy(&stylen);
        style.image_up = Some(Rc::new(TextureRegionDrawable::new_region(region)));
        b.set_style(Rc::new(style));
        b
    }

    /// `new ImageButton(Drawable imageUp)`
    pub fn new_icon(image_up: Option<DrawableRef>) -> Rc<ImageButton> {
        let b = new_element(Self::new_part());
        Self::init_icon(&*b, image_up);
        b
    }

    /// The body of the constructor `ImageButton(Drawable imageUp)`, also for the subclasses.
    pub fn init_icon(this: &dyn Element, image_up: Option<DrawableRef>) {
        Self::init(this, Rc::new(ImageButtonStyle::new_drawables(None, None, None, image_up.clone(), None, None)));
        let mut style = ImageButtonStyle::copy(&Core::scene().get_style::<ImageButtonStyle>());
        style.image_up = image_up;
        this.find_class::<ImageButton>().expect("ImageButton").set_style(Rc::new(style));
    }

    /// `new ImageButton(Drawable imageUp, Drawable imageDown)`
    pub fn new_icon_down(image_up: Option<DrawableRef>, image_down: Option<DrawableRef>) -> Rc<ImageButton> {
        Self::new_style(Rc::new(ImageButtonStyle::new_drawables(None, None, None, image_up, image_down, None)))
    }

    /// `new ImageButton(Drawable imageUp, Drawable imageDown, Drawable imageChecked)`
    pub fn new_icon_down_checked(image_up: Option<DrawableRef>, image_down: Option<DrawableRef>, image_checked: Option<DrawableRef>) -> Rc<ImageButton> {
        Self::new_style(Rc::new(ImageButtonStyle::new_drawables(None, None, None, image_up, image_down, image_checked)))
    }

    fn ib(this: &dyn Element) -> &ImageButton {
        this.find_class::<ImageButton>().unwrap()
    }

    pub fn get_style(&self) -> Rc<ImageButtonStyle> {
        self.style.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: style is null"))
    }

    pub fn set_style(&self, style: Rc<ImageButtonStyle>) {
        self.button.set_style(Rc::new(style.button.clone()));
        *self.style.borrow_mut() = Some(style);
        if self.image.borrow().is_some() {
            self.update_image();
        }
    }

    /// `getStyle().field = value`: the style of a Java button is an object changed in place, so its image and its background only follow when the button
    /// is drawn (`setStyle` refreshes them at once).
    pub fn change_style(&self, change: impl FnOnce(&mut ImageButtonStyle)) {
        let mut style = (*self.get_style()).clone();
        change(&mut style);
        self.button.replace_style_object(Rc::new(style.button.clone()));
        *self.style.borrow_mut() = Some(Rc::new(style));
    }

    pub fn replace_image(&self, element: ElementRef) {
        self.get_image_cell().data.set_element(Some(element.clone()));
        self.self_ref().add_child(element);
        self.get_image().remove();
    }

    /// Updates the Image with the appropriate Drawable from the style before it is drawn.
    pub fn update_image(&self) {
        let style = self.get_style();
        let b = &self.button;
        let this = self.self_ref();
        let drawable = if this.disabled() && style.image_disabled.is_some() {
            style.image_disabled.clone()
        } else if b.is_pressed() && style.image_down.is_some() {
            style.image_down.clone()
        } else if b.is_checked.get() && style.image_checked.is_some() {
            if style.image_checked_over.is_some() && b.is_over() { style.image_checked_over.clone() } else { style.image_checked.clone() }
        } else if b.is_over() && style.image_over.is_some() {
            style.image_over.clone()
        } else if style.image_up.is_some() {
            style.image_up.clone()
        } else {
            None
        };

        let image = self.get_image();
        let pressed = b.is_pressed();
        let over = b.is_over();
        let color = match () {
            _ if b.is_disabled.get() && style.image_disabled_color.is_some() => style.image_disabled_color,
            _ if pressed && style.image_down_color.is_some() => style.image_down_color,
            _ if b.is_checked() && style.image_checked_color.is_some() => style.image_checked_color,
            _ if over && style.image_over_color.is_some() => style.image_over_color,
            _ if style.image_up_color.is_some() => style.image_up_color,
            _ => None,
        }
        .unwrap_or_else(|| image.color());
        image.set_drawable(drawable);
        image.set_color(&color);
    }

    fn draw(this: &dyn Element) {
        Self::ib(this).update_image();
        Button::draw(this);
    }

    pub fn get_image(&self) -> Rc<Image> {
        self.image.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: image is null"))
    }

    /// The cell of the image (or the first cell when the image was replaced).
    pub fn get_image_cell(&self) -> Cell {
        let data = self.button.get_cell(&*self.get_image()).unwrap_or_else(|| self.button.get_cells().first().clone());
        Cell::from_data(data)
    }

    pub fn resize_image(&self, size: f32) {
        self.get_image_cell().size(size);
    }
}

crate::impl_element!(ImageButton, button, ImageButton::VT);

impl std::ops::Deref for ImageButton {
    type Target = Button;

    fn deref(&self) -> &Button {
        &self.button
    }
}
