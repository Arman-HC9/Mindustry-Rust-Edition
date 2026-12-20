// port of: Arc-160.8/arc-core/src/arc/scene/actions/VisibleAction.java

//! Sets the element's `Element#setVisible(boolean) visibility`.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::Cell;

use crate::scene::action::{Action, ActionBase};

#[derive(Default)]
pub struct VisibleAction {
    pub base: ActionBase,
    visible: Cell<bool>,
}

impl VisibleAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_visible(&self) -> bool {
        self.visible.get()
    }

    pub fn set_visible(&self, visible: bool) {
        self.visible.set(visible);
    }
}

impl Action for VisibleAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.VisibleAction"
    }

    fn act(&self, _delta: f32) -> bool {
        self.base.target_ref().base().visible.set(self.visible.get());
        true
    }
}
