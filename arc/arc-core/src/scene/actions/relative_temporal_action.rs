// port of: Arc-160.8/arc-core/src/arc/scene/actions/RelativeTemporalAction.java

//! Base class for actions that transition over time using the percent complete since the last frame.
//! @author Nathan Sweet
//!
//! Port notes: a subclass implements `TemporalActionT` with [`RelativeTemporalAction::begin_`]/[`RelativeTemporalAction::update_`]
//! and its `updateRelative` (see [`relative_temporal_action_impl!`](crate::relative_temporal_action_impl)).

use std::cell::Cell;

use super::temporal_action::TemporalAction;

#[derive(Default)]
pub struct RelativeTemporalAction {
    pub temporal: TemporalAction,
    last_percent: Cell<f32>,
}

impl RelativeTemporalAction {
    pub fn new() -> Self {
        Self::default()
    }

    /// `begin()`
    pub fn begin_(&self) {
        self.last_percent.set(0.0);
    }

    /// `update(float percent)`: calls `updateRelative` with the progress since the last frame.
    pub fn update_(&self, percent: f32, update_relative: impl FnOnce(f32)) {
        update_relative(percent - self.last_percent.get());
        self.last_percent.set(percent);
    }
}

/// Implements `Action` and `TemporalActionT` for a `RelativeTemporalAction` subclass with fields `base: ActionBase`,
/// `relative: RelativeTemporalAction` and a method `update_relative(&self, f32)`.
#[macro_export]
macro_rules! relative_temporal_action_impl {
    ($ty:ty, $class:expr) => {
        $crate::temporal_action_impl!($ty, $class, base: base, temporal: relative.temporal);

        impl $crate::scene::actions::temporal_action::TemporalActionT for $ty {
            fn temporal(&self) -> &$crate::scene::actions::temporal_action::TemporalAction {
                &self.relative.temporal
            }

            fn begin(&self) {
                self.relative.begin_();
            }

            fn update(&self, percent: f32) {
                self.relative.update_(percent, |d| self.update_relative(d));
            }
        }

        impl std::ops::Deref for $ty {
            type Target = $crate::scene::actions::temporal_action::TemporalAction;

            fn deref(&self) -> &Self::Target {
                &self.relative.temporal
            }
        }
    };
}
