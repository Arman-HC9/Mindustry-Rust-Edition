// port of: Arc-160.8/arc-core/src/arc/scene/event/VisibilityListener.java

//! Listener for `VisibilityEvent`.
//!
//! Port notes: the overridable `shown`/`hidden` methods are optional closures.

use std::any::Any;

use super::event_listener::EventListener;
use super::scene_event::SceneEvent;
use super::visibility_event::VisibilityEvent;

#[derive(Default)]
pub struct VisibilityListener {
    pub on_shown: Option<Box<dyn Fn() -> bool>>,
    pub on_hidden: Option<Box<dyn Fn() -> bool>>,
}

impl VisibilityListener {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shown(&self) -> bool {
        self.on_shown.as_ref().is_some_and(|f| f())
    }

    pub fn hidden(&self) -> bool {
        self.on_hidden.as_ref().is_some_and(|f| f())
    }
}

impl EventListener for VisibilityListener {
    fn handle(&self, event: &dyn SceneEvent) -> bool {
        if let Some(v) = event.as_any().downcast_ref::<VisibilityEvent>() {
            if v.is_hide() {
                return self.hidden();
            } else {
                return self.shown();
            }
        }
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
