// port of: Arc-160.8/arc-core/src/arc/scene/event/InputEvent.java

//! Event for actor input: touch, mouse, keyboard, and scroll.
//!
//! Port notes: a `null` key code is `KeyCode::unset`; a `null` type is `None`. Events are pooled like the Java code
//! (`InputEvent::obtain`/`free`): `reset()` keeps most fields, so a reused event carries the previous values.

use crate::scene::element::ElementExt;
use std::any::Any;
use std::cell::{Cell, RefCell};

use super::scene_event::{SceneEvent, SceneEventBase};
use crate::input::key_code::KeyCode;
use crate::math::geom::vec2::Vec2;
use crate::scene::element::{Element, ElementRef};

crate::java_enum! {
    /// Types of low-level input events supported by scene2d.
    pub enum InputEventType {
        /// A new touch for a pointer on the stage was detected
        touchDown,
        /// A pointer has stopped touching the stage.
        touchUp,
        /// A pointer that is touching the stage has moved.
        touchDragged,
        /// The mouse pointer has moved (without a mouse button being active).
        mouseMoved,
        /// The mouse pointer or an active touch have entered (i.e., `hit`) an element.
        enter,
        /// The mouse pointer or an active touch have exited an element.
        exit,
        /// The mouse scroll wheel has changed.
        scrolled,
        /// A keyboard key has been pressed.
        keyDown,
        /// A keyboard key has been released.
        keyUp,
        /// A keyboard key has been pressed and released.
        keyTyped,
    }
}

pub struct InputEvent {
    pub base: SceneEventBase,
    pub type_: Cell<Option<InputEventType>>,
    pub stage_x: Cell<f32>,
    pub stage_y: Cell<f32>,
    pub pointer: Cell<i32>,
    pub scroll_amount_x: Cell<f32>,
    pub scroll_amount_y: Cell<f32>,
    pub key_code: Cell<KeyCode>,
    pub character: Cell<u16>,
    pub related_actor: RefCell<Option<ElementRef>>,
}

impl Default for InputEvent {
    fn default() -> Self {
        InputEvent {
            base: SceneEventBase::new(),
            type_: Cell::new(None),
            stage_x: Cell::new(0.0),
            stage_y: Cell::new(0.0),
            pointer: Cell::new(0),
            scroll_amount_x: Cell::new(0.0),
            scroll_amount_y: Cell::new(0.0),
            key_code: Cell::new(KeyCode::unset),
            character: Cell::new(0),
            related_actor: RefCell::new(None),
        }
    }
}

impl InputEvent {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets actorCoords to this event's coordinates relative to the specified actor.
    /// @param actorCoords Output for resulting coordinates.
    pub fn to_coordinates<'a>(&self, actor: &dyn Element, actor_coords: &'a mut Vec2) -> &'a mut Vec2 {
        actor_coords.set_xy(self.stage_x.get(), self.stage_y.get());
        actor.stage_to_local_coordinates(actor_coords);
        actor_coords
    }

    /// Returns true of this event is a touchUp triggered by `Scene#cancelTouchFocus()`.
    pub fn is_touch_focus_cancel(&self) -> bool {
        self.stage_x.get() == i32::MIN as f32 || self.stage_y.get() == i32::MIN as f32
    }

    /// `Pools.obtain(InputEvent.class, InputEvent::new)`
    pub fn obtain() -> InputEvent {
        crate::util::pooling::pools::Pools::obtain_poolable(InputEvent::new)
    }

    /// `Pools.free(event)`
    pub fn free(self) {
        crate::util::pooling::pools::Pools::free(self);
    }

    pub fn related(&self) -> Option<ElementRef> {
        self.related_actor.borrow().clone()
    }

    pub fn event_type(&self) -> InputEventType {
        self.type_.get().unwrap_or_else(|| panic!("NullPointerException: event type is null"))
    }
}

impl SceneEvent for InputEvent {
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

    fn to_java_string(&self) -> String {
        self.event_type().name().to_string()
    }
}

impl crate::util::pooling::pool::Poolable for InputEvent {
    fn reset(&mut self) {
        SceneEvent::reset(self);
    }
}
