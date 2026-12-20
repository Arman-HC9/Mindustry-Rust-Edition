// port of: Arc-160.8/arc-core/src/arc/scene/actions/RotateByAction.java

//! Sets the element's rotation from its current value to a relative value.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use super::relative_temporal_action::RelativeTemporalAction;
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct RotateByAction {
    pub base: ActionBase,
    pub relative: RelativeTemporalAction,
    amount: Cell<f32>,
}

impl RotateByAction {
    pub fn new() -> Self {
        Self::default()
    }

    fn update_relative(&self, percent_delta: f32) {
        self.base.target_ref().rotate_by(self.amount.get() * percent_delta);
    }

    pub fn get_amount(&self) -> f32 {
        self.amount.get()
    }

    pub fn set_amount(&self, rotation_amount: f32) {
        self.amount.set(rotation_amount);
    }
}

crate::relative_temporal_action_impl!(RotateByAction, "arc.scene.actions.RotateByAction");
