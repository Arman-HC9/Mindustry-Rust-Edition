// port of: Arc-160.8/arc-core/src/arc/input/InputProcessor.java

//! An InputProcessor is used to receive input events from the keyboard and the touch screen (mouse on the desktop). For this it
//! has to be registered with the `Input#addProcessor(InputProcessor)` method. It will be called each frame before the
//! call to `ApplicationListener#update()`. Each method returns a boolean in case you want to use this with the
//! [`InputMultiplexer`](super::input_multiplexer::InputMultiplexer) to chain input processors.
//! Processors are shared as [`InputProcessorRef`] (`Rc<RefCell<…>>`, like `ApplicationListener`); identity is `Rc::ptr_eq`.
//! @author mzechner

use std::cell::RefCell;
use std::rc::Rc;

use super::key_code::KeyCode;

pub type InputProcessorRef = Rc<RefCell<dyn InputProcessor>>;

pub trait InputProcessor {
    /// Called when a key was pressed
    /// @return whether the input was processed
    fn key_down(&mut self, _keycode: KeyCode) -> bool {
        false
    }

    /// Called when a key was released
    /// @return whether the input was processed
    fn key_up(&mut self, _keycode: KeyCode) -> bool {
        false
    }

    /// Called when a key was typed
    /// @param character The character
    /// @return whether the input was processed
    fn key_typed(&mut self, _character: u16) -> bool {
        false
    }

    /// @param screenX The x coordinate, origin is in the upper left corner
    /// @param screenY The y coordinate, origin is in the upper left corner
    /// @param pointer the pointer for the event.
    /// @param button the button
    /// @return whether the input was processed
    fn touch_down(&mut self, _screen_x: i32, _screen_y: i32, _pointer: i32, _button: KeyCode) -> bool {
        false
    }

    /// @param pointer the pointer for the event.
    /// @param button the button
    /// @return whether the input was processed
    fn touch_up(&mut self, _screen_x: i32, _screen_y: i32, _pointer: i32, _button: KeyCode) -> bool {
        false
    }

    /// Called when a finger or the mouse was dragged.
    /// @param pointer the pointer for the event.
    /// @return whether the input was processed
    fn touch_dragged(&mut self, _screen_x: i32, _screen_y: i32, _pointer: i32) -> bool {
        false
    }

    /// @return whether the input was processed
    fn mouse_moved(&mut self, _screen_x: i32, _screen_y: i32) -> bool {
        false
    }

    /// Called when the mouse wheel was scrolled. Will not be called on iOS.
    /// @param amountX the horizontal scroll amount, negative or positive depending on the direction the wheel was scrolled.
    /// @param amountY the vertical scroll amount, negative or positive depending on the direction the wheel was scrolled.
    /// @return whether the input was processed.
    fn scrolled(&mut self, _amount_x: f32, _amount_y: f32) -> bool {
        false
    }
}
