// port of: Arc-160.8/arc-core/src/arc/Input.java

//! Interface to the input facilities. This allows polling the state of the keyboard, the touch screen and the accelerometer.
//! On some backends (desktop, gwt, etc) the touch screen is replaced by mouse input. The accelerometer is of course not
//! available on all backends.
//!
//! Instead of polling for events, one can process all input events with an `InputProcessor`. You can set the
//! InputProcessor via the `addProcessor(InputProcessor)` method. It will be called before the
//! `ApplicationListener#update()` method in each frame.
//!
//! Keyboard keys are translated to the constants in `KeyCode` transparently on all systems. Do not use system specific
//! key constants.
//!
//! The class also offers methods to use (and test for the presence of) other input systems like vibration, compass, on-screen
//! keyboards, and cursor capture. Support for simple input dialogs is also provided.
//! @author mzechner
//!
//! Port notes: the abstract class is the state [`InputBase`] plus the trait [`Input`] (the default methods are the Java
//! implementations, methods take `&self`: `Core.input` is queried from input processors while events are dispatched). The
//! keyboard device is shared with the multiplexer (`Rc<RefCell<KeyboardDevice>>`). The `keyDown(KeyCode)`/`keyDown(KeyBind)`
//! overloads are `key_down`/`key_down_bind` etc.

use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;

use crate::core::Core;
use crate::func::cons::Cons;
use crate::input::input_multiplexer::InputMultiplexer;
use crate::input::input_processor::InputProcessorRef;
use crate::input::key_bind::KeyBind;
use crate::input::key_code::KeyCode;
use crate::input::keyboard_device::KeyboardDevice;
use crate::math::geom::vec2::Vec2;
use crate::math::geom::vec3::Vec3;
use crate::struct_::int_set::IntSet;
use crate::util::os::OS;

crate::java_enum! {
    /// Enumeration of potentially available peripherals. Use with `isPeripheralAvailable(Peripheral)`.
    pub enum Orientation {
        landscape,
        portrait,
    }
}

crate::java_enum! {
    /// Enumeration of potentially available peripherals. Use with `isPeripheralAvailable(Peripheral)`.
    pub enum Peripheral {
        hardwareKeyboard,
        onscreenKeyboard,
        multitouchScreen,
        accelerometer,
        compass,
        vibrator,
        gyroscope,
        rotationVector,
        pressure,
    }
}

/// Parameters of a native text input dialog.
#[derive(Clone)]
pub struct TextInput {
    pub multiline: bool,
    pub allow_empty: bool,
    pub title: String,
    pub text: String,
    pub message: String,
    pub numeric: bool,
    pub accepted: Cons<String>,
    pub canceled: Rc<dyn Fn()>,
    pub max_length: i32,
}

impl Default for TextInput {
    fn default() -> Self {
        TextInput {
            multiline: false,
            allow_empty: true,
            title: String::new(),
            text: String::new(),
            message: String::new(),
            numeric: false,
            accepted: Rc::new(|_| {}),
            canceled: Rc::new(|| {}),
            max_length: -1,
        }
    }
}

/// The fields of the Java `Input`.
pub struct InputBase {
    pub keyboard: Rc<RefCell<KeyboardDevice>>,
    pub input_multiplexer: Rc<RefCell<InputMultiplexer>>,
    pub caught_keys: RefCell<IntSet>,
    pub mouse_return: Cell<Vec2>,
    pub use_keyboard: Cell<bool>,
}

impl Default for InputBase {
    fn default() -> Self {
        let keyboard = Rc::new(RefCell::new(KeyboardDevice::new()));
        let processor: InputProcessorRef = keyboard.clone();
        InputBase {
            keyboard,
            input_multiplexer: Rc::new(RefCell::new(InputMultiplexer::with([processor]))),
            caught_keys: RefCell::new(IntSet::new()),
            mouse_return: Cell::new(Vec2::default()),
            use_keyboard: Cell::new(false),
        }
    }
}

pub trait Input {
    fn base(&self) -> &InputBase;

    /// @return the mouse position in world coordinates, using `Core.camera`. (Java: `mouseWorld(float x, float y)`)
    fn mouse_world_xy(&self, x: f32, y: f32) -> Vec2 {
        let mut v = Vec2::new(x, y);
        Core::camera().unproject(&mut v);
        self.base().mouse_return.set(v);
        v
    }

    /// `mouseScreen(float x, float y)`
    fn mouse_screen(&self, x: f32, y: f32) -> Vec2 {
        let mut v = Vec2::new(x, y);
        Core::camera().project(&mut v);
        self.base().mouse_return.set(v);
        v
    }

    fn mouse_world_x(&self) -> f32 {
        self.mouse_world().x
    }

    fn mouse_world_y(&self) -> f32 {
        self.mouse_world().y
    }

    /// `mouseWorld()`
    fn mouse_world(&self) -> Vec2 {
        let mut v = self.mouse();
        Core::camera().unproject(&mut v);
        self.base().mouse_return.set(v);
        v
    }

    /// @return the mouse position as a vector (`mouseReturn`).
    fn mouse(&self) -> Vec2 {
        let v = Vec2::new(self.mouse_x() as f32, self.mouse_y() as f32);
        self.base().mouse_return.set(v);
        v
    }

    fn set_use_keyboard(&self, use_keyboard: bool) {
        self.base().use_keyboard.set(use_keyboard);
    }

    /// @return whether to use keyboard controls on mobile devices.
    fn use_keyboard(&self) -> bool {
        self.base().use_keyboard.get()
    }

    /// @return The x coordinate of the last touch on touch screen devices and the current mouse position on desktop for the first
    /// pointer in screen coordinates. The screen origin is the top left corner.
    fn mouse_x(&self) -> i32;

    /// Returns the x coordinate in screen coordinates of the given pointer. Pointers are indexed from 0 to n. The pointer id
    /// identifies the order in which the fingers went down on the screen, e.g. 0 is the first finger, 1 is the second and so on.
    /// When two fingers are touched down and the first one is lifted the second one keeps its index. If another finger is placed
    /// on the touch screen the first free index will be used.
    /// @param pointer the pointer id.
    /// @return the x coordinate
    fn mouse_x_pointer(&self, pointer: i32) -> i32;

    /// @return the different between the current pointer location and the last pointer location on the x-axis.
    fn delta_x(&self) -> i32;

    /// @return the different between the current pointer location and the last pointer location on the x-axis.
    fn delta_x_pointer(&self, pointer: i32) -> i32;

    /// @return The y coordinate of the last touch on touch screen devices and the current mouse position on desktop for the first
    /// pointer in screen coordinates. The screen origin is the bottom left corner.
    fn mouse_y(&self) -> i32;

    /// Returns the y coordinate in screen coordinates of the given pointer. Pointers are indexed from 0 to n. The pointer id
    /// identifies the order in which the fingers went down on the screen, e.g. 0 is the first finger, 1 is the second and so on.
    /// When two fingers are touched down and the first one is lifted the second one keeps its index. If another finger is placed
    /// on the touch screen the first free index will be used.
    /// @param pointer the pointer id.
    /// @return the y coordinate
    fn mouse_y_pointer(&self, pointer: i32) -> i32;

    /// @return the different between the current pointer location and the last pointer location on the y-axis.
    fn delta_y(&self) -> i32;

    /// @return the different between the current pointer location and the last pointer location on the y-axis.
    fn delta_y_pointer(&self, pointer: i32) -> i32;

    /// @return whether the screen is currently touched.
    fn is_touched(&self) -> bool;

    /// @return whether a new touch down event just occurred.
    fn just_touched(&self) -> bool;

    /// @return the number of fingers touching the screen.
    fn get_touches(&self) -> i32 {
        let mut sum = 0;
        for i in 0..10 {
            if self.is_touched_pointer(i) {
                sum += 1;
            }
        }
        sum
    }

    /// Whether the screen is currently touched by the pointer with the given index. Pointers are indexed from 0 to n. The pointer
    /// id identifies the order in which the fingers went down on the screen, e.g. 0 is the first finger, 1 is the second and so
    /// on. When two fingers are touched down and the first one is lifted the second one keeps its index. If another finger is
    /// placed on the touch screen the first free index will be used.
    /// @param pointer the pointer
    /// @return whether the screen is touched by the pointer
    fn is_touched_pointer(&self, pointer: i32) -> bool;

    /// @return the pressure of the first pointer
    fn get_pressure(&self) -> f32 {
        self.get_pressure_pointer(0)
    }

    /// Returns the pressure of the given pointer, where 0 is untouched. On Android it should be up to 1.0, but it can go above
    /// that slightly and its not consistent between devices. On iOS 1.0 is the normal touch and significantly more of hard touch.
    /// Check relevant manufacturer documentation for details. Check availability with
    /// `Input#isPeripheralAvailable(Peripheral)`. If not supported, returns 1.0 when touched.
    /// @param pointer the pointer id.
    /// @return the pressure
    fn get_pressure_pointer(&self, pointer: i32) -> f32 {
        if self.is_touched_pointer(pointer) { 1.0 } else { 0.0 }
    }

    /// @return whether shift is held.
    fn shift(&self) -> bool {
        self.key_down(KeyCode::shiftLeft) || self.key_down(KeyCode::shiftRight)
    }

    /// @return whether control or command is held. On Mac, this checks for the command key.
    fn ctrl(&self) -> bool {
        if OS::get().is_mac {
            self.key_down(KeyCode::sym)
        } else {
            self.key_down(KeyCode::controlLeft) || self.key_down(KeyCode::controlRight)
        }
    }

    /// @return whether alt is held.
    fn alt(&self) -> bool {
        self.key_down(KeyCode::altLeft) || self.key_down(KeyCode::altRight)
    }

    /// Returns whether the key is pressed.
    fn key_down(&self, key: KeyCode) -> bool {
        self.base().keyboard.borrow().is_pressed(key)
    }

    /// Returns whether the key has just been pressed.
    fn key_tap(&self, key: KeyCode) -> bool {
        self.base().keyboard.borrow().is_tapped(key)
    }

    /// Returns whether the key has just been released.
    fn key_release(&self, key: KeyCode) -> bool {
        self.base().keyboard.borrow().is_released(key)
    }

    /// Returns the [-1, 1] axis value of a key.
    fn axis(&self, key: KeyCode) -> f32 {
        self.base().keyboard.borrow().get_axis(key)
    }

    /// Returns whether the keybind is pressed.
    fn key_down_bind(&self, key: &KeyBind) -> bool {
        key.value.get().key.is_some_and(|keycode| self.base().keyboard.borrow().is_pressed(keycode))
    }

    /// Returns whether the keybind has just been pressed.
    fn key_tap_bind(&self, key: &KeyBind) -> bool {
        key.value.get().key.is_some_and(|keycode| self.base().keyboard.borrow().is_tapped(keycode))
    }

    /// Returns whether the keybind has just been released.
    fn key_release_bind(&self, key: &KeyBind) -> bool {
        key.value.get().key.is_some_and(|keycode| self.base().keyboard.borrow().is_released(keycode))
    }

    /// Returns the [-1, 1] axis value of a keybind.
    fn axis_bind(&self, key: &KeyBind) -> f32 {
        let axis = key.value.get();
        let keyboard = self.base().keyboard.borrow();
        match axis.key {
            Some(keycode) => keyboard.get_axis(keycode),
            None => {
                let (min, max) = (axis.min.unwrap(), axis.max.unwrap());
                if keyboard.is_pressed(min) && keyboard.is_pressed(max) {
                    0.0
                } else if keyboard.is_pressed(min) {
                    -1.0
                } else if keyboard.is_pressed(max) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// Returns the [-1, 1] axis value of a keybind, only for taps.
    fn axis_tap(&self, key: &KeyBind) -> f32 {
        let axis = key.value.get();
        let keyboard = self.base().keyboard.borrow();
        match axis.key {
            Some(keycode) => keyboard.get_axis(keycode),
            None => {
                if keyboard.is_tapped(axis.min.unwrap()) {
                    -1.0
                } else if keyboard.is_tapped(axis.max.unwrap()) {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    /// System dependent method to input a string of text. A dialog box will be created with the given title and the given text
    /// as a message for the user. Once the dialog has been closed the provided `TextInput` will be called on the rendering thread.
    fn get_text_input(&self, _input: TextInput) {}

    /// @return whether the user is currently typing in a native text input dialog
    fn is_showing_text_input(&self) -> bool {
        false
    }

    /// Sets the on-screen keyboard visible if available.
    /// @param visible visible or not
    fn set_onscreen_keyboard_visible(&self, _visible: bool) {}

    /// Vibrates for the given amount of time. Note that you'll need the permission
    /// ` <uses-permission android:name="android.permission.VIBRATE" />` in your manifest file in order for this to work.
    /// @param milliseconds the number of milliseconds to vibrate.
    fn vibrate(&self, _milliseconds: i32) {}

    /// Vibrate with a given pattern. Pass in an array of ints that are the times at which to turn on or off the vibrator. The
    /// first one is how long to wait before turning it on, and then after that it alternates. If you want to repeat, pass the
    /// index into the pattern at which to start the repeat.
    /// @param pattern an array of longs of times to turn the vibrator on or off.
    /// @param repeat the index into pattern at which to repeat, or -1 if you don't want to repeat.
    fn vibrate_pattern(&self, _pattern: &[i64], _repeat: i32) {}

    /// Stops the vibrator
    fn cancel_vibrate(&self) {}

    /// @return the acceleration force in m/s^2 applied to the device, including the force of gravity
    fn get_accelerometer(&self) -> Vec3 {
        Vec3::Zero
    }

    /// @return the rate of rotation around the x, y, and z axis, in radians per second
    fn get_gyroscope(&self) -> Vec3 {
        Vec3::Zero
    }

    /// @return the device orientation in degrees, in the format (azimuth, pitch, roll)
    fn get_orientation(&self) -> Vec3 {
        Vec3::Zero
    }

    /// Returns the rotation matrix describing the devices rotation as per
    /// [SensorManager#getRotationMatrix(float[], float[], float[], float[])](http://developer.android.com/reference/android/hardware/SensorManager.html#getRotationMatrix(float[], float[], float[], float[])).
    /// Does not manipulate the matrix if the platform does not have an accelerometer.
    fn get_rotation_matrix(&self, _matrix: &mut [f32]) {}

    /// @return the time of the event currently reported to the `InputProcessor`.
    fn get_current_event_time(&self) -> i64;

    /// Sets whether the given key on Android or GWT should be caught. No effect on other platforms. All keys that are not caught may
    /// be handled by other apps or background processes on Android, or may trigger default browser behaviour on GWT. For example,
    /// media or volume buttons are handled by background media players if present, or Space key triggers a scroll. All keys you
    /// need to control your game should be caught to prevent unintended behaviour.
    /// @param code keycode to catch
    /// @param c whether to catch the given keycode
    fn set_catch(&self, code: KeyCode, c: bool) {
        let mut caught = self.base().caught_keys.borrow_mut();
        if c {
            caught.add(code.ordinal());
        } else {
            caught.remove(code.ordinal());
        }
    }

    /// @param code keycode to check if caught
    /// @return true if the given keycode is configured to be caught
    fn is_catch(&self, code: KeyCode) -> bool {
        self.base().caught_keys.borrow().contains(code.ordinal())
    }

    /// Adds an InputProcessor to the input processor multiplexer.
    fn add_processor(&self, processor: InputProcessorRef) {
        self.base().input_multiplexer.borrow_mut().add_processor(processor);
    }

    /// Removes an input processor from the multiplexer.
    fn remove_processor(&self, processor: &InputProcessorRef) {
        self.base().input_multiplexer.borrow_mut().remove_processor(processor);
    }

    /// @return the currently set `InputProcessor` (a copy of the multiplexer's list).
    fn get_input_processors(&self) -> Vec<InputProcessorRef> {
        self.base().input_multiplexer.borrow_mut().get_processors().items.clone()
    }

    /// @return the multiplexer used for all input processors.
    fn get_input_multiplexer(&self) -> Rc<RefCell<InputMultiplexer>> {
        self.base().input_multiplexer.clone()
    }

    /// @return the keyboard device used for tracking key state.
    fn get_keyboard(&self) -> RefMut<'_, KeyboardDevice> {
        self.base().keyboard.borrow_mut()
    }

    /// Queries whether a `Peripheral` is currently available. In case of Android and the `Peripheral#hardwareKeyboard`
    /// this returns the whether the keyboard is currently slid out or not.
    /// @param peripheral the `Peripheral`
    /// @return whether the peripheral is available or not.
    fn is_peripheral_available(&self, peripheral: Peripheral) -> bool {
        peripheral == Peripheral::hardwareKeyboard
    }

    /// @return the rotation of the device with respect to its native orientation.
    fn get_rotation(&self) -> i32 {
        0
    }

    /// @return the native orientation of the device.
    fn get_native_orientation(&self) -> Orientation {
        Orientation::landscape
    }

    /// @return the system-specific name for a keycode, used in `KeyCode#toString()`. Defaults to `KeyCode#value`.
    fn get_key_name(&self, code: KeyCode) -> Option<String> {
        Some(code.value().to_string())
    }
}
