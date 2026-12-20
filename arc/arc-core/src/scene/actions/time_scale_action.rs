// port of: Arc-160.8/arc-core/src/arc/scene/actions/TimeScaleAction.java

//! Multiplies the delta of an action.
//! @author Nathan Sweet

use std::cell::Cell;

use super::delegate_action::{DelegateAction, DelegateActionT};
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct TimeScaleAction {
    pub base: ActionBase,
    pub delegate: DelegateAction,
    scale: Cell<f32>,
}

impl TimeScaleAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_scale(&self) -> f32 {
        self.scale.get()
    }

    pub fn set_scale(&self, scale: f32) {
        self.scale.set(scale);
    }
}

impl DelegateActionT for TimeScaleAction {
    fn delegate_action(&self) -> &DelegateAction {
        &self.delegate
    }

    fn delegate(&self, delta: f32) -> bool {
        match self.delegate.get_action() {
            None => true,
            Some(action) => action.act(delta * self.scale.get()),
        }
    }
}

crate::delegate_action_impl!(TimeScaleAction, "arc.scene.actions.TimeScaleAction");
