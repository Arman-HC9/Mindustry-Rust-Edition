//! GestureDetector: tap counting, pan / panStop, fling and pinch dispatch (with MockInput: event time 0, one pointer).
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::input::gesture_detector::{GestureDetector, GestureListener};
use arc_core::input::input_processor::InputProcessor;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::mock::mock_input::MockInput;

#[derive(Default)]
struct Rec(Vec<String>);

impl GestureListener for Rec {
    fn tap(&mut self, x: f32, y: f32, count: i32, _button: KeyCode) -> bool {
        self.0.push(format!("tap {x} {y} {count}"));
        true
    }

    fn pan(&mut self, x: f32, y: f32, dx: f32, dy: f32) -> bool {
        self.0.push(format!("pan {x} {y} {dx} {dy}"));
        true
    }

    fn pan_stop(&mut self, x: f32, y: f32, _pointer: i32, _button: KeyCode) -> bool {
        self.0.push(format!("panStop {x} {y}"));
        false
    }

    fn fling(&mut self, vx: f32, vy: f32, _button: KeyCode) -> bool {
        self.0.push(format!("fling {vx} {vy}"));
        true
    }

    fn zoom(&mut self, a: f32, b: f32) -> bool {
        self.0.push(format!("zoom {a} {b}"));
        false
    }

    fn pinch(&mut self, _a: &Vec2, _b: &Vec2, p1: &Vec2, p2: &Vec2) -> bool {
        self.0.push(format!("pinch {} {} {} {}", p1.x, p1.y, p2.x, p2.y));
        true
    }

    fn pinch_stop(&mut self) {
        self.0.push("pinchStop".into());
    }
}

#[test]
fn gestures() {
    // Timer needs Core.app (posted runnables are dropped: the long press task never runs here)
    Core::set_app_poster(Some((std::sync::Arc::new(|_| {}), arc_core::application::ApplicationType::desktop)));
    Core::set_input(Box::new(MockInput::new()));
    let rec = Rc::new(RefCell::new(Rec::default()));
    let mut g = GestureDetector::new(rec.clone());
    let button = KeyCode::mouseLeft;

    g.touch_down(10, 10, 0, button);
    assert!(g.touch_up(12, 11, 0, button));
    g.touch_down(10, 10, 0, button);
    assert!(g.touch_up(10, 10, 0, button));
    g.touch_down(0, 0, 0, button);
    assert!(g.touch_dragged(50, 0, 0));
    assert!(g.is_panning());
    assert!(g.touch_up(60, 5, 0, button));
    // pinch with a second pointer
    g.touch_down(0, 0, 0, button);
    g.touch_down(10, 0, 1, button);
    assert!(g.touch_dragged(20, 0, 1));
    assert!(!g.touch_up(20, 0, 1, button));
    assert!(!g.touch_down(0, 0, 2, button));
    g.cancel();
    assert!(!g.touch_dragged(5, 5, 0));
    assert!(!g.is_long_pressed());

    assert_eq!(
        rec.borrow().0,
        vec![
            "tap 12 11 1",
            "tap 10 10 2",
            "pan 50 0 50 0",
            "panStop 60 5",
            "fling 0 0",
            "pinch 0 0 20 0",
            "zoom 10 20",
            "pinchStop",
        ]
    );
}
