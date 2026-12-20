// port of: Arc-160.8/arc-core/src/arc/input/InputEventQueue.java

//! Queues events that are later passed to the wrapped [`InputProcessor`].
//! (Java `synchronized`: events are queued and drained on the main thread here; the queue is not shared across threads.)
//! @author Nathan Sweet

use super::input_processor::{InputProcessor, InputProcessorRef};
use super::key_code::KeyCode;
use crate::struct_::int_seq::IntSeq;
use crate::util::time::Time;

const SKIP: i32 = -1;
const KEY_DOWN: i32 = 0;
const KEY_UP: i32 = 1;
const KEY_TYPED: i32 = 2;
const TOUCH_DOWN: i32 = 3;
const TOUCH_UP: i32 = 4;
const TOUCH_DRAGGED: i32 = 5;
const MOUSE_MOVED: i32 = 6;
const SCROLLED: i32 = 7;

#[derive(Default)]
pub struct InputEventQueue {
    queue: IntSeq,
    processing_queue: IntSeq,
    processor: Option<InputProcessorRef>,
    /// Shared so that a backend can read it while the queue is draining (listeners ask for the event time).
    current_event_time: std::rc::Rc<std::cell::Cell<i64>>,
}

impl InputEventQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// `InputEventQueue(InputProcessor processor)`
    pub fn with_processor(processor: InputProcessorRef) -> Self {
        InputEventQueue { processor: Some(processor), ..Self::default() }
    }

    pub fn get_processor(&self) -> Option<&InputProcessorRef> {
        self.processor.as_ref()
    }

    pub fn set_processor(&mut self, processor: Option<InputProcessorRef>) {
        self.processor = processor;
    }

    pub fn drain(&mut self) {
        let Some(local_processor) = self.processor.clone() else {
            self.queue.clear();
            return;
        };
        self.processing_queue.add_all(&self.queue);
        self.queue.clear();
        let q = self.processing_queue.items.clone();
        let n = self.processing_queue.size as usize;
        let mut lp = local_processor.borrow_mut();
        let mut i = 0usize;
        // q[i++]
        let next = |i: &mut usize| {
            let v = q[*i];
            *i += 1;
            v
        };
        while i < n {
            let type_ = next(&mut i);
            let hi = next(&mut i) as i64;
            let lo = next(&mut i) as i64 & 0xFFFF_FFFF;
            self.current_event_time.set(hi << 32 | lo);
            match type_ {
                SKIP => {
                    let skip = q[i] as usize;
                    i += skip;
                }
                KEY_DOWN => {
                    lp.key_down(KeyCode::by_ordinal(next(&mut i)));
                }
                KEY_UP => {
                    lp.key_up(KeyCode::by_ordinal(next(&mut i)));
                }
                KEY_TYPED => {
                    lp.key_typed(next(&mut i) as u16);
                }
                TOUCH_DOWN => {
                    let (x, y, p, b) = (next(&mut i), next(&mut i), next(&mut i), next(&mut i));
                    lp.touch_down(x, y, p, KeyCode::by_ordinal(b));
                }
                TOUCH_UP => {
                    let (x, y, p, b) = (next(&mut i), next(&mut i), next(&mut i), next(&mut i));
                    lp.touch_up(x, y, p, KeyCode::by_ordinal(b));
                }
                TOUCH_DRAGGED => {
                    let (x, y, p) = (next(&mut i), next(&mut i), next(&mut i));
                    lp.touch_dragged(x, y, p);
                }
                MOUSE_MOVED => {
                    let (x, y) = (next(&mut i), next(&mut i));
                    lp.mouse_moved(x, y);
                }
                SCROLLED => {
                    let (x, y) = (next(&mut i), next(&mut i));
                    lp.scrolled(x as f32 / 256.0, y as f32 / 256.0);
                }
                _ => panic!("RuntimeException"),
            }
        }
        drop(lp);
        self.processing_queue.clear();
    }

    fn next(&self, next_type: i32, mut i: i32) -> i32 {
        let q = &self.queue.items;
        let n = self.queue.size;
        while i < n {
            let type_ = q[i as usize];
            if type_ == next_type {
                return i;
            }
            i += 3;
            match type_ {
                SKIP => i += q[i as usize],
                KEY_DOWN | KEY_UP | KEY_TYPED => i += 1,
                TOUCH_DOWN | TOUCH_UP => i += 4,
                TOUCH_DRAGGED => i += 3,
                MOUSE_MOVED | SCROLLED => i += 2,
                _ => panic!("RuntimeException"),
            }
        }
        -1
    }

    fn queue_time(&mut self) {
        let time = Time::nanos();
        self.queue.add((time >> 32) as i32);
        self.queue.add(time as i32);
    }

    pub fn get_current_event_time(&self) -> i64 {
        self.current_event_time.get()
    }

    /// The cell holding the current event time (see the field).
    pub fn current_event_time_cell(&self) -> std::rc::Rc<std::cell::Cell<i64>> {
        self.current_event_time.clone()
    }
}

impl InputProcessor for InputEventQueue {
    fn key_down(&mut self, key: KeyCode) -> bool {
        self.queue.add(KEY_DOWN);
        self.queue_time();
        self.queue.add(key.ordinal());
        false
    }

    fn key_up(&mut self, key: KeyCode) -> bool {
        self.queue.add(KEY_UP);
        self.queue_time();
        self.queue.add(key.ordinal());
        false
    }

    fn key_typed(&mut self, character: u16) -> bool {
        self.queue.add(KEY_TYPED);
        self.queue_time();
        self.queue.add(character as i32);
        false
    }

    fn touch_down(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.queue.add(TOUCH_DOWN);
        self.queue_time();
        self.queue.add(screen_x);
        self.queue.add(screen_y);
        self.queue.add(pointer);
        self.queue.add(button.ordinal());
        false
    }

    fn touch_up(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.queue.add(TOUCH_UP);
        self.queue_time();
        self.queue.add(screen_x);
        self.queue.add(screen_y);
        self.queue.add(pointer);
        self.queue.add(button.ordinal());
        false
    }

    fn touch_dragged(&mut self, screen_x: i32, screen_y: i32, pointer: i32) -> bool {
        // Skip any queued touch dragged events for the same pointer.
        let mut i = self.next(TOUCH_DRAGGED, 0);
        while i >= 0 {
            if self.queue.get(i + 5) == pointer {
                self.queue.set(i, SKIP);
                self.queue.set(i + 3, 3);
            }
            i = self.next(TOUCH_DRAGGED, i + 6);
        }
        self.queue.add(TOUCH_DRAGGED);
        self.queue_time();
        self.queue.add(screen_x);
        self.queue.add(screen_y);
        self.queue.add(pointer);
        false
    }

    fn mouse_moved(&mut self, screen_x: i32, screen_y: i32) -> bool {
        // Skip any queued mouse moved events.
        let mut i = self.next(MOUSE_MOVED, 0);
        while i >= 0 {
            self.queue.set(i, SKIP);
            self.queue.set(i + 3, 2);
            i = self.next(MOUSE_MOVED, i + 5);
        }
        self.queue.add(MOUSE_MOVED);
        self.queue_time();
        self.queue.add(screen_x);
        self.queue.add(screen_y);
        false
    }

    fn scrolled(&mut self, amount_x: f32, amount_y: f32) -> bool {
        self.queue.add(SCROLLED);
        self.queue_time();
        self.queue.add((amount_x * 256.0) as i32);
        self.queue.add((amount_y * 256.0) as i32);
        false
    }
}
