// port of: Arc-160.8/arc-core/src/arc/scene/actions/FloatAction.java

//! An action that has a float, whose value is transitioned over time.
//! @author Nathan Sweet

use std::cell::Cell;

use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::scene::action::ActionBase;

pub struct FloatAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start: Cell<f32>,
    end: Cell<f32>,
    value: Cell<f32>,
}

impl Default for FloatAction {
    fn default() -> Self {
        FloatAction { base: ActionBase::new(), temporal: TemporalAction::new(), start: Cell::new(0.0), end: Cell::new(1.0), value: Cell::new(0.0) }
    }
}

impl FloatAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `FloatAction(float start, float end)`
    pub fn new_range(start: f32, end: f32) -> Self {
        let a = Self::new();
        a.start.set(start);
        a.end.set(end);
        a
    }

    pub fn get_value(&self) -> f32 {
        self.value.get()
    }

    pub fn set_value(&self, value: f32) {
        self.value.set(value);
    }

    pub fn get_start(&self) -> f32 {
        self.start.get()
    }

    pub fn set_start(&self, start: f32) {
        self.start.set(start);
    }

    pub fn get_end(&self) -> f32 {
        self.end.get()
    }

    pub fn set_end(&self, end: f32) {
        self.end.set(end);
    }
}

impl TemporalActionT for FloatAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        self.value.set(self.start.get());
    }

    fn update(&self, percent: f32) {
        self.value.set(self.start.get() + (self.end.get() - self.start.get()) * percent);
    }
}

crate::temporal_action_impl!(FloatAction, "arc.scene.actions.FloatAction", base: base, temporal: temporal);

impl std::ops::Deref for FloatAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
