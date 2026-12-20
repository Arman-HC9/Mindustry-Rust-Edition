// port of: Arc-160.8/arc-core/src/arc/input/InputMultiplexer.java

//! An [`InputProcessor`] that delegates to an ordered list of other InputProcessors. Delegation for an event stops if a
//! processor returns true, which indicates that the event was handled.
//! @author Nathan Sweet

use std::rc::Rc;

use super::input_processor::{InputProcessor, InputProcessorRef};
use super::key_code::KeyCode;
use crate::struct_::seq::Seq;
use crate::struct_::snapshot_seq::SnapshotSeq;

pub struct InputMultiplexer {
    processors: SnapshotSeq<InputProcessorRef>,
}

impl Default for InputMultiplexer {
    fn default() -> Self {
        Self::new()
    }
}

impl InputMultiplexer {
    pub fn new() -> Self {
        InputMultiplexer { processors: SnapshotSeq::from_seq(Seq::with_capacity(4)) }
    }

    /// `InputMultiplexer(InputProcessor... processors)`
    pub fn with(processors: impl IntoIterator<Item = InputProcessorRef>) -> Self {
        let mut m = Self::new();
        for p in processors {
            m.processors.add(p);
        }
        m
    }

    /// `addProcessor(int index, InputProcessor processor)`
    pub fn add_processor_at(&mut self, index: i32, processor: InputProcessorRef) {
        self.processors.insert(index, processor);
    }

    /// `removeProcessor(int index)`
    pub fn remove_processor_at(&mut self, index: i32) {
        self.processors.remove(index);
    }

    pub fn add_processor(&mut self, processor: InputProcessorRef) {
        self.processors.add(processor);
    }

    /// `removeProcessor(InputProcessor processor)` (identity comparison)
    pub fn remove_processor(&mut self, processor: &InputProcessorRef) {
        if let Some(i) = self.processors.items.iter().position(|p| Rc::ptr_eq(p, processor)) {
            self.processors.remove(i as i32);
        }
    }

    /// @return the number of processors in this multiplexer
    pub fn size(&self) -> i32 {
        self.processors.size()
    }

    pub fn clear(&mut self) {
        self.processors.clear();
    }

    pub fn get_processors(&mut self) -> &mut SnapshotSeq<InputProcessorRef> {
        &mut self.processors
    }

    /// `setProcessors(InputProcessor... processors)` / `setProcessors(Seq<InputProcessor> processors)`
    pub fn set_processors(&mut self, processors: impl IntoIterator<Item = InputProcessorRef>) {
        self.processors.clear();
        for p in processors {
            self.processors.add(p);
        }
    }

    /// Calls `f` on each processor of a snapshot until one returns true.
    fn dispatch(&mut self, mut f: impl FnMut(&mut dyn InputProcessor) -> bool) -> bool {
        let items = self.processors.begin();
        let mut handled = false;
        for p in items.iter() {
            if f(&mut *p.borrow_mut()) {
                handled = true;
                break;
            }
        }
        self.processors.end();
        handled
    }
}

impl InputProcessor for InputMultiplexer {
    fn key_down(&mut self, keycode: KeyCode) -> bool {
        self.dispatch(|p| p.key_down(keycode))
    }

    fn key_up(&mut self, keycode: KeyCode) -> bool {
        self.dispatch(|p| p.key_up(keycode))
    }

    fn key_typed(&mut self, character: u16) -> bool {
        self.dispatch(|p| p.key_typed(character))
    }

    fn touch_down(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.dispatch(|p| p.touch_down(screen_x, screen_y, pointer, button))
    }

    fn touch_up(&mut self, screen_x: i32, screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        self.dispatch(|p| p.touch_up(screen_x, screen_y, pointer, button))
    }

    fn touch_dragged(&mut self, screen_x: i32, screen_y: i32, pointer: i32) -> bool {
        self.dispatch(|p| p.touch_dragged(screen_x, screen_y, pointer))
    }

    fn mouse_moved(&mut self, screen_x: i32, screen_y: i32) -> bool {
        self.dispatch(|p| p.mouse_moved(screen_x, screen_y))
    }

    fn scrolled(&mut self, amount_x: f32, amount_y: f32) -> bool {
        self.dispatch(|p| p.scrolled(amount_x, amount_y))
    }
}
