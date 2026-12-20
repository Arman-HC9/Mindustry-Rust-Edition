// port of: Arc-160.8/arc-core/src/arc/scene/event/EventListener.java

//! Low level interface for receiving events. Typically there is a listener class for each specific event class.
//! @author Nathan Sweet
//!
//! Port notes: listeners are shared `Rc<dyn EventListener>` (identity = the `Rc`); every `InputListener` is an `EventListener`
//! through a blanket implementation.

use std::any::Any;
use std::rc::Rc;

use super::click_listener::ClickListenerT;
use super::scene_event::SceneEvent;

pub type EventListenerRef = Rc<dyn EventListener>;

pub trait EventListener: Any {
    /// Try to handle the given event, if it is applicable.
    /// @return true if the event should be considered `handled` by scene2d.
    fn handle(&self, event: &dyn SceneEvent) -> bool;

    fn as_any(&self) -> &dyn Any;

    /// `instanceof ClickListener`
    fn as_click_listener(&self) -> Option<&dyn ClickListenerT> {
        None
    }
}

/// Java reference equality of two listeners.
pub fn same_listener(a: &EventListenerRef, b: &EventListenerRef) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}
