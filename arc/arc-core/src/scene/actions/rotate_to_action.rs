// port of: Arc-160.8/arc-core/src/arc/scene/actions/RotateToAction.java

//! Sets the element's rotation from its current value to a specific value.
//!
//! By default, the rotation will take you from the starting value to the specified value via simple subtraction. For
//! example, setting the start at 350 and the target at 10 will result in 340 degrees of movement.
//!
//! If the action is instead set to useShortestDirection instead, it will rotate straight to the target angle, regardless of
//! where the angle starts and stops. For example, starting at 350 and rotating to 10 will cause 20 degrees of rotation.
//! @author Nathan Sweet

use crate::scene::element::ElementExt;
use std::cell::Cell;

use crate::math::mathf::Mathf;
use super::temporal_action::{TemporalAction, TemporalActionT};
use crate::scene::action::ActionBase;

pub struct RotateToAction {
    pub base: ActionBase,
    pub temporal: TemporalAction,
    start: Cell<f32>,
    end: Cell<f32>,
    use_shortest_direction: Cell<bool>,
}

impl Default for RotateToAction {
    fn default() -> Self {
        RotateToAction { base: ActionBase::new(), temporal: TemporalAction::new(), start: Cell::new(0.0), end: Cell::new(0.0), use_shortest_direction: Cell::new(false) }
    }
}

impl RotateToAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `RotateToAction(boolean useShortestDirection)`
    pub fn new_shortest(use_shortest_direction: bool) -> Self {
        let a = Self::new();
        a.use_shortest_direction.set(use_shortest_direction);
        a
    }

    pub fn get_rotation(&self) -> f32 {
        self.end.get()
    }

    pub fn set_rotation(&self, rotation: f32) {
        self.end.set(rotation);
    }

    pub fn is_use_shortest_direction(&self) -> bool {
        self.use_shortest_direction.get()
    }

    pub fn set_use_shortest_direction(&self, use_shortest_direction: bool) {
        self.use_shortest_direction.set(use_shortest_direction);
    }
}

impl TemporalActionT for RotateToAction {
    fn temporal(&self) -> &TemporalAction {
        &self.temporal
    }

    fn begin(&self) {
        self.start.set(self.base.target_ref().get_rotation());
    }

    fn update(&self, percent: f32) {
        let target = self.base.target_ref();
        if self.use_shortest_direction.get() {
            target.set_rotation(Mathf::slerp(self.start.get(), self.end.get(), percent));
        } else {
            target.set_rotation(self.start.get() + (self.end.get() - self.start.get()) * percent);
        }
    }
}

crate::temporal_action_impl!(RotateToAction, "arc.scene.actions.RotateToAction", base: base, temporal: temporal);

impl std::ops::Deref for RotateToAction {
    type Target = TemporalAction;

    fn deref(&self) -> &TemporalAction {
        &self.temporal
    }
}
