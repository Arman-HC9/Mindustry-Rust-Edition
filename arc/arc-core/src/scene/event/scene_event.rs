// port of: Arc-160.8/arc-core/src/arc/scene/event/SceneEvent.java

//! The base class for all events.
//!
//! By default an event will "bubble" up through an element's parent's handlers (see `bubbles`).
//!
//! An element's capture listeners can `stop()` an event to prevent child elements from seeing it.
//!
//! An Event may be marked as "handled" which will end its propagation outside of the Stage (see `handle()`). The default
//! `Element#fire(SceneEvent)` will mark events handled if an `EventListener` returns true.
//!
//! A cancelled event will be stopped and handled. Additionally, many elements will undo the side-effects of a canceled event.
//! (See `cancel()`.)
//!
//! Port notes: events are passed as `&dyn SceneEvent`; their fields are `Cell`s (listeners mutate them). Events are not pooled.

use std::any::Any;
use std::cell::{Cell, RefCell};

use crate::scene::element::ElementRef;

pub struct SceneEventBase {
    pub target_actor: RefCell<Option<ElementRef>>,
    pub listener_actor: RefCell<Option<ElementRef>>,
    /// true means event occurred during the capture phase
    pub capture: Cell<bool>,
    /// true means propagate to target's parents
    pub bubbles: Cell<bool>,
    /// true means the event was handled (the stage will eat the input)
    pub handled: Cell<bool>,
    /// true means event propagation was stopped
    pub stopped: Cell<bool>,
    /// true means propagation was stopped and any action that this event would cause should not happen
    pub cancelled: Cell<bool>,
}

impl Default for SceneEventBase {
    fn default() -> Self {
        SceneEventBase {
            target_actor: RefCell::new(None),
            listener_actor: RefCell::new(None),
            capture: Cell::new(false),
            bubbles: Cell::new(true),
            handled: Cell::new(false),
            stopped: Cell::new(false),
            cancelled: Cell::new(false),
        }
    }
}

impl SceneEventBase {
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks this event as handled. This does not affect event propagation inside scene2d, but causes the `Stage` event
    /// methods to return true, which will eat the event so it is not passed on to the application under the stage.
    pub fn handle(&self) {
        self.handled.set(true);
    }

    /// Marks this event cancelled. This handles the event and stops the event propagation. It also cancels any default
    /// action that would have been taken by the code that fired the event. Eg, if the event is for a checkbox being
    /// checked, cancelling the event could uncheck the checkbox.
    pub fn cancel(&self) {
        self.cancelled.set(true);
        self.stopped.set(true);
        self.handled.set(true);
    }

    /// Marks this event has being stopped. This halts event propagation. Any other listeners on the listener actor are
    /// notified, but after that no other listeners are notified.
    pub fn stop(&self) {
        self.stopped.set(true);
    }

    pub fn reset(&self) {
        *self.target_actor.borrow_mut() = None;
        *self.listener_actor.borrow_mut() = None;
        self.capture.set(false);
        self.bubbles.set(true);
        self.handled.set(false);
        self.stopped.set(false);
        self.cancelled.set(false);
    }

    /// `targetActor` (the element the event originated from)
    pub fn target(&self) -> Option<ElementRef> {
        self.target_actor.borrow().clone()
    }

    /// `listenerActor` (the element this listener is attached to)
    pub fn listener(&self) -> Option<ElementRef> {
        self.listener_actor.borrow().clone()
    }
}

/// A scene event (Java `SceneEvent` and its subclasses).
pub trait SceneEvent: Any {
    fn base(&self) -> &SceneEventBase;

    fn as_any(&self) -> &dyn Any;

    fn reset(&self) {
        self.base().reset();
    }

    /// `toString()`
    fn to_java_string(&self) -> String {
        String::new()
    }
}

/// A plain `SceneEvent`.
#[derive(Default)]
pub struct PlainSceneEvent {
    pub base: SceneEventBase,
}

impl SceneEvent for PlainSceneEvent {
    fn base(&self) -> &SceneEventBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
