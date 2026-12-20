// port of: Arc-160.8/arc-core/src/arc/scene/actions/RemoveListenerAction.java

//! Removes a listener from an element.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::any::Any;
use std::cell::{Cell, RefCell};

use crate::scene::action::{action_reset_base, Action, ActionBase};
use crate::scene::event::event_listener::EventListenerRef;

#[derive(Default)]
pub struct RemoveListenerAction {
    pub base: ActionBase,
    listener: RefCell<Option<EventListenerRef>>,
    capture: Cell<bool>,
}

impl RemoveListenerAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_listener(&self) -> Option<EventListenerRef> {
        self.listener.borrow().clone()
    }

    pub fn set_listener(&self, listener: Option<EventListenerRef>) {
        *self.listener.borrow_mut() = listener;
    }

    pub fn get_capture(&self) -> bool {
        self.capture.get()
    }

    pub fn set_capture(&self, capture: bool) {
        self.capture.set(capture);
    }
}

impl Action for RemoveListenerAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.RemoveListenerAction"
    }

    fn act(&self, _delta: f32) -> bool {
        let target = self.base.target_ref();
        let listener = self.get_listener().unwrap_or_else(|| panic!("IllegalArgumentException: listener cannot be null."));
        if self.capture.get() {
            target.remove_capture_listener(&listener);
        } else {
            target.remove_listener(&listener);
        }
        true
    }

    fn reset(&self) {
        action_reset_base(self);
        *self.listener.borrow_mut() = None;
    }
}
