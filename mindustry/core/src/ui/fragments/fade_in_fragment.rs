// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/FadeInFragment.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt, ElementRef, FnElement};
use arc_core::scene::event::touchable::Touchable;

/// Fades in a black overlay.
#[derive(Default)]
pub struct FadeInFragment {
    time: Rc<Cell<f32>>,
}

impl FadeInFragment {
    const duration: f32 = 40.0;

    /// `new FadeInFragment()`
    pub fn new() -> FadeInFragment {
        FadeInFragment { time: Rc::new(Cell::new(0.0)) }
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let time = self.time.clone();
        let e = FnElement::new(move |_this| {
            Draw::color_rgba(0.0, 0.0, 0.0, Mathf::clamp01(1.0 - time.get()));
            Fill::crect(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
            Draw::color();
        });
        e.set_fill_parent(true);
        e.base().touchable.set(Touchable::disabled);

        let time = self.time.clone();
        let weak = Rc::downgrade(&(e.clone() as ElementRef));
        e.update(Rc::new(move || {
            time.set(time.get() + 1.0 / Self::duration);
            if time.get() > 1.0 {
                if let Some(e) = weak.upgrade() {
                    e.remove();
                }
            }
        }));
        parent.add_child(e);
    }
}
