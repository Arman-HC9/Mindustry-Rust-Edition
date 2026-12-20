// port of: Arc-160.8/arc-core/src/arc/scene/event/IbeamCursorListener.java

//! Shows the text cursor while the mouse is over a visible element.

use super::click_listener::{ClickListener, ClickListenerT};
use super::input_event::InputEvent;
use super::input_listener::InputListener;
use crate::core::Core;
use crate::graphics_class::{CursorValue, SystemCursor};
use crate::scene::element::ElementRef;

#[derive(Default)]
pub struct IbeamCursorListener {
    pub click: ClickListener,
}

impl IbeamCursorListener {
    pub fn new() -> Self {
        Self::default()
    }
}

impl InputListener for IbeamCursorListener {
    crate::click_listener_input!(touch_down, touch_up, touch_dragged, as_click);

    fn enter(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, from_actor: Option<&ElementRef>) {
        ClickListener::enter_(self, event, x, y, pointer, from_actor);
        let target = event.base.target().unwrap_or_else(|| panic!("NullPointerException: targetActor is null"));
        if pointer == -1 && target.base().visible.get() {
            Core::graphics().cursor(CursorValue::System(SystemCursor::ibeam));
        }
    }

    fn exit(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, to_actor: Option<&ElementRef>) {
        ClickListener::exit_(self, event, x, y, pointer, to_actor);
        if pointer == -1 {
            Core::graphics().restore_cursor();
        }
    }
}

impl ClickListenerT for IbeamCursorListener {
    fn click(&self) -> &ClickListener {
        &self.click
    }
}
