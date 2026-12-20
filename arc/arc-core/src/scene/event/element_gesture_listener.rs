// port of: Arc-160.8/arc-core/src/arc/scene/event/ElementGestureListener.java

//! Detects tap, long press, fling, pan, zoom, and pinch gestures on an element. If there is only a need to detect tap, use
//! `ClickListener`.
//! @author Nathan Sweet
//!
//! Port notes: a subclass is a struct holding an `ElementGestureListener` that implements [`ElementGestureListenerT`]
//! (the overridable gesture methods and `handle`) and registers with
//! [`element_gesture_listener_impl!`](crate::element_gesture_listener_impl). Create it with `Rc::new_cyclic` and
//! [`ElementGestureListener::new`]. The gesture callbacks run during `handle`, which keeps the current event for them (Java's
//! `event` field).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use super::input_event::{InputEvent, InputEventType};
use super::scene_event::SceneEvent;
use crate::input::gesture_detector::{GestureDetector, GestureListener};
use crate::input::key_code::KeyCode;
use crate::math::geom::vec2::Vec2;
use crate::scene::element::{ElementExt, ElementRef};

/// The overridable part of `ElementGestureListener`.
#[allow(unused_variables)]
pub trait ElementGestureListenerT: Any {
    fn gesture(&self) -> &ElementGestureListener;

    /// `handle(SceneEvent e)`
    fn handle_gesture(&self, e: &dyn SceneEvent) -> bool {
        ElementGestureListener::handle_(self.gesture(), e)
    }

    fn touch_down(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) {}

    fn touch_up(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) {}

    fn tap(&self, event: &InputEvent, x: f32, y: f32, count: i32, button: KeyCode) {}

    /// If true is returned, additional gestures will not be triggered. No event is provided because this event is triggered
    /// by time passing, not by an InputEvent.
    fn long_press(&self, actor: &ElementRef, x: f32, y: f32) -> bool {
        false
    }

    fn fling(&self, event: &InputEvent, velocity_x: f32, velocity_y: f32, button: KeyCode) {}

    /// The delta is the difference in stage coordinates since the last pan.
    fn pan(&self, event: &InputEvent, x: f32, y: f32, delta_x: f32, delta_y: f32) {}

    fn zoom(&self, event: &InputEvent, initial_distance: f32, distance: f32) {}

    fn pinch(&self, event: &InputEvent, initial_pointer1: &Vec2, initial_pointer2: &Vec2, pointer1: &Vec2, pointer2: &Vec2) {}
}

/// Implements `EventListener` for an [`ElementGestureListenerT`] type.
#[macro_export]
macro_rules! element_gesture_listener_impl {
    ($ty:ty) => {
        impl $crate::scene::event::event_listener::EventListener for $ty {
            fn handle(&self, event: &dyn $crate::scene::event::scene_event::SceneEvent) -> bool {
                $crate::scene::event::element_gesture_listener::ElementGestureListenerT::handle_gesture(self, event)
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
    };
}

pub struct ElementGestureListener {
    outer: Weak<dyn ElementGestureListenerT>,
    detector: RefCell<GestureDetector>,
    /// The event being handled (valid only during `handle`).
    event: Cell<*const InputEvent>,
    actor: RefCell<Option<ElementRef>>,
    touch_down_target: RefCell<Option<ElementRef>>,
}

struct Inner {
    outer: Weak<dyn ElementGestureListenerT>,
    initial_pointer1: Vec2,
    initial_pointer2: Vec2,
    pointer1: Vec2,
    pointer2: Vec2,
}

impl Inner {
    fn outer(&self) -> Option<Rc<dyn ElementGestureListenerT>> {
        self.outer.upgrade()
    }
}

fn actor_of(o: &dyn ElementGestureListenerT) -> ElementRef {
    o.gesture().actor.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: actor is null"))
}

fn with_event<R>(o: &dyn ElementGestureListenerT, f: impl FnOnce(&InputEvent) -> R) -> R {
    let ptr = o.gesture().event.get();
    if ptr.is_null() {
        f(&InputEvent::new())
    } else {
        // SAFETY: `event` is only non-null while `handle` runs with that event borrowed (see `handle_`).
        f(unsafe { &*ptr })
    }
}

fn stage_to_local_amount(actor: &ElementRef, amount: &mut Vec2) {
    actor.stage_to_local_coordinates(amount);
    let mut tmp2 = Vec2::new(0.0, 0.0);
    actor.stage_to_local_coordinates(&mut tmp2);
    amount.x -= tmp2.x;
    amount.y -= tmp2.y;
}

impl GestureListener for Inner {
    fn tap(&mut self, stage_x: f32, stage_y: f32, count: i32, button: KeyCode) -> bool {
        let Some(o) = self.outer() else { return true };
        let actor = actor_of(&*o);
        let mut c = Vec2::new(stage_x, stage_y);
        actor.stage_to_local_coordinates(&mut c);
        with_event(&*o, |e| o.tap(e, c.x, c.y, count, button));
        true
    }

    fn long_press(&mut self, stage_x: f32, stage_y: f32) -> bool {
        let Some(o) = self.outer() else { return false };
        let actor = actor_of(&*o);
        let mut c = Vec2::new(stage_x, stage_y);
        actor.stage_to_local_coordinates(&mut c);
        o.long_press(&actor, c.x, c.y)
    }

    fn fling(&mut self, velocity_x: f32, velocity_y: f32, button: KeyCode) -> bool {
        let Some(o) = self.outer() else { return true };
        let actor = actor_of(&*o);
        let mut c = Vec2::new(velocity_x, velocity_y);
        stage_to_local_amount(&actor, &mut c);
        with_event(&*o, |e| o.fling(e, c.x, c.y, button));
        true
    }

    fn pan(&mut self, stage_x: f32, stage_y: f32, delta_x: f32, delta_y: f32) -> bool {
        let Some(o) = self.outer() else { return true };
        let actor = actor_of(&*o);
        let mut d = Vec2::new(delta_x, delta_y);
        stage_to_local_amount(&actor, &mut d);
        let mut c = Vec2::new(stage_x, stage_y);
        actor.stage_to_local_coordinates(&mut c);
        with_event(&*o, |e| o.pan(e, c.x, c.y, d.x, d.y));
        true
    }

    fn zoom(&mut self, initial_distance: f32, distance: f32) -> bool {
        let Some(o) = self.outer() else { return true };
        with_event(&*o, |e| o.zoom(e, initial_distance, distance));
        true
    }

    fn pinch(&mut self, stage_initial_pointer1: &Vec2, stage_initial_pointer2: &Vec2, stage_pointer1: &Vec2, stage_pointer2: &Vec2) -> bool {
        let Some(o) = self.outer() else { return true };
        let actor = actor_of(&*o);
        self.initial_pointer1 = *stage_initial_pointer1;
        actor.stage_to_local_coordinates(&mut self.initial_pointer1);
        self.initial_pointer2 = *stage_initial_pointer2;
        actor.stage_to_local_coordinates(&mut self.initial_pointer2);
        self.pointer1 = *stage_pointer1;
        actor.stage_to_local_coordinates(&mut self.pointer1);
        self.pointer2 = *stage_pointer2;
        actor.stage_to_local_coordinates(&mut self.pointer2);
        let (i1, i2, p1, p2) = (self.initial_pointer1, self.initial_pointer2, self.pointer1, self.pointer2);
        with_event(&*o, |e| o.pinch(e, &i1, &i2, &p1, &p2));
        true
    }
}

impl ElementGestureListener {
    /// `ElementGestureListener()` (tap square 20, tap count interval 0.4, long press 1.1, max fling delay 0.15), for the
    /// listener `outer` (the object that contains this part).
    pub fn new(outer: Weak<dyn ElementGestureListenerT>) -> Self {
        Self::new_params(outer, 20.0, 0.4, 1.1, 0.15)
    }

    /// @see GestureDetector#GestureDetector(float, float, float, float, GestureListener)
    pub fn new_params(outer: Weak<dyn ElementGestureListenerT>, half_tap_square_size: f32, tap_count_interval: f32, long_press_duration: f32, max_fling_delay: f32) -> Self {
        let inner = Inner {
            outer: outer.clone(),
            initial_pointer1: Vec2::new(0.0, 0.0),
            initial_pointer2: Vec2::new(0.0, 0.0),
            pointer1: Vec2::new(0.0, 0.0),
            pointer2: Vec2::new(0.0, 0.0),
        };
        ElementGestureListener {
            outer,
            detector: RefCell::new(GestureDetector::new_square(half_tap_square_size, tap_count_interval, long_press_duration, max_fling_delay, Rc::new(RefCell::new(inner)))),
            event: Cell::new(std::ptr::null()),
            actor: RefCell::new(None),
            touch_down_target: RefCell::new(None),
        }
    }

    /// `handle(SceneEvent e)` (the base behaviour).
    pub fn handle_(&self, e: &dyn SceneEvent) -> bool {
        let Some(event) = e.as_any().downcast_ref::<InputEvent>() else { return false };
        let Some(outer) = self.outer.upgrade() else { return false };

        match event.type_.get() {
            Some(InputEventType::touchDown) => {
                let actor = event.base.listener();
                *self.actor.borrow_mut() = actor.clone();
                *self.touch_down_target.borrow_mut() = event.base.target();
                self.detector.borrow_mut().touch_down_f(event.stage_x.get(), event.stage_y.get(), event.pointer.get(), event.key_code.get());
                let actor = actor.unwrap_or_else(|| panic!("NullPointerException: listenerActor is null"));
                let mut c = Vec2::new(event.stage_x.get(), event.stage_y.get());
                actor.stage_to_local_coordinates(&mut c);
                outer.touch_down(event, c.x, c.y, event.pointer.get(), event.key_code.get());
                true
            }
            Some(InputEventType::touchUp) => {
                if event.is_touch_focus_cancel() {
                    return false;
                }
                self.event.set(event as *const InputEvent);
                let actor = event.base.listener();
                *self.actor.borrow_mut() = actor.clone();
                self.detector.borrow_mut().touch_up_f(event.stage_x.get(), event.stage_y.get(), event.pointer.get(), event.key_code.get());
                let actor = actor.unwrap_or_else(|| panic!("NullPointerException: listenerActor is null"));
                let mut c = Vec2::new(event.stage_x.get(), event.stage_y.get());
                actor.stage_to_local_coordinates(&mut c);
                outer.touch_up(event, c.x, c.y, event.pointer.get(), event.key_code.get());
                self.event.set(std::ptr::null());
                true
            }
            Some(InputEventType::touchDragged) => {
                self.event.set(event as *const InputEvent);
                *self.actor.borrow_mut() = event.base.listener();
                self.detector.borrow_mut().touch_dragged_f(event.stage_x.get(), event.stage_y.get(), event.pointer.get());
                self.event.set(std::ptr::null());
                true
            }
            _ => false,
        }
    }

    pub fn get_gesture_detector(&self) -> std::cell::RefMut<'_, GestureDetector> {
        self.detector.borrow_mut()
    }

    pub fn get_touch_down_target(&self) -> Option<ElementRef> {
        self.touch_down_target.borrow().clone()
    }
}

/// A plain `new ElementGestureListener(){...}` whose overridable methods are all no-ops.
pub struct BaseElementGestureListener {
    pub gesture: ElementGestureListener,
}

impl BaseElementGestureListener {
    pub fn new() -> Rc<BaseElementGestureListener> {
        Rc::new_cyclic(|w: &Weak<BaseElementGestureListener>| BaseElementGestureListener { gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>) })
    }
}

impl ElementGestureListenerT for BaseElementGestureListener {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }
}

crate::element_gesture_listener_impl!(BaseElementGestureListener);
