// port of: Arc-160.8/arc-core/src/arc/scene/actions/RemoveActorAction.java

//! Removes an element from the stage.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::any::Any;
use std::cell::Cell;

use crate::scene::action::{Action, ActionBase};

#[derive(Default)]
pub struct RemoveActorAction {
    pub base: ActionBase,
    removed: Cell<bool>,
}

impl RemoveActorAction {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Action for RemoveActorAction {
    fn base(&self) -> &ActionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn class_name(&self) -> &'static str {
        "arc.scene.actions.RemoveActorAction"
    }

    fn act(&self, _delta: f32) -> bool {
        if !self.removed.get() {
            self.removed.set(true);
            self.base.target_ref().remove();
        }
        true
    }

    fn restart(&self) {
        self.removed.set(false);
    }
}
