// port of: Arc-160.8/arc-core/src/arc/scene/actions/AddAction.java

//! Adds an action to an element.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::any::Any;
use std::cell::RefCell;

use crate::scene::action::{action_reset_base, Action, ActionBase, ActionRef};

#[derive(Default)]
pub struct AddAction {
    pub base: ActionBase,
    action: RefCell<Option<ActionRef>>,
}

impl AddAction {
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

impl Action for AddAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.AddAction"
    }

    fn act(&self, _delta: f32) -> bool {
        let action = self.get_action().unwrap_or_else(|| panic!("NullPointerException: action is null"));
        self.base.target_ref().add_action(action);
        true
    }

    fn restart(&self) {
        if let Some(action) = self.get_action() {
            action.restart();
        }
    }

    fn reset(&self) {
        action_reset_base(self);
        *self.action.borrow_mut() = None;
    }
}
