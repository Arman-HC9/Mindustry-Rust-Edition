// port of: Arc-160.8/arc-core/src/arc/scene/ui/layout/Stack.java

//! A stack is a container that sizes its children to its size and positions them at 0,0 on top of each other.
//!
//! The preferred and min size of the stack is the largest preferred and min size of any children. The max size of the stack
//! is the smallest max size of any children.
//! @author Nathan Sweet

use std::cell::Cell;
use std::rc::Rc;

use super::widget_group::WidgetGroup;
use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::touchable::Touchable;

pub struct Stack {
    pub widget: WidgetGroup,
    pref_width: Cell<f32>,
    pref_height: Cell<f32>,
    min_width: Cell<f32>,
    min_height: Cell<f32>,
    size_invalid: Cell<bool>,
}

impl Stack {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.layout.Stack",
        invalidate: Self::invalidate,
        layout: Self::layout,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        ..WidgetGroup::VT
    };

    pub fn new_part() -> Stack {
        Stack {
            widget: WidgetGroup::new(),
            pref_width: Cell::new(0.0),
            pref_height: Cell::new(0.0),
            min_width: Cell::new(0.0),
            min_height: Cell::new(0.0),
            size_invalid: Cell::new(true),
        }
    }

    /// The body of the `Stack()` constructor.
    pub fn init(this: &dyn Element) {
        this.set_transform(false);
        this.set_width(150.0);
        this.set_height(150.0);
        this.base().touchable.set(Touchable::childrenOnly);
    }

    /// `new Stack(Element... actors)`
    pub fn new(actors: Vec<ElementRef>) -> Rc<Stack> {
        let s = new_element(Self::new_part());
        Self::init(&*s);
        for actor in actors {
            s.add_child(actor);
        }
        s
    }

    fn s(this: &dyn Element) -> &Stack {
        this.find_class::<Stack>().unwrap()
    }

    pub fn invalidate(this: &dyn Element) {
        WidgetGroup::invalidate(this);
        Self::s(this).size_invalid.set(true);
    }

    fn compute_size(this: &dyn Element) {
        let s = Self::s(this);
        s.size_invalid.set(false);
        s.pref_width.set(0.0);
        s.pref_height.set(0.0);
        s.min_width.set(0.0);
        s.min_height.set(0.0);
        for child in this.get_children() {
            s.pref_width.set(s.pref_width.get().max(child.get_pref_width()));
            s.pref_height.set(s.pref_height.get().max(child.get_pref_height()));
            s.min_width.set(s.min_width.get().max(child.get_min_width()));
            s.min_height.set(s.min_height.get().max(child.get_min_height()));
        }
    }

    /// `add(Element actor)`
    pub fn add(&self, actor: ElementRef) {
        self.self_ref().add_child(actor);
    }

    pub fn layout(this: &dyn Element) {
        if Self::s(this).size_invalid.get() {
            Self::compute_size(this);
        }
        let width = this.get_width();
        let height = this.get_height();
        for child in this.get_children() {
            child.set_bounds(0.0, 0.0, width, height);
            child.validate();
        }
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        if Self::s(this).size_invalid.get() {
            Self::compute_size(this);
        }
        Self::s(this).pref_width.get()
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        if Self::s(this).size_invalid.get() {
            Self::compute_size(this);
        }
        Self::s(this).pref_height.get()
    }

    pub fn get_min_width(this: &dyn Element) -> f32 {
        if Self::s(this).size_invalid.get() {
            Self::compute_size(this);
        }
        Self::s(this).min_width.get()
    }

    pub fn get_min_height(this: &dyn Element) -> f32 {
        if Self::s(this).size_invalid.get() {
            Self::compute_size(this);
        }
        Self::s(this).min_height.get()
    }
}

crate::impl_element!(Stack, widget, Stack::VT);

impl std::ops::Deref for Stack {
    type Target = WidgetGroup;

    fn deref(&self) -> &WidgetGroup {
        &self.widget
    }
}
