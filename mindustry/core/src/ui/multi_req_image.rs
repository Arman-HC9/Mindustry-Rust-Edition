// port of: Mindustry-160.8/core/src/mindustry/ui/MultiReqImage.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::util::time::Time;

use crate::ui::req_image::ReqImage;

/// `MultiReqImage`
pub struct MultiReqImage {
    pub stack: Stack,
    displays: RefCell<Vec<Rc<ReqImage>>>,
    time: Cell<f32>,
}

impl MultiReqImage {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.MultiReqImage", act: Self::act, ..Stack::VT };

    /// `new MultiReqImage()`
    pub fn new() -> Rc<MultiReqImage> {
        let s = new_element(MultiReqImage { stack: Stack::new_part(), displays: RefCell::new(Vec::new()), time: Cell::new(0.0) });
        Stack::init(&*s);
        s
    }

    /// `add(ReqImage display)`
    pub fn add_display(&self, display: Rc<ReqImage>) {
        self.displays.borrow_mut().push(display.clone());
        self.stack.add(display as ElementRef);
    }

    fn act(this: &dyn Element, delta: f32) {
        arc_core::scene::group::Group::act(this, delta);
        let s = this.find_class::<MultiReqImage>().expect("MultiReqImage");

        s.time.set(s.time.get() + Time::get().delta / 60.0);

        let displays = s.displays.borrow();
        for req in displays.iter() {
            req.base().visible.set(false);
        }

        if let Some(valid) = displays.iter().find(|r| r.valid()) {
            valid.base().visible.set(true);
        } else if !displays.is_empty() {
            displays[(s.time.get() as usize) % displays.len()].base().visible.set(true);
        }
    }
}

arc_core::impl_element!(MultiReqImage, stack, MultiReqImage::VT);

impl std::ops::Deref for MultiReqImage {
    type Target = Stack;

    fn deref(&self) -> &Stack {
        &self.stack
    }
}
