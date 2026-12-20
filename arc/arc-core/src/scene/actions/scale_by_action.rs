// port of: Arc-160.8/arc-core/src/arc/scene/actions/ScaleByAction.java

//! Scales an element's scale to a relative size.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use super::relative_temporal_action::RelativeTemporalAction;
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct ScaleByAction {
    pub base: ActionBase,
    pub relative: RelativeTemporalAction,
    amount_x: Cell<f32>,
    amount_y: Cell<f32>,
}

impl ScaleByAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `ScaleByAction(float amount)`
    pub fn new_amount(amount: f32) -> Self {
        let a = Self::new();
        a.set_amount1(amount);
        a
    }

    fn update_relative(&self, percent_delta: f32) {
        self.base.target_ref().scale_by(self.amount_x.get() * percent_delta, self.amount_y.get() * percent_delta);
    }

    /// `setAmount(float scale)`
    pub fn set_amount1(&self, scale: f32) {
        self.amount_x.set(scale);
        self.amount_y.set(scale);
    }

    pub fn set_amount(&self, x: f32, y: f32) {
        self.amount_x.set(x);
        self.amount_y.set(y);
    }

    pub fn get_amount_x(&self) -> f32 {
        self.amount_x.get()
    }

    pub fn set_amount_x(&self, amount_x: f32) {
        self.amount_x.set(amount_x);
    }

    pub fn get_amount_y(&self) -> f32 {
        self.amount_y.get()
    }

    pub fn set_amount_y(&self, amount_y: f32) {
        self.amount_y.set(amount_y);
    }
}

crate::relative_temporal_action_impl!(ScaleByAction, "arc.scene.actions.ScaleByAction");
