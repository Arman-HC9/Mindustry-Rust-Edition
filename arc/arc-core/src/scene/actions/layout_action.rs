// port of: Arc-160.8/arc-core/src/arc/scene/actions/LayoutAction.java

//! Sets an element's `Element#setLayoutEnabled(boolean) layout` to enabled or disabled. The element must implements
//! `Layout`.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::any::Any;
use std::cell::Cell;

use crate::scene::action::{Action, ActionBase};

#[derive(Default)]
pub struct LayoutAction {
    pub base: ActionBase,
    enabled: Cell<bool>,
}

impl LayoutAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }

    pub fn set_layout_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
    }
}

impl Action for LayoutAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.LayoutAction"
    }

    fn act(&self, _delta: f32) -> bool {
        self.base.target_ref().set_layout_enabled(self.enabled.get());
        true
    }
}
