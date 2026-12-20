// port of: Arc-160.8/arc-core/src/arc/scene/actions/TemporalAction.java

//! Base class for actions that transition over time using the percent complete.
//! @author Nathan Sweet
//!
//! Port notes: a subclass implements [`TemporalActionT`] (`begin`/`end`/`update`) and returns itself from
//! `Action::as_temporal`; the `Action` defaults then run this class' `act`/`restart`/`reset`.

use std::cell::Cell;

use crate::math::interp::Interp;
use crate::scene::action::Action;

pub struct TemporalAction {
    duration: Cell<f32>,
    time: Cell<f32>,
    interpolation: Cell<Option<&'static dyn Interp>>,
    reverse: Cell<bool>,
    began: Cell<bool>,
    complete: Cell<bool>,
}

impl Default for TemporalAction {
    fn default() -> Self {
        Self::new()
    }
}

/// The overridable part of `TemporalAction`.
pub trait TemporalActionT: Action {
    fn temporal(&self) -> &TemporalAction;

    /// Called the first time `act(float)` is called. This is a good place to query the element's starting state.
    fn begin(&self) {}

    /// Called the last time `act(float)` is called.
    fn end(&self) {}

    /// Called each frame.
    /// @param percent The percentage of completion for this action, growing from 0 to 1 over the duration. If
    /// `setReverse(boolean) reversed`, this will shrink from 1 to 0.
    fn update(&self, percent: f32);
}

impl TemporalAction {
    pub fn new() -> Self {
        TemporalAction {
            duration: Cell::new(0.0),
            time: Cell::new(0.0),
            interpolation: Cell::new(None),
            reverse: Cell::new(false),
            began: Cell::new(false),
            complete: Cell::new(false),
        }
    }

    /// `TemporalAction(float duration)`
    pub fn new_duration(duration: f32) -> Self {
        let t = Self::new();
        t.duration.set(duration);
        t
    }

    /// `TemporalAction(float duration, Interp interpolation)`
    pub fn new_interp(duration: f32, interpolation: Option<&'static dyn Interp>) -> Self {
        let t = Self::new_duration(duration);
        t.interpolation.set(interpolation);
        t
    }

    /// `act(float delta)`
    pub fn act_(this: &dyn TemporalActionT, delta: f32) -> bool {
        let s = this.temporal();
        if s.complete.get() {
            return true;
        }
        if !s.began.get() {
            this.begin();
            s.began.set(true);
        }
        s.time.set(s.time.get() + delta);
        s.complete.set(s.time.get() >= s.duration.get());
        let percent = if s.complete.get() {
            1.0
        } else {
            let mut percent = s.time.get() / s.duration.get();
            if let Some(interpolation) = s.interpolation.get() {
                percent = interpolation.apply(percent);
            }
            percent
        };
        this.update(if s.reverse.get() { 1.0 - percent } else { percent });
        if s.complete.get() {
            this.end();
        }
        s.complete.get()
    }

    /// `restart()`
    pub fn restart_(this: &dyn TemporalActionT) {
        let s = this.temporal();
        s.time.set(0.0);
        s.began.set(false);
        s.complete.set(false);
    }

    /// The fields cleared by `reset()` (after `super.reset()`).
    pub fn reset_fields(this: &dyn TemporalActionT) {
        let s = this.temporal();
        s.reverse.set(false);
        s.interpolation.set(None);
    }

    /// Skips to the end of the transition.
    pub fn finish(&self) {
        self.time.set(self.duration.get());
    }

    /// Gets the transition time so far.
    pub fn get_time(&self) -> f32 {
        self.time.get()
    }

    /// Sets the transition time so far.
    pub fn set_time(&self, time: f32) {
        self.time.set(time);
    }

    pub fn get_duration(&self) -> f32 {
        self.duration.get()
    }

    /// Sets the length of the transition in seconds.
    pub fn set_duration(&self, duration: f32) {
        self.duration.set(duration);
    }

    pub fn get_interpolation(&self) -> Option<&'static dyn Interp> {
        self.interpolation.get()
    }

    pub fn set_interpolation(&self, interpolation: Option<&'static dyn Interp>) {
        self.interpolation.set(interpolation);
    }

    pub fn is_reverse(&self) -> bool {
        self.reverse.get()
    }

    /// When true, the action's progress will go from 100% to 0%.
    pub fn set_reverse(&self, reverse: bool) {
        self.reverse.set(reverse);
    }
}

/// Implements `Action` for a `TemporalAction` subclass whose `ActionBase` is `$($base).+` and whose `TemporalAction` is
/// `$($temporal).+`.
#[macro_export]
macro_rules! temporal_action_impl {
    ($ty:ty, $class:expr, base: $($base:ident).+, temporal: $($temporal:ident).+ $(, reset: $reset:expr)?) => {
        impl $crate::scene::action::Action for $ty {
            fn base(&self) -> &$crate::scene::action::ActionBase {
                &self.$($base).+
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn class_name(&self) -> &'static str {
                $class
            }

            fn as_temporal(&self) -> Option<&dyn $crate::scene::actions::temporal_action::TemporalActionT> {
                Some(self)
            }

            $(
            fn reset(&self) {
                $crate::scene::action::action_reset_base(self);
                $crate::scene::actions::temporal_action::TemporalAction::reset_fields(self);
                let f: fn(&$ty) = $reset;
                f(self);
            }
            )?
        }
    };
}
