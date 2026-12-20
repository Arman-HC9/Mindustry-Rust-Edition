// port of: Arc-160.8/arc-core/src/arc/scene/event/InputListener.java

//! EventListener for low-level input events. Unpacks `InputEvent`s and calls the appropriate method. By default the methods
//! here do nothing with the event. Users are expected to override the methods they are interested in.
//! @author Nathan Sweet
//!
//! Port notes: the Java class is the trait [`InputListener`] (an anonymous subclass is a struct implementing it); `handle`
//! is [`InputListener::handle_input`], whose default is [`input_listener_handle`].

use std::any::Any;
use std::cell::RefCell;

use super::click_listener::ClickListenerT;
use super::event_listener::EventListener;
use super::input_event::{InputEvent, InputEventType};
use super::scene_event::SceneEvent;
use crate::input::key_code::KeyCode;
use crate::math::geom::vec2::Vec2;
use crate::scene::element::ElementRef;

thread_local! {
    static TMP_COORDS: RefCell<Vec2> = RefCell::new(Vec2::default());
}

#[allow(unused_variables)]
pub trait InputListener: Any {
    /// `handle(SceneEvent e)`
    fn handle_input(&self, e: &dyn SceneEvent) -> bool {
        input_listener_handle(self, e)
    }

    /// Called when a mouse button or a finger touch goes down on the element. If true is returned, this listener will
    /// receive all touchDragged and touchUp events, even those not over this element, until touchUp is received. Also when
    /// true is returned, the event is `handled`.
    fn touch_down(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) -> bool {
        false
    }

    /// Called when a mouse button or a finger touch goes up anywhere, but only if touchDown previously returned true for the
    /// mouse button or touch. The touchUp event is always `handled`.
    fn touch_up(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) {}

    /// Called when a mouse button or a finger touch is moved anywhere, but only if touchDown previously returned true for the
    /// mouse button or touch. The touchDragged event is always `handled`.
    fn touch_dragged(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {}

    /// Called any time the mouse is moved when a button is not down. This event only occurs on the desktop. When true is
    /// returned, the event is `handled`.
    fn mouse_moved(&self, event: &InputEvent, x: f32, y: f32) -> bool {
        false
    }

    /// Called any time the mouse cursor or a finger touch is moved over an element. On the desktop, this event occurs even
    /// when no mouse buttons are pressed (pointer will be -1).
    /// @param fromActor May be null.
    fn enter(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, from_actor: Option<&ElementRef>) {}

    /// Called any time the mouse cursor or a finger touch is moved out of an element. On the desktop, this event occurs even
    /// when no mouse buttons are pressed (pointer will be -1).
    /// @param toActor May be null.
    fn exit(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, to_actor: Option<&ElementRef>) {}

    /// Called when the mouse wheel has been scrolled. When true is returned, the event is `handled`.
    fn scrolled(&self, event: &InputEvent, x: f32, y: f32, amount_x: f32, amount_y: f32) -> bool {
        false
    }

    /// Called when a key goes down. When true is returned, the event is `handled`.
    fn key_down(&self, event: &InputEvent, keycode: KeyCode) -> bool {
        false
    }

    /// Called when a key goes up. When true is returned, the event is `handled`.
    fn key_up(&self, event: &InputEvent, keycode: KeyCode) -> bool {
        false
    }

    /// Called when a key is typed. When true is returned, the event is `handled`.
    fn key_typed(&self, event: &InputEvent, character: u16) -> bool {
        false
    }

    /// `instanceof ClickListener`
    fn as_click(&self) -> Option<&dyn ClickListenerT> {
        None
    }
}

/// `InputListener.handle` (the base behaviour).
pub fn input_listener_handle<L: InputListener + ?Sized>(this: &L, e: &dyn SceneEvent) -> bool {
    let Some(event) = e.as_any().downcast_ref::<InputEvent>() else { return false };

    match event.event_type() {
        InputEventType::keyDown => return this.key_down(event, event.key_code.get()),
        InputEventType::keyUp => return this.key_up(event, event.key_code.get()),
        InputEventType::keyTyped => return this.key_typed(event, event.character.get()),
        _ => {}
    }

    let listener_actor = event.base.listener().unwrap_or_else(|| panic!("NullPointerException: listenerActor is null"));
    let (x, y) = TMP_COORDS.with(|t| {
        let mut t = t.borrow_mut();
        event.to_coordinates(&*listener_actor, &mut t);
        (t.x, t.y)
    });

    match event.event_type() {
        InputEventType::touchDown => this.touch_down(event, x, y, event.pointer.get(), event.key_code.get()),
        InputEventType::touchUp => {
            this.touch_up(event, x, y, event.pointer.get(), event.key_code.get());
            true
        }
        InputEventType::touchDragged => {
            this.touch_dragged(event, x, y, event.pointer.get());
            true
        }
        InputEventType::mouseMoved => this.mouse_moved(event, x, y),
        InputEventType::scrolled => this.scrolled(event, x, y, event.scroll_amount_x.get(), event.scroll_amount_y.get()),
        InputEventType::enter => {
            this.enter(event, x, y, event.pointer.get(), event.related().as_ref());
            false
        }
        InputEventType::exit => {
            this.exit(event, x, y, event.pointer.get(), event.related().as_ref());
            false
        }
        _ => false,
    }
}

impl<T: InputListener> EventListener for T {
    fn handle(&self, event: &dyn SceneEvent) -> bool {
        self.handle_input(event)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_click_listener(&self) -> Option<&dyn ClickListenerT> {
        self.as_click()
    }
}

/// A plain `new InputListener()`.
#[derive(Default)]
pub struct BaseInputListener;

impl InputListener for BaseInputListener {}
