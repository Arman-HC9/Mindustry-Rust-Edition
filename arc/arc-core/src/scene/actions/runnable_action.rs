// port of: Arc-160.8/arc-core/src/arc/scene/actions/RunnableAction.java

//! An action that runs a `Runnable`. Alternatively, the `run()` method can be overridden instead of setting a runnable.
//! @author Nathan Sweet

use std::any::Any;
use std::cell::{Cell, RefCell};

use crate::graphics::g2d::batch::Runnable;
use crate::scene::action::{action_reset_base, Action, ActionBase};

#[derive(Default)]
pub struct RunnableAction {
    pub base: ActionBase,
    runnable: RefCell<Option<Runnable>>,
    ran: Cell<bool>,
}

impl RunnableAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// Called to run the runnable.
    pub fn run(&self) {
        let runnable = self.runnable.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: runnable is null"));
        runnable();
    }

    pub fn get_runnable(&self) -> Option<Runnable> {
        self.runnable.borrow().clone()
    }

    pub fn set_runnable(&self, runnable: Option<Runnable>) {
        *self.runnable.borrow_mut() = runnable;
    }
}

impl Action for RunnableAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.RunnableAction"
    }

    fn act(&self, _delta: f32) -> bool {
        if !self.ran.get() {
            self.ran.set(true);
            self.run();
        }
        true
    }

    fn restart(&self) {
        self.ran.set(false);
    }

    fn reset(&self) {
        action_reset_base(self);
        *self.runnable.borrow_mut() = None;
    }
}
