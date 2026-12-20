// port of: Arc-160.8/arc-core/src/arc/scene/event/ClickListener.java

//! Detects mouse over, mouse or finger touch presses, and clicks on an element. A touch must go down over the element and is
//! considered pressed as long as it is over the element or within the `setTapSquareSize(float) tap square`. This behavior
//! makes it easier to press buttons on a touch interface when the initial touch happens near the edge of the element. Double
//! clicks can be detected using `getTapCount()`. Any touch (not just the first) will trigger this listener. While pressed,
//! other touch downs are ignored.
//! @author Nathan Sweet
//!
//! Port notes: a subclass is a struct holding a `ClickListener` that implements [`ClickListenerT`] (for `clicked`) and
//! [`InputListener`]; the [`click_listener_input!`](crate::click_listener_input) macro writes the `InputListener` methods
//! that forward to the `ClickListener` overrides (list only the ones the subclass does not override itself).

use crate::scene::element::ElementExt;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::input_event::InputEvent;
use super::input_listener::InputListener;
use crate::core::Core;
use crate::input::key_code::KeyCode;
use crate::scene::element::{Element, ElementRef};
use crate::util::time::Time;
use crate::util::tmp::Tmp;

thread_local! {
    static VISUAL_PRESSED_DURATION: Cell<f32> = const { Cell::new(0.1) };
    static CLICKED: RefCell<Rc<dyn Fn()>> = RefCell::new(Rc::new(|| {}));
}

pub struct ClickListener {
    pub tap_square_size: Cell<f32>,
    pub touch_down_x: Cell<f32>,
    pub touch_down_y: Cell<f32>,
    pub pressed_pointer: Cell<i32>,
    pub pressed_button: Cell<Option<KeyCode>>,
    pub button: Cell<Option<KeyCode>>,
    pub pressed: Cell<bool>,
    pub over: Cell<bool>,
    pub over_any: Cell<bool>,
    pub cancelled: Cell<bool>,
    pub visual_pressed_time: Cell<i64>,
    pub tap_count_interval: Cell<i64>,
    pub tap_count: Cell<i32>,
    pub last_tap_time: Cell<i64>,
    pub stop: Cell<bool>,
}

impl Default for ClickListener {
    fn default() -> Self {
        Self::new()
    }
}

/// The overridable part of `ClickListener` (`clicked`).
pub trait ClickListenerT: InputListener {
    fn click(&self) -> &ClickListener;

    /// Called when a click occurred.
    #[allow(unused_variables)]
    fn clicked(&self, event: &InputEvent, x: f32, y: f32) {}
}

impl ClickListener {
    pub fn new() -> Self {
        ClickListener {
            tap_square_size: Cell::new(14.0),
            touch_down_x: Cell::new(-1.0),
            touch_down_y: Cell::new(-1.0),
            pressed_pointer: Cell::new(-1),
            pressed_button: Cell::new(None),
            button: Cell::new(Some(KeyCode::mouseLeft)),
            pressed: Cell::new(false),
            over: Cell::new(false),
            over_any: Cell::new(false),
            cancelled: Cell::new(false),
            visual_pressed_time: Cell::new(0),
            tap_count_interval: Cell::new((0.4f32 * 1000000000i64 as f32) as i64),
            tap_count: Cell::new(0),
            last_tap_time: Cell::new(0),
            stop: Cell::new(false),
        }
    }

    /// `ClickListener(KeyCode button)`
    pub fn new_button(button: Option<KeyCode>) -> Self {
        let c = Self::new();
        c.button.set(button);
        c
    }

    /// `ClickListener.visualPressedDuration`
    pub fn visual_pressed_duration() -> f32 {
        VISUAL_PRESSED_DURATION.with(|v| v.get())
    }

    pub fn set_visual_pressed_duration(duration: f32) {
        VISUAL_PRESSED_DURATION.with(|v| v.set(duration));
    }

    /// `ClickListener.clicked` (the static runnable called on every click)
    pub fn set_global_clicked(r: Rc<dyn Fn()>) {
        CLICKED.with(|c| *c.borrow_mut() = r);
    }

    pub fn touch_down_<L: ClickListenerT + ?Sized>(this: &L, _event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) -> bool {
        let s = this.click();
        if s.pressed.get() {
            return false;
        }
        if pointer == 0 && s.button.get().is_some_and(|want| button != want) {
            return false;
        }
        s.pressed.set(true);
        s.pressed_pointer.set(pointer);
        s.pressed_button.set(Some(button));
        s.touch_down_x.set(x);
        s.touch_down_y.set(y);
        s.visual_pressed_time.set(Time::millis() + (Self::visual_pressed_duration() * 1000.0) as i64);
        true
    }

    pub fn touch_dragged_<L: ClickListenerT + ?Sized>(this: &L, event: &InputEvent, x: f32, y: f32, pointer: i32) {
        let s = this.click();
        if pointer != s.pressed_pointer.get() || s.cancelled.get() {
            return;
        }
        let listener_actor = event.base.listener().unwrap_or_else(|| panic!("NullPointerException: listenerActor is null"));
        s.pressed.set(s.is_over_element(&*listener_actor, x, y));
        if s.pressed.get() && pointer == 0 {
            if let Some(button) = s.button.get() {
                if !Core::input().key_down(button) {
                    s.pressed.set(false);
                }
            }
        }
        if !s.pressed.get() {
            // Once outside the tap square, don't use the tap square anymore.
            s.invalidate_tap_square();
        }
    }

    pub fn touch_up_<L: ClickListenerT + ?Sized>(this: &L, event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) {
        let s = this.click();
        if pointer == s.pressed_pointer.get() {
            if !s.cancelled.get() {
                let listener_actor = event.base.listener().unwrap_or_else(|| panic!("NullPointerException: listenerActor is null"));
                let mut touch_up_over = s.is_over_element(&*listener_actor, x, y);
                // Ignore touch up if the wrong mouse button.
                if touch_up_over && pointer == 0 && s.button.get().is_some_and(|want| button != want) {
                    touch_up_over = false;
                }
                if touch_up_over {
                    let time = Time::nanos();
                    if time.wrapping_sub(s.last_tap_time.get()) > s.tap_count_interval.get() {
                        s.tap_count.set(0);
                    }
                    s.tap_count.set(s.tap_count.get().wrapping_add(1));
                    s.last_tap_time.set(time);
                    let global = CLICKED.with(|c| c.borrow().clone());
                    global();
                    this.clicked(event, x, y);
                }
            }
            s.pressed.set(false);
            s.pressed_pointer.set(-1);
            s.pressed_button.set(None);
            s.cancelled.set(false);
        }
    }

    pub fn enter_<L: ClickListenerT + ?Sized>(this: &L, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _from_actor: Option<&ElementRef>) {
        let s = this.click();
        if pointer == -1 && !s.cancelled.get() {
            s.over.set(true);
        }
        if !s.cancelled.get() {
            s.over_any.set(true);
        }
    }

    pub fn exit_<L: ClickListenerT + ?Sized>(this: &L, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _to_actor: Option<&ElementRef>) {
        let s = this.click();
        if pointer == -1 && !s.cancelled.get() {
            s.over.set(false);
        }
        if !s.cancelled.get() {
            s.over_any.set(false);
        }
    }

    /// If a touch down is being monitored, the drag and touch up events are ignored until the next touch up.
    pub fn cancel(&self) {
        if self.pressed_pointer.get() == -1 {
            return;
        }
        self.cancelled.set(true);
        self.pressed.set(false);
    }

    /// Returns true if the specified position is over the specified element or within the tap square.
    /// (Java: `isOver(Element element, float x, float y)`)
    pub fn is_over_element(&self, element: &dyn Element, x: f32, y: f32) -> bool {
        let (sx, sy) = {
            let v = Tmp::v1();
            v.set_xy(x, y);
            element.local_to_stage_coordinates(v);
            (v.x, v.y)
        };
        let hit = Core::scene().hit(sx, sy, true);
        hit.is_some_and(|h| h.is_descendant_of(element))
    }

    /// `inTapSquare(float x, float y)`
    pub fn in_tap_square_xy(&self, x: f32, y: f32) -> bool {
        (self.touch_down_x.get() != -1.0 || self.touch_down_y.get() != -1.0)
            && (x - self.touch_down_x.get()).abs() < self.tap_square_size.get()
            && (y - self.touch_down_y.get()).abs() < self.tap_square_size.get()
    }

    pub fn in_tap_square(&self) -> bool {
        self.touch_down_x.get() != -1.0
    }

    /// The tap square will not longer be used for the current touch.
    pub fn invalidate_tap_square(&self) {
        self.touch_down_x.set(-1.0);
        self.touch_down_y.set(-1.0);
    }

    /// Returns true if a touch is over the element or within the tap square.
    pub fn is_pressed(&self) -> bool {
        self.pressed.get()
    }

    /// Returns true if a touch is over the element or within the tap square or has been very recently. This allows the UI to
    /// show a press and release that was so fast it occurred within a single frame.
    pub fn is_visual_pressed(&self) -> bool {
        if self.pressed.get() {
            return true;
        }
        if self.visual_pressed_time.get() <= 0 {
            return false;
        }
        if self.visual_pressed_time.get() > Time::millis() {
            return true;
        }
        self.visual_pressed_time.set(0);
        false
    }

    /// Returns true if the mouse or touch is over the element or pressed and within the tap square.
    pub fn is_over(&self) -> bool {
        self.over.get() || self.pressed.get()
    }

    pub fn get_tap_square_size(&self) -> f32 {
        self.tap_square_size.get()
    }

    pub fn set_tap_square_size(&self, half_tap_square_size: f32) {
        self.tap_square_size.set(half_tap_square_size);
    }

    /// @param tapCountInterval time in seconds that must pass for two touch down/up sequences to be detected as consecutive
    /// taps.
    pub fn set_tap_count_interval(&self, tap_count_interval: f32) {
        self.tap_count_interval.set((tap_count_interval * 1000000000i64 as f32) as i64);
    }

    /// Returns the number of taps within the tap count interval for the most recent click event.
    pub fn get_tap_count(&self) -> i32 {
        self.tap_count.get()
    }

    pub fn set_tap_count(&self, tap_count: i32) {
        self.tap_count.set(tap_count);
    }

    pub fn get_touch_down_x(&self) -> f32 {
        self.touch_down_x.get()
    }

    pub fn get_touch_down_y(&self) -> f32 {
        self.touch_down_y.get()
    }

    /// The button that initially pressed this button or -1 if the button is not pressed.
    pub fn get_pressed_button(&self) -> Option<KeyCode> {
        self.pressed_button.get()
    }

    /// The pointer that initially pressed this button or -1 if the button is not pressed.
    pub fn get_pressed_pointer(&self) -> i32 {
        self.pressed_pointer.get()
    }

    /// @see #setButton(KeyCode)
    pub fn get_button(&self) -> Option<KeyCode> {
        self.button.get()
    }

    /// Sets the button to listen for, all other buttons are ignored. Default is `KeyCode#mouseLeft`. Use null for any button.
    pub fn set_button(&self, button: Option<KeyCode>) {
        self.button.set(button);
    }
}

/// Writes `InputListener` methods that forward to the `ClickListener` overrides, for a type implementing `ClickListenerT`.
/// Names: `touch_down`, `touch_up`, `touch_dragged`, `enter`, `exit`, `as_click`, or `all`.
#[macro_export]
macro_rules! click_listener_input {
    (all) => {
        $crate::click_listener_input!(touch_down, touch_up, touch_dragged, enter, exit, as_click);
    };
    ($($m:ident),* $(,)?) => {
        $( $crate::click_listener_input!(@ $m); )*
    };
    (@touch_down) => {
        fn touch_down(&self, event: &$crate::scene::event::input_event::InputEvent, x: f32, y: f32, pointer: i32, button: $crate::input::key_code::KeyCode) -> bool {
            $crate::scene::event::click_listener::ClickListener::touch_down_(self, event, x, y, pointer, button)
        }
    };
    (@touch_up) => {
        fn touch_up(&self, event: &$crate::scene::event::input_event::InputEvent, x: f32, y: f32, pointer: i32, button: $crate::input::key_code::KeyCode) {
            $crate::scene::event::click_listener::ClickListener::touch_up_(self, event, x, y, pointer, button)
        }
    };
    (@touch_dragged) => {
        fn touch_dragged(&self, event: &$crate::scene::event::input_event::InputEvent, x: f32, y: f32, pointer: i32) {
            $crate::scene::event::click_listener::ClickListener::touch_dragged_(self, event, x, y, pointer)
        }
    };
    (@enter) => {
        fn enter(&self, event: &$crate::scene::event::input_event::InputEvent, x: f32, y: f32, pointer: i32, from_actor: Option<&$crate::scene::element::ElementRef>) {
            $crate::scene::event::click_listener::ClickListener::enter_(self, event, x, y, pointer, from_actor)
        }
    };
    (@exit) => {
        fn exit(&self, event: &$crate::scene::event::input_event::InputEvent, x: f32, y: f32, pointer: i32, to_actor: Option<&$crate::scene::element::ElementRef>) {
            $crate::scene::event::click_listener::ClickListener::exit_(self, event, x, y, pointer, to_actor)
        }
    };
    (@as_click) => {
        fn as_click(&self) -> Option<&dyn $crate::scene::event::click_listener::ClickListenerT> {
            Some(self)
        }
    };
}

impl InputListener for ClickListener {
    crate::click_listener_input!(all);
}

impl ClickListenerT for ClickListener {
    fn click(&self) -> &ClickListener {
        self
    }
}
