// port of: Arc-160.8/arc-core/src/arc/scene/actions/SizeToAction.java

//! Moves an element from its current size to a specific size.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::scene::action::ActionBase;

pub struct SizeToAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start_width: Cell<f32>,
    start_height: Cell<f32>,
    end_width: Cell<f32>,
    end_height: Cell<f32>,
}

impl Default for SizeToAction {
    fn default() -> Self {
        SizeToAction { base: ActionBase::new(), temporal: TemporalAction::new(), start_width: Cell::new(0.0), start_height: Cell::new(0.0), end_width: Cell::new(0.0), end_height: Cell::new(0.0) }
    }
}

impl SizeToAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_size(&self, width: f32, height: f32) {
        self.end_width.set(width);
        self.end_height.set(height);
    }

    pub fn get_width(&self) -> f32 {
        self.end_width.get()
    }

    pub fn set_width(&self, width: f32) {
        self.end_width.set(width);
    }

    pub fn get_height(&self) -> f32 {
        self.end_height.get()
    }

    pub fn set_height(&self, height: f32) {
        self.end_height.set(height);
    }
}

impl TemporalActionT for SizeToAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        let target = self.base.target_ref();
        self.start_width.set(target.get_width());
        self.start_height.set(target.get_height());
    }

    fn update(&self, percent: f32) {
        self.base.target_ref().set_size(
            self.start_width.get() + (self.end_width.get() - self.start_width.get()) * percent,
            self.start_height.get() + (self.end_height.get() - self.start_height.get()) * percent,
        );
    }
}

crate::temporal_action_impl!(SizeToAction, "arc.scene.actions.SizeToAction", base: base, temporal: temporal);

impl std::ops::Deref for SizeToAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
