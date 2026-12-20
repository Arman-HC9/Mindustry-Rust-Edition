// port of: Arc-160.8/arc-core/src/arc/scene/event/ChangeListener.java

//! Listener for `ChangeEvent`.
//! @author Nathan Sweet
//!
//! Port notes: the abstract `changed` method is the closure given to [`ChangeListener::new`].

use std::any::Any;

use super::event_listener::EventListener;
use super::scene_event::{SceneEvent, SceneEventBase};
use crate::scene::element::ElementRef;

type ChangedFn = Box<dyn Fn(&ChangeEvent, &ElementRef)>;

pub struct ChangeListener {
    changed: ChangedFn,
}

impl ChangeListener {
    /// `new ChangeListener(){ public void changed(ChangeEvent event, Element actor){ ... } }`
    pub fn new(changed: impl Fn(&ChangeEvent, &ElementRef) + 'static) -> Self {
        ChangeListener { changed: Box::new(changed) }
    }

    /// @param actor The event target, which is the element that emitted the change event.
    pub fn changed(&self, event: &ChangeEvent, actor: &ElementRef) {
        (self.changed)(event, actor);
    }
}

impl EventListener for ChangeListener {
    fn handle(&self, event: &dyn SceneEvent) -> bool {
        let Some(change) = event.as_any().downcast_ref::<ChangeEvent>() else { return false };
        let target = event.base().target().unwrap_or_else(|| panic!("NullPointerException: targetActor is null"));
        self.changed(change, &target);
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Fired when something in an element has changed. This is a generic event, exactly what changed in an element will vary.
/// @author Nathan Sweet
#[derive(Default)]
pub struct ChangeEvent {
    pub base: SceneEventBase,
}

impl ChangeEvent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SceneEvent for ChangeEvent {
    fn base(&self) -> &SceneEventBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
