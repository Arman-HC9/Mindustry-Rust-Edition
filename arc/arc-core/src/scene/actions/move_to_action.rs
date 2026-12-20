// port of: Arc-160.8/arc-core/src/arc/scene/actions/MoveToAction.java

//! Moves an element from its current position to a specific position.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use crate::util::align::Align;
use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::scene::action::ActionBase;

pub struct MoveToAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start_x: Cell<f32>,
    start_y: Cell<f32>,
    end_x: Cell<f32>,
    end_y: Cell<f32>,
    alignment: Cell<i32>,
}

impl Default for MoveToAction {
    fn default() -> Self {
        MoveToAction { base: ActionBase::new(), temporal: TemporalAction::new(), start_x: Cell::new(0.0), start_y: Cell::new(0.0), end_x: Cell::new(0.0), end_y: Cell::new(0.0), alignment: Cell::new(Align::bottomLeft) }
    }
}

impl MoveToAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_position(&self, x: f32, y: f32) {
        self.end_x.set(x);
        self.end_y.set(y);
    }

    /// `setPosition(float x, float y, int alignment)`
    pub fn set_position_align(&self, x: f32, y: f32, alignment: i32) {
        self.end_x.set(x);
        self.end_y.set(y);
        self.alignment.set(alignment);
    }

    pub fn get_x(&self) -> f32 {
        self.end_x.get()
    }

    pub fn set_x(&self, x: f32) {
        self.end_x.set(x);
    }

    pub fn get_y(&self) -> f32 {
        self.end_y.get()
    }

    pub fn set_y(&self, y: f32) {
        self.end_y.set(y);
    }

    pub fn get_alignment(&self) -> i32 {
        self.alignment.get()
    }

    pub fn set_alignment(&self, alignment: i32) {
        self.alignment.set(alignment);
    }
}

impl TemporalActionT for MoveToAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        let target = self.base.target_ref();
        self.start_x.set(target.get_x_align(self.alignment.get()));
        self.start_y.set(target.get_y_align(self.alignment.get()));
    }

    fn update(&self, percent: f32) {
        self.base.target_ref().set_position_align(
            self.start_x.get() + (self.end_x.get() - self.start_x.get()) * percent,
            self.start_y.get() + (self.end_y.get() - self.start_y.get()) * percent,
            self.alignment.get(),
        );
    }
}

crate::temporal_action_impl!(MoveToAction, "arc.scene.actions.MoveToAction", base: base, temporal: temporal, reset: |s| {
    s.alignment.set(Align::bottomLeft);
});

impl std::ops::Deref for MoveToAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
