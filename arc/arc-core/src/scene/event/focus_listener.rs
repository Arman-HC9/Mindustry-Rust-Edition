// port of: Arc-160.8/arc-core/src/arc/scene/event/FocusListener.java

//! Listener for `FocusEvent`.
//! @author Nathan Sweet
//!
//! Port notes: the overridable methods are optional closures.

use std::any::Any;
use std::cell::{Cell, RefCell};

use super::event_listener::EventListener;
use super::scene_event::{SceneEvent, SceneEventBase};
use crate::scene::element::ElementRef;

type FocusFn = Box<dyn Fn(&FocusEvent, &ElementRef, bool)>;

#[derive(Default)]
pub struct FocusListener {
    pub on_keyboard_focus_changed: Option<FocusFn>,
    pub on_scroll_focus_changed: Option<FocusFn>,
}

impl FocusListener {
    pub fn new() -> Self {
        Self::default()
    }

    /// @param element The event target, which is the element that emitted the focus event.
    pub fn keyboard_focus_changed(&self, event: &FocusEvent, element: &ElementRef, focused: bool) {
        if let Some(f) = &self.on_keyboard_focus_changed {
            f(event, element, focused);
        }
    }

    /// @param element The event target, which is the element that emitted the focus event.
    pub fn scroll_focus_changed(&self, event: &FocusEvent, element: &ElementRef, focused: bool) {
        if let Some(f) = &self.on_scroll_focus_changed {
            f(event, element, focused);
        }
    }
}

impl EventListener for FocusListener {
    fn handle(&self, event: &dyn SceneEvent) -> bool {
        let Some(focus_event) = event.as_any().downcast_ref::<FocusEvent>() else { return false };
        let target = event.base().target().unwrap_or_else(|| panic!("NullPointerException: targetActor is null"));
        match focus_event.type_.get() {
            Some(FocusEventType::keyboard) => self.keyboard_focus_changed(focus_event, &target, focus_event.focused.get()),
            Some(FocusEventType::scroll) => self.scroll_focus_changed(focus_event, &target, focus_event.focused.get()),
            None => panic!("NullPointerException: focus event type is null"),
        }
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

crate::java_enum! {
    /// `FocusEvent.Type`
    pub enum FocusEventType {
        keyboard,
        scroll,
    }
}

/// Fired when an element gains or loses keyboard or scroll focus. Can be cancelled to prevent losing or gaining focus.
/// @author Nathan Sweet
#[derive(Default)]
pub struct FocusEvent {
    pub base: SceneEventBase,
    pub focused: Cell<bool>,
    pub type_: Cell<Option<FocusEventType>>,
    pub related_actor: RefCell<Option<ElementRef>>,
}

impl FocusEvent {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Pools.obtain(FocusEvent.class, FocusEvent::new)`
    pub fn obtain() -> FocusEvent {
        crate::util::pooling::pools::Pools::obtain_poolable(FocusEvent::new)
    }

    /// `Pools.free(event)`
    pub fn free(self) {
        crate::util::pooling::pools::Pools::free(self);
    }

    /// The element related to the event. When focus is lost, this is the new element being focused, or null. When focus is
    /// gained, this is the previous element that was focused, or null.
    pub fn related(&self) -> Option<ElementRef> {
        self.related_actor.borrow().clone()
    }
}

impl SceneEvent for FocusEvent {
    fn base(&self) -> &SceneEventBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn reset(&self) {
        self.base.reset();
        *self.related_actor.borrow_mut() = None;
    }
}

impl crate::util::pooling::pool::Poolable for FocusEvent {
    fn reset(&mut self) {
        SceneEvent::reset(self);
    }
}
