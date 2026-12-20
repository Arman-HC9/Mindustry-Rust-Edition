// port of: Arc-160.8/arc-core/src/arc/scene/actions/SequenceAction.java

//! Executes a number of actions one at a time.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::Cell;

use super::parallel_action::ParallelAction;
use crate::scene::action::{action_reset_base, Action, ActionBase, ActionRef};
use crate::scene::element::ElementRef;

#[derive(Default)]
pub struct SequenceAction {
    pub parallel: ParallelAction,
    index: Cell<i32>,
}

impl SequenceAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `SequenceAction(Action... actions)` (the 1 to 5 argument constructors)
    pub fn with(actions: Vec<ActionRef>) -> Self {
        let s = Self::new();
        for a in actions {
            s.add_action(a);
        }
        s
    }
}

impl std::ops::Deref for SequenceAction {
    type Target = ParallelAction;

    fn deref(&self) -> &ParallelAction {
        &self.parallel
    }
}

impl Action for SequenceAction {
    fn base(&self) -> &ActionBase {
        &self.parallel.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.SequenceAction"
    }

    fn act(&self, delta: f32) -> bool {
        let size = self.parallel.actions.borrow().size();
        if self.index.get() >= size {
            return true;
        }
        let current = self.parallel.actions.borrow().get(self.index.get()).clone();
        if current.act(delta) {
            if self.base().actor().is_none() {
                return true; // This action was removed.
            }
            self.index.set(self.index.get() + 1);
            return self.index.get() >= self.parallel.actions.borrow().size();
        }
        false
    }

    fn restart(&self) {
        self.parallel.restart_();
        self.index.set(0);
    }

    fn reset(&self) {
        action_reset_base(self);
        self.parallel.actions.borrow_mut().clear();
    }

    fn set_actor(&self, actor: Option<&ElementRef>) {
        ParallelAction::set_actor_(self, &self.parallel, actor);
    }

    fn to_java_string(&self) -> String {
        self.parallel.to_string_(self.class_name())
    }
}
