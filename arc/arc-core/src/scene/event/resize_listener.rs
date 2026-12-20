// port of: Arc-160.8/arc-core/src/arc/scene/event/ResizeListener.java

//! Listener for `SceneResizeEvent`.
//!
//! Port notes: the overridable `resized` method is the closure given to [`ResizeListener::new`].

use std::any::Any;

use super::event_listener::EventListener;
use super::scene_event::SceneEvent;
use super::scene_resize_event::SceneResizeEvent;

pub struct ResizeListener {
    resized: Box<dyn Fn()>,
}

impl ResizeListener {
    pub fn new(resized: impl Fn() + 'static) -> Self {
        ResizeListener { resized: Box::new(resized) }
    }

    pub fn resized(&self) {
        (self.resized)();
    }
}

impl EventListener for ResizeListener {
    fn handle(&self, event: &dyn SceneEvent) -> bool {
        if event.as_any().is::<SceneResizeEvent>() {
            //always returns false, because resizing is global.
            self.resized();
        }
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
