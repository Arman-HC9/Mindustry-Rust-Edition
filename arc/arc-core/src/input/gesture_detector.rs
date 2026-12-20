// port of: Arc-160.8/arc-core/src/arc/input/GestureDetector.java

//! `InputProcessor` implementation that detects gestures (tap, long press, fling, pan, zoom, pinch) and hands them to a
//! `GestureListener`.
//! @author mzechner
//!
//! Port notes: the listener is shared (`Rc<RefCell<dyn GestureListener>>`); the long press timer task reads and writes
//! `longPressFired` and `pointer1`, which are therefore shared cells. The `int` input methods are the `InputProcessor`
//! implementation, the `float` overloads are `touch_down_f`, `touch_dragged_f` and `touch_up_f`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::input_processor::InputProcessor;
use super::key_code::KeyCode;
use crate::core::Core;
use crate::math::geom::vec2::Vec2;
use crate::math::geom::vector::Vector;
use crate::util::time::Time;
use crate::util::timer::{Task, Timer};

/// Register an instance of this class with a `GestureDetector` to receive gestures such as taps, long presses, flings,
/// panning or pinch zooming. Each method returns a boolean indicating if the event should be handed to the next listener (false
/// to hand it to the next listener, true otherwise).
/// @author mzechner
pub trait GestureListener {
    /// @see InputProcessor#touchDown(int, int, int, KeyCode)
    fn touch_down(&mut self, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        false
    }

    /// Called when a tap occured. A tap happens if a touch went down on the screen and was lifted again without moving outside
    /// of the tap square. The tap square is a rectangular area around the initial touch position as specified on construction
    /// time of the `GestureDetector`.
    /// @param count the number of taps.
    fn tap(&mut self, _x: f32, _y: f32, _count: i32, _button: KeyCode) -> bool {
        false
    }

    fn long_press(&mut self, _x: f32, _y: f32) -> bool {
        false
    }

    /// Called when the user dragged a finger over the screen and lifted it. Reports the last known velocity of the finger in
    /// pixels per second.
    /// @param velocityX velocity on x in seconds
    /// @param velocityY velocity on y in seconds
    fn fling(&mut self, _velocity_x: f32, _velocity_y: f32, _button: KeyCode) -> bool {
        false
    }

    /// Called when the user drags a finger over the screen.
    /// @param deltaX the difference in pixels to the last drag event on x.
    /// @param deltaY the difference in pixels to the last drag event on y.
    fn pan(&mut self, _x: f32, _y: f32, _delta_x: f32, _delta_y: f32) -> bool {
        false
    }

    /// Called when no longer panning.
    fn pan_stop(&mut self, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        false
    }

    /// Called when the user performs a pinch zoom gesture. The original distance is the distance in pixels when the gesture
    /// started.
    /// @param initialDistance distance between fingers when the gesture started.
    /// @param distance current distance between fingers.
    fn zoom(&mut self, _initial_distance: f32, _distance: f32) -> bool {
        false
    }

    /// Called when a user performs a pinch zoom gesture. Reports the initial positions of the two involved fingers and their
    /// current positions.
    fn pinch(&mut self, _initial_pointer1: &Vec2, _initial_pointer2: &Vec2, _pointer1: &Vec2, _pointer2: &Vec2) -> bool {
        false
    }

    /// Called when no longer pinching.
    fn pinch_stop(&mut self) {}
}

pub type GestureListenerRef = Rc<RefCell<dyn GestureListener>>;

const SAMPLE_SIZE: usize = 10;

#[derive(Clone, Debug)]
pub struct VelocityTracker {
    pub sample_size: i32,
    pub last_x: f32,
    pub last_y: f32,
    pub delta_x: f32,
    pub delta_y: f32,
    pub last_time: i64,
    pub num_samples: i32,
    pub mean_x: [f32; SAMPLE_SIZE],
    pub mean_y: [f32; SAMPLE_SIZE],
    pub mean_time: [i64; SAMPLE_SIZE],
}

impl Default for VelocityTracker {
    fn default() -> Self {
        VelocityTracker {
            sample_size: SAMPLE_SIZE as i32,
            last_x: 0.0,
            last_y: 0.0,
            delta_x: 0.0,
            delta_y: 0.0,
            last_time: 0,
            num_samples: 0,
            mean_x: [0.0; SAMPLE_SIZE],
            mean_y: [0.0; SAMPLE_SIZE],
            mean_time: [0; SAMPLE_SIZE],
        }
    }
}

impl VelocityTracker {
    pub fn start(&mut self, x: f32, y: f32, time_stamp: i64) {
        self.last_x = x;
        self.last_y = y;
        self.delta_x = 0.0;
        self.delta_y = 0.0;
        self.num_samples = 0;
        for i in 0..self.sample_size as usize {
            self.mean_x[i] = 0.0;
            self.mean_y[i] = 0.0;
            self.mean_time[i] = 0;
        }
        self.last_time = time_stamp;
    }

    pub fn update(&mut self, x: f32, y: f32, curr_time: i64) {
        self.delta_x = x - self.last_x;
        self.delta_y = y - self.last_y;
        self.last_x = x;
        self.last_y = y;
        let delta_time = curr_time.wrapping_sub(self.last_time);
        self.last_time = curr_time;
        let index = (self.num_samples % self.sample_size) as usize;
        self.mean_x[index] = self.delta_x;
        self.mean_y[index] = self.delta_y;
        self.mean_time[index] = delta_time;
        self.num_samples += 1;
    }

    pub fn get_velocity_x(&self) -> f32 {
        let mean_x = self.get_average_f(&self.mean_x, self.num_samples);
        let mean_time = self.get_average_l(&self.mean_time, self.num_samples) as f32 / 1000000000.0;
        if mean_time == 0.0 {
            return 0.0;
        }
        mean_x / mean_time
    }

    pub fn get_velocity_y(&self) -> f32 {
        let mean_y = self.get_average_f(&self.mean_y, self.num_samples);
        let mean_time = self.get_average_l(&self.mean_time, self.num_samples) as f32 / 1000000000.0;
        if mean_time == 0.0 {
            return 0.0;
        }
        mean_y / mean_time
    }

    fn get_average_f(&self, values: &[f32], num_samples: i32) -> f32 {
        let num_samples = self.sample_size.min(num_samples);
        let mut sum = 0.0f32;
        for v in values.iter().take(num_samples.max(0) as usize) {
            sum += v;
        }
        sum / num_samples as f32
    }

    fn get_average_l(&self, values: &[i64], num_samples: i32) -> i64 {
        let num_samples = self.sample_size.min(num_samples);
        let mut sum: i64 = 0;
        for v in values.iter().take(num_samples.max(0) as usize) {
            sum = sum.wrapping_add(*v);
        }
        if num_samples == 0 {
            return 0;
        }
        sum / num_samples as i64
    }

    #[allow(dead_code)]
    fn get_sum(&self, values: &[f32], num_samples: i32) -> f32 {
        let num_samples = self.sample_size.min(num_samples);
        let mut sum = 0.0f32;
        for v in values.iter().take(num_samples.max(0) as usize) {
            sum += v;
        }
        if num_samples == 0 {
            return 0.0;
        }
        sum
    }
}

pub struct GestureDetector {
    listener: GestureListenerRef,
    tracker: VelocityTracker,
    pointer2: Vec2,
    initial_pointer1: Vec2,
    initial_pointer2: Vec2,
    long_press_fired: Rc<Cell<bool>>,
    pointer1: Rc<Cell<Vec2>>,
    long_press_task: Task,
    tap_rectangle_width: f32,
    tap_rectangle_height: f32,
    tap_count_interval: i64,
    long_press_seconds: f32,
    max_fling_delay: i64,
    in_tap_rectangle: bool,
    tap_count: i32,
    last_tap_time: i64,
    last_tap_x: f32,
    last_tap_y: f32,
    last_tap_pointer: i32,
    last_tap_button: Option<KeyCode>,
    pinching: bool,
    panning: bool,
    tap_rectangle_center_x: f32,
    tap_rectangle_center_y: f32,
    gesture_start_time: i64,
}

impl GestureDetector {
    /// Creates a new GestureDetector with default values: halfTapSquareSize=20, tapCountInterval=0.4f, longPressDuration=1.1f,
    /// maxFlingDelay=0.15f.
    pub fn new(listener: GestureListenerRef) -> Self {
        Self::new_square(20.0, 0.4, 1.1, 0.15, listener)
    }

    /// @param halfTapSquareSize half width in pixels of the square around an initial touch event, see
    /// `GestureListener#tap(float, float, int, KeyCode)`.
    /// @param tapCountInterval time in seconds that must pass for two touch down/up sequences to be detected as consecutive taps.
    /// @param longPressDuration time in seconds that must pass for the detector to fire a
    /// `GestureListener#longPress(float, float)` event.
    /// @param maxFlingDelay time in seconds the finger must have been dragged for a fling event to be fired, see
    /// `GestureListener#fling(float, float, KeyCode)`
    pub fn new_square(half_tap_square_size: f32, tap_count_interval: f32, long_press_duration: f32, max_fling_delay: f32, listener: GestureListenerRef) -> Self {
        Self::new_rectangle(half_tap_square_size, half_tap_square_size, tap_count_interval, long_press_duration, max_fling_delay, listener)
    }

    /// @param halfTapRectangleWidth half width in pixels of the rectangle around an initial touch event, see
    /// `GestureListener#tap(float, float, int, KeyCode)`.
    /// @param halfTapRectangleHeight half height in pixels of the rectangle around an initial touch event, see
    /// `GestureListener#tap(float, float, int, KeyCode)`.
    /// @param tapCountInterval time in seconds that must pass for two touch down/up sequences to be detected as consecutive taps.
    /// @param longPressDuration time in seconds that must pass for the detector to fire a
    /// `GestureListener#longPress(float, float)` event.
    /// @param maxFlingDelay time in seconds the finger must have been dragged for a fling event to be fired, see
    /// `GestureListener#fling(float, float, KeyCode)`
    pub fn new_rectangle(
        half_tap_rectangle_width: f32,
        half_tap_rectangle_height: f32,
        tap_count_interval: f32,
        long_press_duration: f32,
        max_fling_delay: f32,
        listener: GestureListenerRef,
    ) -> Self {
        let long_press_fired = Rc::new(Cell::new(false));
        let pointer1 = Rc::new(Cell::new(Vec2::default()));
        let long_press_task = {
            let (fired, pointer1, listener) = (long_press_fired.clone(), pointer1.clone(), listener.clone());
            Task::new(move || {
                if !fired.get() {
                    let p = pointer1.get();
                    let r = listener.borrow_mut().long_press(p.x, p.y);
                    fired.set(r);
                }
            })
        };
        GestureDetector {
            listener,
            tracker: VelocityTracker::default(),
            pointer2: Vec2::default(),
            initial_pointer1: Vec2::default(),
            initial_pointer2: Vec2::default(),
            long_press_fired,
            pointer1,
            long_press_task,
            tap_rectangle_width: half_tap_rectangle_width,
            tap_rectangle_height: half_tap_rectangle_height,
            tap_count_interval: (tap_count_interval * 1000000000.0) as i64,
            long_press_seconds: long_press_duration,
            max_fling_delay: (max_fling_delay * 1000000000.0) as i64,
            in_tap_rectangle: false,
            tap_count: 0,
            last_tap_time: 0,
            last_tap_x: 0.0,
            last_tap_y: 0.0,
            last_tap_pointer: 0,
            last_tap_button: None,
            pinching: false,
            panning: false,
            tap_rectangle_center_x: 0.0,
            tap_rectangle_center_y: 0.0,
            gesture_start_time: 0,
        }
    }

    pub fn get_listener(&self) -> GestureListenerRef {
        self.listener.clone()
    }

    /// `touchDown(float x, float y, int pointer, KeyCode button)`
    pub fn touch_down_f(&mut self, x: f32, y: f32, pointer: i32, button: KeyCode) -> bool {
        if pointer > 1 {
            return false;
        }

        if pointer == 0 {
            self.pointer1.set(Vec2::new(x, y));
            self.gesture_start_time = Core::input().get_current_event_time();
            self.tracker.start(x, y, self.gesture_start_time);
            if Core::input().is_touched_pointer(1) {
                // Start pinch.
                self.in_tap_rectangle = false;
                self.pinching = true;
                self.initial_pointer1 = self.pointer1.get();
                self.initial_pointer2 = self.pointer2;
                self.long_press_task.cancel();
            } else {
                // Normal touch down.
                self.in_tap_rectangle = true;
                self.pinching = false;
                self.long_press_fired.set(false);
                self.tap_rectangle_center_x = x;
                self.tap_rectangle_center_y = y;
                if !self.long_press_task.is_scheduled() {
                    Timer::schedule(&self.long_press_task, self.long_press_seconds);
                }
            }
        } else {
            // Start pinch.
            self.pointer2 = Vec2::new(x, y);
            self.in_tap_rectangle = false;
            self.pinching = true;
            self.initial_pointer1 = self.pointer1.get();
            self.initial_pointer2 = self.pointer2;
            self.long_press_task.cancel();
        }
        self.listener.borrow_mut().touch_down(x, y, pointer, button)
    }

    /// `touchDragged(float x, float y, int pointer)`
    pub fn touch_dragged_f(&mut self, x: f32, y: f32, pointer: i32) -> bool {
        if pointer > 1 {
            return false;
        }
        if self.long_press_fired.get() {
            return false;
        }

        if pointer == 0 {
            self.pointer1.set(Vec2::new(x, y));
        } else {
            self.pointer2 = Vec2::new(x, y);
        }

        // handle pinch zoom
        if self.pinching {
            let p1 = self.pointer1.get();
            let mut listener = self.listener.borrow_mut();
            let result = listener.pinch(&self.initial_pointer1, &self.initial_pointer2, &p1, &self.pointer2);
            return listener.zoom(self.initial_pointer1.dst(&self.initial_pointer2), p1.dst(&self.pointer2)) || result;
        }

        // update tracker
        self.tracker.update(x, y, Core::input().get_current_event_time());

        // check if we are still tapping.
        if self.in_tap_rectangle && !self.is_within_tap_rectangle(x, y, self.tap_rectangle_center_x, self.tap_rectangle_center_y) {
            self.long_press_task.cancel();
            self.in_tap_rectangle = false;
        }

        // if we have left the tap square, we are panning
        if !self.in_tap_rectangle {
            self.panning = true;
            return self.listener.borrow_mut().pan(x, y, self.tracker.delta_x, self.tracker.delta_y);
        }

        false
    }

    /// `touchUp(float x, float y, int pointer, KeyCode button)`
    pub fn touch_up_f(&mut self, x: f32, y: f32, pointer: i32, button: KeyCode) -> bool {
        if pointer > 1 {
            return false;
        }

        // check if we are still tapping.
        if self.in_tap_rectangle && !self.is_within_tap_rectangle(x, y, self.tap_rectangle_center_x, self.tap_rectangle_center_y) {
            self.in_tap_rectangle = false;
        }

        let was_panning = self.panning;
        self.panning = false;

        self.long_press_task.cancel();
        if self.long_press_fired.get() {
            return false;
        }

        if self.in_tap_rectangle {
            // handle taps
            if self.last_tap_button != Some(button)
                || self.last_tap_pointer != pointer
                || Time::nanos().wrapping_sub(self.last_tap_time) > self.tap_count_interval
                || !self.is_within_tap_rectangle(x, y, self.last_tap_x, self.last_tap_y)
            {
                self.tap_count = 0;
            }
            self.tap_count += 1;
            self.last_tap_time = Time::nanos();
            self.last_tap_x = x;
            self.last_tap_y = y;
            self.last_tap_button = Some(button);
            self.last_tap_pointer = pointer;
            self.gesture_start_time = 0;
            return self.listener.borrow_mut().tap(x, y, self.tap_count, button);
        }

        if self.pinching {
            // handle pinch end
            self.pinching = false;
            self.listener.borrow_mut().pinch_stop();
            self.panning = true;
            // we are in pan mode again, reset velocity tracker
            if pointer == 0 {
                // first pointer has lifted off, set up panning to use the second pointer...
                self.tracker.start(self.pointer2.x, self.pointer2.y, Core::input().get_current_event_time());
            } else {
                // second pointer has lifted off, set up panning to use the first pointer...
                let p1 = self.pointer1.get();
                self.tracker.start(p1.x, p1.y, Core::input().get_current_event_time());
            }
            return false;
        }

        // handle no longer panning
        let mut handled = false;
        if was_panning && !self.panning {
            handled = self.listener.borrow_mut().pan_stop(x, y, pointer, button);
        }

        // handle fling
        self.gesture_start_time = 0;
        let time = Core::input().get_current_event_time();
        if time.wrapping_sub(self.tracker.last_time) < self.max_fling_delay {
            self.tracker.update(x, y, time);
            handled = self.listener.borrow_mut().fling(self.tracker.get_velocity_x(), self.tracker.get_velocity_y(), button) || handled;
        }
        handled
    }

    /// No further gesture events will be triggered for the current touch, if any.
    pub fn cancel(&mut self) {
        self.long_press_task.cancel();
        self.long_press_fired.set(true);
    }

    /// @return whether the user touched the screen long enough to trigger a long press event.
    pub fn is_long_pressed(&self) -> bool {
        self.is_long_pressed_for(self.long_press_seconds)
    }

    /// @param duration
    /// @return whether the user touched the screen for as much or more than the given duration.
    pub fn is_long_pressed_for(&self, duration: f32) -> bool {
        if self.gesture_start_time == 0 {
            return false;
        }
        Time::nanos().wrapping_sub(self.gesture_start_time) > (duration * 1000000000.0) as i64
    }

    pub fn is_panning(&self) -> bool {
        self.panning
    }

    pub fn reset(&mut self) {
        self.gesture_start_time = 0;
        self.panning = false;
        self.in_tap_rectangle = false;
        self.tracker.last_time = 0;
    }

    fn is_within_tap_rectangle(&self, x: f32, y: f32, center_x: f32, center_y: f32) -> bool {
        (x - center_x).abs() < self.tap_rectangle_width && (y - center_y).abs() < self.tap_rectangle_height
    }

    /// The tap square will not longer be used for the current touch.
    pub fn invalidate_tap_square(&mut self) {
        self.in_tap_rectangle = false;
    }

    pub fn set_tap_square_size(&mut self, half_tap_square_size: f32) {
        self.set_tap_rectangle_size(half_tap_square_size, half_tap_square_size);
    }

    pub fn set_tap_rectangle_size(&mut self, half_tap_rectangle_width: f32, half_tap_rectangle_height: f32) {
        self.tap_rectangle_width = half_tap_rectangle_width;
        self.tap_rectangle_height = half_tap_rectangle_height;
    }

    /// @param tapCountInterval time in seconds that must pass for two touch down/up sequences to be detected as consecutive taps.
    pub fn set_tap_count_interval(&mut self, tap_count_interval: f32) {
        self.tap_count_interval = (tap_count_interval * 1000000000.0) as i64;
    }

    pub fn set_long_press_seconds(&mut self, long_press_seconds: f32) {
        self.long_press_seconds = long_press_seconds;
    }

    pub fn set_max_fling_delay(&mut self, max_fling_delay: i64) {
        self.max_fling_delay = max_fling_delay;
    }
}

impl InputProcessor for GestureDetector {
    fn touch_down(&mut self, x: i32, y: i32, pointer: i32, button: KeyCode) -> bool {
        self.touch_down_f(x as f32, y as f32, pointer, button)
    }

    fn touch_dragged(&mut self, x: i32, y: i32, pointer: i32) -> bool {
        self.touch_dragged_f(x as f32, y as f32, pointer)
    }

    fn touch_up(&mut self, x: i32, y: i32, pointer: i32, button: KeyCode) -> bool {
        self.touch_up_f(x as f32, y as f32, pointer, button)
    }
}
