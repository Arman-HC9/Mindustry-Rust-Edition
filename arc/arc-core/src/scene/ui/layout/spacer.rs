// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/Spacer.java

//! An empty element whose size follows two functions (in unscaled units).

use std::rc::Rc;

use super::scl::Scl;
use crate::func::floatp::Floatp;
use crate::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};

pub struct Spacer {
    pub element: BaseElement,
    width_func: Floatp,
    height_func: Floatp,
}

impl Spacer {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.layout.Spacer",
        act: Self::act,
        get_pref_height: Self::get_pref_height,
        get_pref_width: Self::get_pref_width,
        ..BaseElement::VT
    };

    pub fn new(width_func: Floatp, height_func: Floatp) -> Rc<Spacer> {
        let element = BaseElement::new();
        element.width.set(Scl::scl(width_func()));
        element.height.set(Scl::scl(height_func()));
        new_element(Spacer { element, width_func, height_func })
    }

    fn s(this: &dyn Element) -> &Spacer {
        this.find_class::<Spacer>().unwrap()
    }

    fn act(this: &dyn Element, delta: f32) {
        BaseElement::act(this, delta);
        let s = Self::s(this);
        let w = Scl::scl((s.width_func)());
        let h = Scl::scl((s.height_func)());
        let b = this.base();
        if w != b.width.get() || h != b.height.get() {
            b.width.set(w);
            b.height.set(h);
            this.invalidate_hierarchy();
        }
    }

    fn get_pref_height(this: &dyn Element) -> f32 {
        Scl::scl((Self::s(this).height_func)())
    }

    fn get_pref_width(this: &dyn Element) -> f32 {
        Scl::scl((Self::s(this).width_func)())
    }
}

crate::impl_element!(Spacer, element, Spacer::VT);
