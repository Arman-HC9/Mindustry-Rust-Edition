// port of: Mindustry-160.8/core/src/mindustry/ui/WarningBar.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};
use arc_core::scene::ui::layout::scl::Scl;

use crate::graphics::pal::Pal;

/// `WarningBar`
pub struct WarningBar {
    pub element: BaseElement,
    pub bar_width: Cell<f32>,
    pub spacing: Cell<f32>,
    pub skew: Cell<f32>,
}

impl WarningBar {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.WarningBar", draw: Self::draw, ..BaseElement::VT };

    /// `new WarningBar()`
    pub fn new() -> Rc<WarningBar> {
        let e = new_element(WarningBar { element: BaseElement::new(), bar_width: Cell::new(40.0), spacing: Cell::new(80.0), skew: Cell::new(40.0) });
        e.set_color(&Pal::accent);
        e
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<WarningBar>().expect("WarningBar");
        let b = this.base();
        Draw::color_c(&b.color.get());
        Draw::alpha(b.parent_alpha.get());

        let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
        let (bar_width, spacing, skew) = (s.bar_width.get(), s.spacing.get(), s.skew.get());
        let amount = (width / spacing) as i32 + 2;

        for i in 0..amount {
            let rx = x + (i - 1) as f32 * spacing;
            Fill::quad(rx, y, rx + skew, y + height, rx + skew + bar_width, y + height, rx + bar_width, y);
        }
        Lines::stroke(Scl::scl(3.0));
        Lines::line(x, y, x + width, y);
        Lines::line(x, y + height, x + width, y + height);

        Draw::reset();
    }
}

arc_core::impl_element!(WarningBar, element, WarningBar::VT);
