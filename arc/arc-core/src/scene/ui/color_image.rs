// port of: Arc-160.8/arc-core/src/arc/scene/ui/ColorImage.java

//! An `Image` that always draws with a given color.

use std::cell::Cell;
use std::rc::Rc;

use super::image::Image;
use crate::core::Core;
use crate::graphics::color::Color;
use crate::scene::element::{new_element, Element, ElementExt, ElementVt};
use crate::scene::style::texture_region_drawable::TextureRegionDrawable;
use crate::util::align::Align;
use crate::util::scaling::Scaling;

pub struct ColorImage {
    pub image: Image,
    set: Cell<Color>,
}

impl ColorImage {
    pub const VT: ElementVt = ElementVt { class_name: "arc.scene.ui.ColorImage", draw: Self::draw, ..Image::VT };

    /// `new ColorImage(Color set)` (the `Image()` constructor: the `whiteui` or `white` region)
    pub fn new(set: &Color) -> Rc<ColorImage> {
        let c = new_element(ColorImage { image: Image::new_part(), set: Cell::new(*set) });
        let atlas = Core::atlas();
        let region = if atlas.has("whiteui") { atlas.find("whiteui") } else { atlas.find("white") };
        Image::init(&*c, Some(Rc::new(TextureRegionDrawable::new_region(&region))), Scaling::stretch, Align::center);
        c
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<ColorImage>().unwrap();
        this.set_color(&s.set.get());
        Image::draw(this);
    }
}

crate::impl_element!(ColorImage, image, ColorImage::VT);

impl std::ops::Deref for ColorImage {
    type Target = Image;

    fn deref(&self) -> &Image {
        &self.image
    }
}
