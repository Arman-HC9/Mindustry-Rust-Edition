// port of: Arc-160.8/arc-core/src/arc/scene/actions/IntAction.java

//! An action that has an int, whose value is transitioned over time.
//! @author Nathan Sweet

use std::cell::Cell;

use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::scene::action::ActionBase;

pub struct IntAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start: Cell<i32>,
    end: Cell<i32>,
    value: Cell<i32>,
}

impl Default for IntAction {
    fn default() -> Self {
        IntAction { base: ActionBase::new(), temporal: TemporalAction::new(), start: Cell::new(0), end: Cell::new(1), value: Cell::new(0) }
    }
}

impl IntAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `IntAction(int start, int end)`
    pub fn new_range(start: i32, end: i32) -> Self {
        let a = Self::new();
        a.start.set(start);
        a.end.set(end);
        a
    }

    pub fn get_value(&self) -> i32 {
        self.value.get()
    }

    pub fn set_value(&self, value: i32) {
        self.value.set(value);
    }

    pub fn get_start(&self) -> i32 {
        self.start.get()
    }

    pub fn set_start(&self, start: i32) {
        self.start.set(start);
    }

    pub fn get_end(&self) -> i32 {
        self.end.get()
    }

    pub fn set_end(&self, end: i32) {
        self.end.set(end);
    }
}

impl TemporalActionT for IntAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        self.value.set(self.start.get());
    }

    fn update(&self, percent: f32) {
        self.value.set((self.start.get() as f32 + self.end.get().wrapping_sub(self.start.get()) as f32 * percent) as i32);
    }
}

crate::temporal_action_impl!(IntAction, "arc.scene.actions.IntAction", base: base, temporal: temporal);

impl std::ops::Deref for IntAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
