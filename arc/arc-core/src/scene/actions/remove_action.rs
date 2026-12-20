// port of: Arc-160.8/arc-core/src/arc/scene/actions/RemoveAction.java

//! Removes an action from an element.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::any::Any;
use std::cell::RefCell;

use crate::scene::action::{action_reset_base, Action, ActionBase, ActionRef};

#[derive(Default)]
pub struct RemoveAction {
    pub base: ActionBase,
    action: RefCell<Option<ActionRef>>,
}

impl RemoveAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_action(&self) -> Option<ActionRef> {
        self.action.borrow().clone()
    }

    pub fn set_action(&self, action: Option<ActionRef>) {
        *self.action.borrow_mut() = action;
    }
}

impl Action for RemoveAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.RemoveAction"
    }

    fn act(&self, _delta: f32) -> bool {
        let action = self.get_action().unwrap_or_else(|| panic!("NullPointerException: action is null"));
        self.base.target_ref().remove_action(&action);
        true
    }

    fn reset(&self) {
        action_reset_base(self);
        *self.action.borrow_mut() = None;
    }
}
