// port of: Arc-160.8/arc-core/src/arc/scene/actions/SizeByAction.java

//! Moves an element from its current size to a relative size.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use super::relative_temporal_action::RelativeTemporalAction;
use crate::scene::action::ActionBase;

#[derive(Default)]
pub struct SizeByAction {
    pub base: ActionBase,
    pub relative: RelativeTemporalAction,
    amount_width: Cell<f32>,
    amount_height: Cell<f32>,
}

impl SizeByAction {
    pub fn new() -> Self {
        Self::default()
    }

    fn update_relative(&self, percent_delta: f32) {
        self.base.target_ref().size_by(self.amount_width.get() * percent_delta, self.amount_height.get() * percent_delta);
    }

    pub fn set_amount(&self, width: f32, height: f32) {
        self.amount_width.set(width);
        self.amount_height.set(height);
    }

    pub fn get_amount_width(&self) -> f32 {
        self.amount_width.get()
    }

    pub fn set_amount_width(&self, amount_width: f32) {
        self.amount_width.set(amount_width);
    }

    pub fn get_amount_height(&self) -> f32 {
        self.amount_height.get()
    }

    pub fn set_amount_height(&self, amount_height: f32) {
        self.amount_height.set(amount_height);
    }
}

crate::relative_temporal_action_impl!(SizeByAction, "arc.scene.actions.SizeByAction");
