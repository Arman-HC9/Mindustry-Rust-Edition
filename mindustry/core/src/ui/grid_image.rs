// port of: Mindustry-160.8/core/src/mindustry/ui/GridImage.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::g2d::fill::Fill;
use arc_core::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};

/// `GridImage`
pub struct GridImage {
    pub element: BaseElement,
    image_width: Cell<i32>,
    image_height: Cell<i32>,
}

impl GridImage {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.GridImage", draw: Self::draw, ..BaseElement::VT };

    /// `new GridImage(int w, int h)`
    pub fn new(w: i32, h: i32) -> Rc<GridImage> {
        new_element(GridImage { element: BaseElement::new(), image_width: Cell::new(w), image_height: Cell::new(h) })
    }

    /// `setImageSize(int w, int h)`
    pub fn set_image_size(&self, w: i32, h: i32) {
        self.image_width.set(w);
        self.image_height.set(h);
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<GridImage>().expect("GridImage");
        let b = this.base();
        let (ex, ey) = (b.x.get(), b.y.get());
        let (image_width, image_height) = (s.image_width.get(), s.image_height.get());
        let xspace = this.get_width() / image_width as f32;
        let yspace = this.get_height() / image_height as f32;
        let sz = 1.0;

        let minspace = 10.0;

        let jumpx = ((minspace as f32).max(xspace) / xspace) as i32;
        let jumpy = ((minspace as f32).max(yspace) / yspace) as i32;

        let mut x = 0;
        while x <= image_width {
            Fill::crect(((ex + xspace * x as f32 - sz) as i32) as f32, ey - sz, 2.0, this.get_height() + if x == image_width { 1.0 } else { 0.0 });
            x += jumpx;
        }

        let mut y = 0;
        while y <= image_height {
            Fill::crect(ex - sz, ((ey + y as f32 * yspace - sz) as i32) as f32, this.get_width(), 2.0);
            y += jumpy;
        }
    }
}

arc_core::impl_element!(GridImage, element, GridImage::VT);
