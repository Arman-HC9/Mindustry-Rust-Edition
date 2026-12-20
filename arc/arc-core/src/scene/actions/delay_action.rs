// port of: Arc-160.8/arc-core/src/arc/scene/actions/DelayAction.java

//! Delays execution of an action or inserts a pause in a `SequenceAction`.
//! @author Nathan Sweet

use std::cell::Cell;

use super::delegate_action::{DelegateAction, DelegateActionT};
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct DelayAction {
    pub base: ActionBase,
    pub delegate: DelegateAction,
    duration: Cell<f32>,
    time: Cell<f32>,
}

impl DelayAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `DelayAction(float duration)`
    pub fn new_duration(duration: f32) -> Self {
        let a = Self::new();
        a.duration.set(duration);
        a
    }

    /// Causes the delay to be complete.
    pub fn finish(&self) {
        self.time.set(self.duration.get());
    }

    /// Gets the time spent waiting for the delay.
    pub fn get_time(&self) -> f32 {
        self.time.get()
    }

    /// Sets the time spent waiting for the delay.
    pub fn set_time(&self, time: f32) {
        self.time.set(time);
    }

    pub fn get_duration(&self) -> f32 {
        self.duration.get()
    }

    /// Sets the length of the delay in seconds.
    pub fn set_duration(&self, duration: f32) {
        self.duration.set(duration);
    }
}

impl DelegateActionT for DelayAction {
    fn delegate_action(&self) -> &DelegateAction {
        &self.delegate
    }

    fn delegate(&self, mut delta: f32) -> bool {
        if self.time.get() < self.duration.get() {
            self.time.set(self.time.get() + delta);
            if self.time.get() < self.duration.get() {
                return false;
            }
            delta = self.time.get() - self.duration.get();
        }
        match self.delegate.get_action() {
            None => true,
            Some(action) => action.act(delta),
        }
    }
}

crate::delegate_action_impl!(DelayAction, "arc.scene.actions.DelayAction", restart: |s| s.time.set(0.0));
