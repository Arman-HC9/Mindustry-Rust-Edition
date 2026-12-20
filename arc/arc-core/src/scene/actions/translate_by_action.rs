// port of: Arc-160.8/arc-core/src/arc/scene/actions/TranslateByAction.java

//! Moves an element's translation by a relative amount.

use std::cell::Cell;

use super::relative_temporal_action::RelativeTemporalAction;
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct TranslateByAction {
    pub base: ActionBase,
    pub relative: RelativeTemporalAction,
    amount_x: Cell<f32>,
    amount_y: Cell<f32>,
}

impl TranslateByAction {
    pub fn new() -> Self {
        Self::default()
    }

    fn update_relative(&self, percent_delta: f32) {
        let target = self.base.target_ref();
        let mut t = target.base().translation.get();
        t.add_xy(self.amount_x.get() * percent_delta, self.amount_y.get() * percent_delta);
        target.base().translation.set(t);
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

crate::relative_temporal_action_impl!(TranslateByAction, "arc.scene.actions.TranslateByAction");
