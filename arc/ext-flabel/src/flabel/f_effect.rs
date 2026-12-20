// port of: Arc-160.8/extensions/flabel/src/arc/flabel/FEffect.java

//! Abstract text effect: the fields are [`FEffectBase`], the behavior the [`FEffect`] trait.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::interp::{self, Interp};
use arc_core::math::mathf::Mathf;

use super::f_glyph::FGlyph;
use super::f_label::FLabel;

const FADEOUT_SPLIT: f32 = 0.25;

/// A shared effect (token entries and the label's active effects reference the same object).
pub type FEffectRef = Rc<RefCell<dyn FEffect>>;

pub struct FEffectBase {
    pub index_start: i32,
    pub index_end: i32,
    pub duration: f32,
    pub end_token: Option<String>,
    pub total_time: f32,
}

impl Default for FEffectBase {
    fn default() -> Self {
        FEffectBase { index_start: -1, index_end: -1, duration: f32::INFINITY, end_token: None, total_time: 0.0 }
    }
}

impl FEffectBase {
    /// Calculates the fadeout of this effect, if any. Only considers the second half of the duration.
    pub fn calculate_fadeout(&self) -> f32 {
        if self.duration.is_infinite() {
            return 1.0;
        }

        // Calculate raw progress
        let progress = Mathf::clamp(self.total_time / self.duration, 0.0, 1.0);

        // If progress is before the split point, return a full factor
        if progress < FADEOUT_SPLIT {
            return 1.0;
        }

        // Otherwise calculate from the split point
        interp::smooth.apply_range(1.0, 0.0, (progress - FADEOUT_SPLIT) / (1.0 - FADEOUT_SPLIT))
    }

    /// Calculates a linear progress dividing the total time by the given modifier. Returns a value between 0 and 1 that
    /// loops in a ping-pong mode.
    pub fn calculate_progress(&self, modifier: f32) -> f32 {
        self.calculate_progress_full(modifier, 0.0, true)
    }

    /// `calculateProgress(float modifier, float offset)`
    pub fn calculate_progress_offset(&self, modifier: f32, offset: f32) -> f32 {
        self.calculate_progress_full(modifier, offset, true)
    }

    /// Calculates a linear progress dividing the total time by the given modifier. Returns a value between 0 and 1.
    pub fn calculate_progress_full(&self, modifier: f32, offset: f32, pingpong: bool) -> f32 {
        let mut progress = self.total_time / modifier + offset;
        while progress < 0.0 {
            progress += 2.0;
        }
        if pingpong {
            progress %= 2.0;
            if progress > 1.0 {
                progress = 1.0 - (progress - 1.0);
            }
        } else {
            progress %= 1.0;
        }
        Mathf::clamp(progress, 0.0, 1.0)
    }
}

/// Returns the line height of the label controlling this effect.
pub fn get_line_height(label: &FLabel) -> f32 {
    let font = label.label.cache.borrow().as_ref().unwrap().get_font();
    font.get_line_height() * label.get_font_scale_y()
}

pub trait FEffect {
    fn base(&self) -> &FEffectBase;

    fn base_mut(&mut self) -> &mut FEffectBase;

    /// Applies token parameters from the parsed FLabel. Uses semicolons as separators.
    fn apply_params(&mut self, _params: &[String]) {}

    fn update(&mut self, delta: f32) {
        self.base_mut().total_time += delta;
    }

    /// Called when this effect should be applied to the given glyph.
    fn on_apply(&mut self, label: &FLabel, glyph: &mut FGlyph, local_index: i32, delta: f32);

    /// Applies the effect to the given glyph.
    fn apply(&mut self, label: &FLabel, glyph: &mut FGlyph, glyph_index: i32, delta: f32) {
        let local_index = glyph_index - self.base().index_start;
        self.on_apply(label, glyph, local_index, delta);
    }

    /// Returns whether or not this effect is finished and should be removed. Note that effects are infinite by default.
    fn is_finished(&self) -> bool {
        self.base().total_time > self.base().duration
    }
}

/// Implements `base`/`base_mut` for an effect struct with a `base: FEffectBase` field.
#[macro_export]
macro_rules! effect_base {
    () => {
        fn base(&self) -> &$crate::flabel::f_effect::FEffectBase {
            &self.base
        }

        fn base_mut(&mut self) -> &mut $crate::flabel::f_effect::FEffectBase {
            &mut self.base
        }
    };
}
