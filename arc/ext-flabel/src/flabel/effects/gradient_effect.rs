// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/GradientEffect.java

//! Tints the text in a gradient pattern.

use arc_core::graphics::color::Color;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_DISTANCE: f32 = 0.975;
const DEFAULT_FREQUENCY: f32 = 2.0;

pub struct GradientEffect {
    pub base: FEffectBase,
    /// First color of the gradient.
    pub color1: Color,
    /// Second color of the gradient.
    pub color2: Color,
    /// How extensive the rainbow effect should be.
    pub distance: f32,
    /// How frequently the color pattern should move through the text.
    pub frequency: f32,
}

impl Default for GradientEffect {
    fn default() -> Self {
        GradientEffect { base: FEffectBase::default(), color1: Color::white, color2: Color::white, distance: 1.0, frequency: 1.0 }
    }
}

impl FEffect for GradientEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.color1 = Strings::parse_color_or(&params[0], self.color1);
        }
        if params.len() > 1 {
            self.color2 = Strings::parse_color_or(&params[1], self.color2);
        }
        if params.len() > 2 {
            self.distance = Strings::parse_float_or(&params[2], 1.0);
        }
        if params.len() > 3 {
            self.frequency = Strings::parse_float_or(&params[3], 1.0);
        }
    }

    fn on_apply(&mut self, _label: &FLabel, glyph: &mut FGlyph, local_index: i32, _delta: f32) {
        // Calculate progress
        let distance_mod = (1.0 / self.distance) * (1.0 - DEFAULT_DISTANCE);
        let frequency_mod = (1.0 / self.frequency) * DEFAULT_FREQUENCY;
        let progress = self.base.calculate_progress_full(frequency_mod, distance_mod * local_index as f32, true);

        // Calculate color
        let color = glyph.color.get_or_insert(Color::white);
        color.set_color(&self.color1).lerp(&self.color2, progress);
    }
}
