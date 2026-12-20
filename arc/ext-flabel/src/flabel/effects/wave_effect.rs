// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/WaveEffect.java

//! Moves the text vertically in a sine wave pattern.

use arc_core::math::interp::{self, Interp};
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{get_line_height, FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_FREQUENCY: f32 = 15.0;
const DEFAULT_DISTANCE: f32 = 0.33;
const DEFAULT_INTENSITY: f32 = 0.5;

pub struct WaveEffect {
    pub base: FEffectBase,
    /// How much of their height they should move
    pub distance: f32,
    /// How frequently the wave pattern repeats
    pub frequency: f32,
    /// How fast the glyphs should move
    pub intensity: f32,
}

impl Default for WaveEffect {
    fn default() -> Self {
        WaveEffect { base: FEffectBase::default(), distance: 1.0, frequency: 1.0, intensity: 1.0 }
    }
}

impl FEffect for WaveEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.distance = Strings::parse_float_or(&params[0], 1.0);
        }
        if params.len() > 1 {
            self.frequency = Strings::parse_float_or(&params[1], 1.0);
        }
        if params.len() > 2 {
            self.intensity = Strings::parse_float_or(&params[2], 1.0);
        }
    }

    fn on_apply(&mut self, label: &FLabel, glyph: &mut FGlyph, local_index: i32, _delta: f32) {
        // Calculate progress
        let progress_modifier = (1.0 / self.intensity) * DEFAULT_INTENSITY;
        let normal_frequency = (1.0 / self.frequency) * DEFAULT_FREQUENCY;
        let progress_offset = local_index as f32 / normal_frequency;
        let progress = self.base.calculate_progress_offset(progress_modifier, progress_offset);

        // Calculate offset
        let mut y = get_line_height(label) * self.distance * interp::sine.apply_range(-1.0, 1.0, progress) * DEFAULT_DISTANCE;

        // Calculate fadeout
        let fadeout = self.base.calculate_fadeout();
        y *= fadeout;

        // Apply changes
        let mut g = glyph.glyph.borrow_mut();
        g.yoffset = (g.yoffset as f32 + y) as i32;
    }
}
