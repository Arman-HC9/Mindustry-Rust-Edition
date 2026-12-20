// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/BlinkEffect.java

//! Blinks the entire text in two different colors at once, without interpolation.

use arc_core::graphics::color::Color;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_FREQUENCY: f32 = 1.0;

pub struct BlinkEffect {
    pub base: FEffectBase,
    /// First color of the effect.
    pub color1: Color,
    /// Second color of the effect.
    pub color2: Color,
    /// How frequently the color pattern should move through the text.
    pub frequency: f32,
    /// Point to switch colors.
    pub threshold: f32,
}

impl Default for BlinkEffect {
    fn default() -> Self {
        BlinkEffect { base: FEffectBase::default(), color1: Color::white, color2: Color::white, frequency: 1.0, threshold: 0.5 }
    }
}

impl FEffect for BlinkEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.color1 = Strings::parse_color_or(&params[0], self.color1);
        }
        if params.len() > 1 {
            self.color2 = Strings::parse_color_or(&params[1], self.color2);
        }
        if params.len() > 2 {
            self.frequency = Strings::parse_float_or(&params[2], 1.0);
        }
        if params.len() > 3 {
            self.threshold = Strings::parse_float_or(&params[3], 0.5);
        }
    }

    fn on_apply(&mut self, _label: &FLabel, glyph: &mut FGlyph, _local_index: i32, _delta: f32) {
        // Calculate progress
        let frequency_mod = (1.0 / self.frequency) * DEFAULT_FREQUENCY;
        let progress = self.base.calculate_progress(frequency_mod);

        // Calculate color
        let color = glyph.color.get_or_insert(Color::white);
        color.set_color(if progress <= self.threshold { &self.color1 } else { &self.color2 });
    }
}
