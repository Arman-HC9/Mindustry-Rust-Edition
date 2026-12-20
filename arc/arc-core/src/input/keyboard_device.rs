// port of: Arc-160.8/arc-core/src/arc/input/KeyboardDevice.java

//! Tracks pressed, tapped and released keys and axes from input events.

use super::input_processor::InputProcessor;
use super::key_code::KeyCode;
use crate::struct_::int_float_map::IntFloatMap;
use crate::struct_::int_set::IntSet;

#[derive(Default)]
pub struct KeyboardDevice {
    pressed: IntSet,
    just_released: IntSet,
    last_frame_pressed: IntSet,
    just_pressed: IntSet,
    axes: IntFloatMap,
}

impl KeyboardDevice {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn post_update(&mut self) {
        self.last_frame_pressed.clear();
        self.last_frame_pressed.add_all_set(&self.pressed);
        self.just_pressed.clear();
        self.just_released.clear();
        self.axes.clear();
    }

    pub fn is_pressed(&self, key: KeyCode) -> bool {
        if key == KeyCode::anyKey {
            return self.pressed.size() > 0;
        }
        self.pressed.contains(key.ordinal())
    }

    pub fn is_tapped(&self, key: KeyCode) -> bool {
        self.just_pressed.contains(key.ordinal())
    }

    pub fn is_released(&self, key: KeyCode) -> bool {
        self.just_released.contains(key.ordinal())
    }

    pub fn get_axis(&self, key_code: KeyCode) -> f32 {
        self.axes.get_or(key_code.ordinal(), 0.0)
    }
}

impl InputProcessor for KeyboardDevice {
    fn key_down(&mut self, key: KeyCode) -> bool {
        self.pressed.add(key.ordinal());
        self.just_pressed.add(key.ordinal());
        false
    }

    fn key_up(&mut self, key: KeyCode) -> bool {
        self.pressed.remove(key.ordinal());
        self.just_released.add(key.ordinal());
        false
    }

    fn touch_down(&mut self, _screen_x: i32, _screen_y: i32, _pointer: i32, button: KeyCode) -> bool {
        self.key_down(button);
        false
    }

    fn touch_up(&mut self, _screen_x: i32, _screen_y: i32, pointer: i32, button: KeyCode) -> bool {
        if pointer == 0 {
            self.key_up(button);
        }
        false
    }

    fn scrolled(&mut self, _amount_x: f32, amount_y: f32) -> bool {
        self.axes.put(KeyCode::scroll.ordinal(), -amount_y);
        false
    }
}
