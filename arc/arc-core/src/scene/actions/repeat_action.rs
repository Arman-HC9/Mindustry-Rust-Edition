// port of: Arc-160.8/arc-core/src/arc/scene/actions/RepeatAction.java

//! Repeats an action a number of times or forever.
//! @author Nathan Sweet

use std::cell::Cell;

use super::delegate_action::{DelegateAction, DelegateActionT};
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct RepeatAction {
    pub base: ActionBase,
    pub delegate: DelegateAction,
    repeat_count: Cell<i32>,
    executed_count: Cell<i32>,
    finished: Cell<bool>,
}

impl RepeatAction {
    pub const FOREVER: i32 = -1;

    pub fn new() -> Self {
        Self::default()
    }

    /// Causes the action to not repeat again.
    pub fn finish(&self) {
        self.finished.set(true);
    }

    /// @return the number of times the action will repeat or `FOREVER`.
    pub fn get_count(&self) -> i32 {
        self.repeat_count.get()
    }

    /// Sets the number of times to repeat. Can be set to `FOREVER`.
    pub fn set_count(&self, count: i32) {
        self.repeat_count.set(count);
    }
}

impl DelegateActionT for RepeatAction {
    fn delegate_action(&self) -> &DelegateAction {
        &self.delegate
    }

    fn delegate(&self, delta: f32) -> bool {
        if self.executed_count.get() == self.repeat_count.get() {
            return true;
        }
        let action = self.delegate.get_action().unwrap_or_else(|| panic!("NullPointerException: action is null"));
        if action.act(delta) {
            if self.finished.get() {
                return true;
            }
            if self.repeat_count.get() > 0 {
                self.executed_count.set(self.executed_count.get() + 1);
            }
            if self.executed_count.get() == self.repeat_count.get() {
                return true;
            }
            if let Some(action) = self.delegate.get_action() {
                action.restart();
            }
        }
        false
    }
}

crate::delegate_action_impl!(RepeatAction, "arc.scene.actions.RepeatAction", restart: |s| {
    s.executed_count.set(0);
    s.finished.set(false);
});
