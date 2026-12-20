// port of: Arc-160.8/arc-core/src/arc/scene/event/DragListener.java

//! Detects mouse or finger touch drags on an element. A touch must go down over the element and a drag won't start until it is
//! moved outside the tap square. Any touch (not just the first) will trigger this listener. While pressed, other touch downs
//! are ignored.
//! @author Nathan Sweet
//!
//! Port notes: the Java `touchDown`/`touchUp` take an `int button`, so they are overloads that `InputListener.handle` never
//! calls (they are [`DragListener::touch_down_int`] / [`DragListener::touch_up_int`]); only `touchDragged` overrides. The
//! overridable `dragStart`/`drag`/`dragStop` are in [`DragListenerT`].

use std::cell::Cell;

use super::input_event::InputEvent;
use super::input_listener::InputListener;

pub struct DragListener {
    tap_square_size: Cell<f32>,
    touch_down_x: Cell<f32>,
    touch_down_y: Cell<f32>,
    stage_touch_down_x: Cell<f32>,
    stage_touch_down_y: Cell<f32>,
    pressed_pointer: Cell<i32>,
    button: Cell<i32>,
    dragging: Cell<bool>,
    delta_x: Cell<f32>,
    delta_y: Cell<f32>,
}

impl Default for DragListener {
    fn default() -> Self {
        Self::new()
    }
}

/// The overridable part of `DragListener`.
#[allow(unused_variables)]
pub trait DragListenerT: InputListener {
    fn drag_listener(&self) -> &DragListener;

    fn drag_start(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {}

    fn drag(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {}

    fn drag_stop(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {}
}

impl DragListener {
    pub fn new() -> Self {
        DragListener {
            tap_square_size: Cell::new(14.0),
            touch_down_x: Cell::new(-1.0),
            touch_down_y: Cell::new(-1.0),
            stage_touch_down_x: Cell::new(-1.0),
            stage_touch_down_y: Cell::new(-1.0),
            pressed_pointer: Cell::new(-1),
            button: Cell::new(0),
            dragging: Cell::new(false),
            delta_x: Cell::new(0.0),
            delta_y: Cell::new(0.0),
        }
    }

    /// `touchDown(InputEvent event, float x, float y, int pointer, int button)` (never called by `handle`)
    pub fn touch_down_int(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, button: i32) -> bool {
        if self.pressed_pointer.get() != -1 {
            return false;
        }
        if pointer == 0 && self.button.get() != -1 && button != self.button.get() {
            return false;
        }
        self.pressed_pointer.set(pointer);
        self.touch_down_x.set(x);
        self.touch_down_y.set(y);
        self.stage_touch_down_x.set(event.stage_x.get());
        self.stage_touch_down_y.set(event.stage_y.get());
        true
    }

    /// `touchDragged`
    pub fn touch_dragged_<L: DragListenerT + ?Sized>(this: &L, event: &InputEvent, x: f32, y: f32, pointer: i32) {
        let s = this.drag_listener();
        if pointer != s.pressed_pointer.get() {
            return;
        }
        if !s.dragging.get() && ((s.touch_down_x.get() - x).abs() > s.tap_square_size.get() || (s.touch_down_y.get() - y).abs() > s.tap_square_size.get()) {
            s.dragging.set(true);
            this.drag_start(event, x, y, pointer);
            s.delta_x.set(x);
            s.delta_y.set(y);
        }
        if s.dragging.get() {
            s.delta_x.set(s.delta_x.get() - x);
            s.delta_y.set(s.delta_y.get() - y);
            this.drag(event, x, y, pointer);
            s.delta_x.set(x);
            s.delta_y.set(y);
        }
    }

    /// `touchUp(InputEvent event, float x, float y, int pointer, int button)` (never called by `handle`)
    pub fn touch_up_int<L: DragListenerT + ?Sized>(this: &L, event: &InputEvent, x: f32, y: f32, pointer: i32, _button: i32) {
        let s = this.drag_listener();
        if pointer == s.pressed_pointer.get() {
            if s.dragging.get() {
                this.drag_stop(event, x, y, pointer);
            }
            s.cancel();
        }
    }

    /// If a drag is in progress, no further drag methods will be called until a new drag is started.
    pub fn cancel(&self) {
        self.dragging.set(false);
        self.pressed_pointer.set(-1);
    }

    /// Returns true if a touch has been dragged outside the tap square.
    pub fn is_dragging(&self) -> bool {
        self.dragging.get()
    }

    pub fn get_tap_square_size(&self) -> f32 {
        self.tap_square_size.get()
    }

    pub fn set_tap_square_size(&self, half_tap_square_size: f32) {
        self.tap_square_size.set(half_tap_square_size);
    }

    pub fn get_touch_down_x(&self) -> f32 {
        self.touch_down_x.get()
    }

    pub fn get_touch_down_y(&self) -> f32 {
        self.touch_down_y.get()
    }

    pub fn get_stage_touch_down_x(&self) -> f32 {
        self.stage_touch_down_x.get()
    }

    pub fn get_stage_touch_down_y(&self) -> f32 {
        self.stage_touch_down_y.get()
    }

    /// Returns the amount on the x axis that the touch has been dragged since the last drag event.
    pub fn get_delta_x(&self) -> f32 {
        self.delta_x.get()
    }

    /// Returns the amount on the y axis that the touch has been dragged since the last drag event.
    pub fn get_delta_y(&self) -> f32 {
        self.delta_y.get()
    }

    pub fn get_button(&self) -> i32 {
        self.button.get()
    }

    /// Sets the button to listen for, all other buttons are ignored. Default is `KeyCode#mouseLeft`. Use -1 for any button.
    pub fn set_button(&self, button: i32) {
        self.button.set(button);
    }
}

impl InputListener for DragListener {
    fn touch_dragged(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {
        DragListener::touch_dragged_(self, event, x, y, pointer);
    }
}

impl DragListenerT for DragListener {
    fn drag_listener(&self) -> &DragListener {
        self
    }
}
