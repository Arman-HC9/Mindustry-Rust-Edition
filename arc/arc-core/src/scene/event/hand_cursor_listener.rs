// port of: Arc-160.8/arc-core/src/arc/scene/event/HandCursorListener.java

//! Shows the hand cursor while the mouse is over an enabled element.

use crate::scene::element::ElementExt;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::click_listener::{ClickListener, ClickListenerT};
use super::input_event::InputEvent;
use super::input_listener::InputListener;
use crate::core::Core;
use crate::func::boolp::Boolp;
use crate::graphics_class::{CursorValue, SystemCursor};
use crate::scene::element::{Element, ElementRef};

pub struct HandCursorListener {
    pub click: ClickListener,
    pub enabled: RefCell<Boolp>,
    pub check_enabled: Cell<bool>,
}

impl Default for HandCursorListener {
    fn default() -> Self {
        Self::new()
    }
}

impl HandCursorListener {
    pub fn new() -> Self {
        HandCursorListener { click: ClickListener::new(), enabled: RefCell::new(Rc::new(|| true)), check_enabled: Cell::new(true) }
    }

    /// `HandCursorListener(Boolp enabled, boolean check)`
    pub fn new_enabled(enabled: Boolp, check: bool) -> Self {
        HandCursorListener { click: ClickListener::new(), enabled: RefCell::new(enabled), check_enabled: Cell::new(check) }
    }

    pub(crate) fn is_disabled(element: Option<&dyn Element>) -> bool {
        match element {
            None => false,
            Some(e) => e.disabled() || !e.base().visible.get() || Self::is_disabled(e.parent().as_deref()),
        }
    }
}

impl InputListener for HandCursorListener {
    crate::click_listener_input!(touch_down, touch_up, touch_dragged, as_click);

    fn enter(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, from_actor: Option<&ElementRef>) {
        ClickListener::enter_(self, event, x, y, pointer, from_actor);
        let enabled = self.enabled.borrow().clone();
        if pointer != -1
            || !enabled()
            || (self.check_enabled.get() && (Self::is_disabled(event.base.target().as_deref()) || Self::is_disabled(from_actor.map(|a| &**a))))
        {
            return;
        }
        Core::graphics().cursor(CursorValue::System(SystemCursor::hand));
    }

    fn exit(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, to_actor: Option<&ElementRef>) {
        ClickListener::exit_(self, event, x, y, pointer, to_actor);
        if pointer == -1 {
            Core::graphics().restore_cursor();
        }
    }
}

impl ClickListenerT for HandCursorListener {
    fn click(&self) -> &ClickListener {
        &self.click
    }
}
