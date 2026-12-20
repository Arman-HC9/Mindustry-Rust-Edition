// port of: Arc-160.8/arc-core/src/arc/scene/event/DragScrollListener.java

//! Causes a scroll pane to scroll when a drag goes outside the bounds of the scroll pane. Attach the listener to the actor
//! which will cause scrolling when dragged, usually the scroll pane or the scroll pane's actor.
//!
//! If `ScrollPane#setFlickScroll(boolean)` is true, the scroll pane must have `ScrollPane#setCancelTouchFocus(boolean)`
//! false. When a drag starts that should drag rather than flick scroll, cancel the scroll pane's touch focus using
//! `stage.cancelTouchFocus(scrollPane);`. In this case the drag scroll listener must not be attached to the scroll pane,
//! else it would also lose touch focus. Instead it could be attached to the scroll pane actor.
//!
//! If using drag and drop, `DragAndDrop#setCancelTouchFocus(boolean)` must be false.
//! @author Nathan Sweet

use std::cell::Cell;
use std::rc::Rc;

use super::drag_listener::{DragListener, DragListenerT};
use super::input_event::InputEvent;
use super::input_listener::InputListener;
use crate::math::interp::{self, Interp};
use crate::scene::element::ElementExt;
use crate::scene::ui::scroll_pane::ScrollPane;
use crate::util::time::Time;
use crate::util::timer::{Task, Timer};

/// The speed parameters, shared with the scroll tasks.
struct Speed {
    interpolation: Cell<&'static dyn Interp>,
    min_speed: Cell<f32>,
    max_speed: Cell<f32>,
    tick_secs: Cell<f32>,
    start_time: Cell<i64>,
    ramp_time: Cell<i64>,
}

impl Speed {
    fn get_scroll_pixels(&self) -> f32 {
        self.interpolation
            .get()
            .apply_range(self.min_speed.get(), self.max_speed.get(), 1f32.min((Time::millis() - self.start_time.get()) as f32 / self.ramp_time.get() as f32))
    }
}

pub struct DragScrollListener {
    pub drag: DragListener,
    speed: Rc<Speed>,
    scroll: Rc<ScrollPane>,
    scroll_up: Task,
    scroll_down: Task,
}

impl DragScrollListener {
    pub fn new(scroll: Rc<ScrollPane>) -> DragScrollListener {
        let speed = Rc::new(Speed {
            interpolation: Cell::new(&*interp::exp5In),
            min_speed: Cell::new(15.0),
            max_speed: Cell::new(75.0),
            tick_secs: Cell::new(0.05),
            start_time: Cell::new(0),
            ramp_time: Cell::new(1750),
        });
        let task = |sign: f32| {
            let speed = speed.clone();
            let weak = Rc::downgrade(&scroll);
            Task::new(move || {
                if let Some(scroll) = weak.upgrade() {
                    scroll.set_scroll_y(scroll.get_scroll_y() + sign * speed.get_scroll_pixels());
                }
            })
        };
        let scroll_up = task(-1.0);
        let scroll_down = task(1.0);
        DragScrollListener { drag: DragListener::new(), speed, scroll, scroll_up, scroll_down }
    }

    pub fn setup(&self, min_speed_pixels: f32, max_speed_pixels: f32, tick_secs: f32, ramp_secs: f32) {
        self.speed.min_speed.set(min_speed_pixels);
        self.speed.max_speed.set(max_speed_pixels);
        self.speed.tick_secs.set(tick_secs);
        self.speed.ramp_time.set((ramp_secs * 1000.0) as i64);
    }

    pub fn get_scroll_pixels(&self) -> f32 {
        self.speed.get_scroll_pixels()
    }
}

impl InputListener for DragScrollListener {
    fn touch_dragged(&self, event: &InputEvent, x: f32, y: f32, pointer: i32) {
        DragListener::touch_dragged_(self, event, x, y, pointer);
    }
}

impl DragListenerT for DragScrollListener {
    fn drag_listener(&self) -> &DragListener {
        &self.drag
    }

    fn drag(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        let scroll = &self.scroll;
        if x >= 0.0 && x < scroll.get_width() {
            if y >= scroll.get_height() {
                self.scroll_down.cancel();
                if !self.scroll_up.is_scheduled() {
                    self.speed.start_time.set(Time::millis());
                    Timer::schedule_interval(&self.scroll_up, self.speed.tick_secs.get(), self.speed.tick_secs.get());
                }
                return;
            } else if y < 0.0 {
                self.scroll_up.cancel();
                if !self.scroll_down.is_scheduled() {
                    self.speed.start_time.set(Time::millis());
                    Timer::schedule_interval(&self.scroll_down, self.speed.tick_secs.get(), self.speed.tick_secs.get());
                }
                return;
            }
        }
        self.scroll_up.cancel();
        self.scroll_down.cancel();
    }

    fn drag_stop(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32) {
        self.scroll_up.cancel();
        self.scroll_down.cancel();
    }
}
