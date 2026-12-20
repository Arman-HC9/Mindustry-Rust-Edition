// port of: Arc-160.8/arc-core/src/arc/scene/actions/ScaleToAction.java

//! Sets the element's scale from its current value to a specific value.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::scene::action::ActionBase;

pub struct ScaleToAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start_x: Cell<f32>,
    start_y: Cell<f32>,
    end_x: Cell<f32>,
    end_y: Cell<f32>,
}

impl Default for ScaleToAction {
    fn default() -> Self {
        ScaleToAction { base: ActionBase::new(), temporal: TemporalAction::new(), start_x: Cell::new(0.0), start_y: Cell::new(0.0), end_x: Cell::new(0.0), end_y: Cell::new(0.0) }
    }
}

impl ScaleToAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_scale(&self, x: f32, y: f32) {
        self.end_x.set(x);
        self.end_y.set(y);
    }

    /// `setScale(float scale)`
    pub fn set_scale1(&self, scale: f32) {
        self.end_x.set(scale);
        self.end_y.set(scale);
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
}

impl TemporalActionT for ScaleToAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        let target = self.base.target_ref();
        self.start_x.set(target.base().scale_x.get());
        self.start_y.set(target.base().scale_y.get());
    }

    fn update(&self, percent: f32) {
        self.base.target_ref().set_scale(
            self.start_x.get() + (self.end_x.get() - self.start_x.get()) * percent,
            self.start_y.get() + (self.end_y.get() - self.start_y.get()) * percent,
        );
    }
}

crate::temporal_action_impl!(ScaleToAction, "arc.scene.actions.ScaleToAction", base: base, temporal: temporal);

impl std::ops::Deref for ScaleToAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
