// port of: Mindustry-160.8/core/src/mindustry/ui/ReqImage.java

use std::rc::Rc;

use arc_core::func::boolp::Boolp;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::scene::element::{new_element, BaseElement, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::util::scaling::Scaling;

use crate::graphics::pal::Pal;

/// The anonymous `Element` of `ReqImage`: a red cross over the image when the requirement is not met.
struct ReqCross {
    element: BaseElement,
}

impl ReqCross {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.ReqImage$1", draw: Self::draw, ..BaseElement::VT };

    fn draw(this: &dyn Element) {
        let b = this.base();
        let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
        Lines::stroke_color(Scl::scl(2.0), &Pal::removeBack);
        Lines::line(x, y - 2.0 + height, x + width, y - 2.0);
        Draw::color_c(&Pal::remove);
        Lines::line(x, y + height, x + width, y);
        Draw::reset();
    }
}

arc_core::impl_element!(ReqCross, element, ReqCross::VT);

/// `ReqImage`
pub struct ReqImage {
    pub stack: Stack,
    valid: Boolp,
}

impl ReqImage {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.ReqImage", ..Stack::VT };

    /// `new ReqImage(Element image, Boolp valid)`
    pub fn new(image: ElementRef, valid: Boolp) -> Rc<ReqImage> {
        let s = new_element(ReqImage { stack: Stack::new_part(), valid: valid.clone() });
        Stack::init(&*s);
        s.stack.add(image);
        let cross: ElementRef = new_element(ReqCross { element: BaseElement::new() });
        cross.visible_by(Rc::new(move || !valid()));
        s.stack.add(cross);
        s
    }

    /// `new ReqImage(TextureRegion region, Boolp valid)`
    pub fn new_region(region: &TextureRegion, valid: Boolp) -> Rc<ReqImage> {
        let image = Image::new_region(region);
        image.set_scaling(Scaling::fit);
        Self::new(image, valid)
    }

    /// `valid()`
    pub fn valid(&self) -> bool {
        (self.valid)()
    }
}

arc_core::impl_element!(ReqImage, stack, ReqImage::VT);

impl std::ops::Deref for ReqImage {
    type Target = Stack;

    fn deref(&self) -> &Stack {
        &self.stack
    }
}
