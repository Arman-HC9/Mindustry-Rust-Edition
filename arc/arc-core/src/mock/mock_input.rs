// port of: Arc-160.8/arc-core/src/arc/mock/MockInput.java

//! An `Input` with no device: no pointer, nothing pressed.

use crate::input_class::{Input, InputBase};

#[derive(Default)]
pub struct MockInput {
    base: InputBase,
}

impl MockInput {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Input for MockInput {
    fn base(&self) -> &InputBase {
        &self.base
    }

    fn mouse_x(&self) -> i32 {
        0
    }

    fn mouse_x_pointer(&self, _pointer: i32) -> i32 {
        0
    }

    fn delta_x(&self) -> i32 {
        0
    }

    fn delta_x_pointer(&self, _pointer: i32) -> i32 {
        0
    }

    fn mouse_y(&self) -> i32 {
        0
    }

    fn mouse_y_pointer(&self, _pointer: i32) -> i32 {
        0
    }

    fn delta_y(&self) -> i32 {
        0
    }

    fn delta_y_pointer(&self, _pointer: i32) -> i32 {
        0
    }

    fn is_touched(&self) -> bool {
        false
    }

    fn just_touched(&self) -> bool {
        false
    }

    fn is_touched_pointer(&self, _pointer: i32) -> bool {
        false
    }

    fn get_current_event_time(&self) -> i64 {
        0
    }
}
