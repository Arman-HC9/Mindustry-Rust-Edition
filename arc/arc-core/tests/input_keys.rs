//! arc.input: KeyboardDevice through the Input multiplexer, KeyBind axes and persistence, KeyCode names via Core.input.
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::input::input_processor::InputProcessor;
use arc_core::input::key_bind::{Axis, KeyBind};
use arc_core::input::key_code::KeyCode;
use arc_core::mock::mock_input::MockInput;
use arc_core::settings::Settings;

#[test]
fn keyboard_and_keybinds() {
    Core::set_settings(Settings::new());
    Core::set_input(Box::new(MockInput::new()));
    let input = Core::input();

    let up = KeyBind::add("move-y", Axis::new_axis(KeyCode::s, KeyCode::w));
    let shoot = KeyBind::add_category("shoot", KeyCode::mouseLeft, "general");
    assert!(up.is_default() && shoot.is_default());
    assert_eq!(KeyBind::all().len(), 2);

    let mux = input.get_input_multiplexer();
    mux.borrow_mut().key_down(KeyCode::w);
    mux.borrow_mut().touch_down(1, 2, 0, KeyCode::mouseLeft);
    mux.borrow_mut().scrolled(0.0, 2.5);
    assert!(input.key_down(KeyCode::w) && input.key_tap(KeyCode::w));
    assert!(input.key_down(KeyCode::anyKey));
    assert!(input.key_down_bind(&shoot) && input.key_tap_bind(&shoot));
    assert_eq!(input.axis_bind(&up), 1.0);
    assert_eq!(input.axis_tap(&up), 1.0);
    assert_eq!(input.axis(KeyCode::scroll), -2.5);

    mux.borrow_mut().key_down(KeyCode::s);
    assert_eq!(input.axis_bind(&up), 0.0);
    input.get_keyboard().post_update();
    assert!(!input.key_tap(KeyCode::w) && input.key_down(KeyCode::w));
    assert_eq!(input.axis(KeyCode::scroll), 0.0);
    mux.borrow_mut().key_up(KeyCode::w);
    assert!(input.key_release(KeyCode::w) && !input.key_down(KeyCode::w));
    assert_eq!(input.axis_bind(&up), -1.0);
    // touchUp only releases for pointer 0
    mux.borrow_mut().touch_up(1, 2, 1, KeyCode::mouseLeft);
    assert!(input.key_down_bind(&shoot));

    // persistence
    shoot.value.set(Axis::new_key(KeyCode::space));
    shoot.save();
    up.value.set(Axis::new_axis(KeyCode::down, KeyCode::up));
    up.save();
    assert!(!shoot.is_default() && !up.is_default());
    let settings = Core::settings();
    assert_eq!(settings.get_int("keybind-default-keyboard-shoot-key"), KeyCode::space.ordinal());
    assert!(!settings.get_bool_or("keybind-default-keyboard-move-y-single", true));
    shoot.value.set(Axis::new_key(KeyCode::a));
    shoot.load();
    assert_eq!(shoot.value.get().key, Some(KeyCode::space));
    KeyBind::reset_all();
    assert!(shoot.is_default() && up.is_default());
    assert!(!Core::settings().has("keybind-default-keyboard-shoot-key"));
    shoot.unset();
    assert!(shoot.is_unset());

    input.set_catch(KeyCode::back, true);
    assert!(input.is_catch(KeyCode::back));
    assert_eq!(KeyCode::w.get_name(), KeyCode::w.value());
    let _ = Rc::strong_count(&up);
}
