// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/RainbowEffect.java

//! Tints the text in a rainbow pattern.

use arc_core::graphics::color::Color;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_DISTANCE: f32 = 0.975;
const DEFAULT_FREQUENCY: f32 = 2.0;

pub struct RainbowEffect {
    pub base: FEffectBase,
    /// How extensive the rainbow effect should be.
    pub distance: f32,
    /// How frequently the color pattern should move through the text.
    pub frequency: f32,
    /// Color saturation
    pub saturation: f32,
    /// Color brightness
    pub brightness: f32,
}

impl Default for RainbowEffect {
    fn default() -> Self {
        RainbowEffect { base: FEffectBase::default(), distance: 1.0, frequency: 1.0, saturation: 1.0, brightness: 1.0 }
    }
}

impl FEffect for RainbowEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.distance = Strings::parse_float_or(&params[0], 1.0);
        }
        if params.len() > 1 {
            self.frequency = Strings::parse_float_or(&params[1], 1.0);
        }
        if params.len() > 2 {
            self.saturation = Strings::parse_float_or(&params[2], 1.0);
        }
        if params.len() > 3 {
            self.brightness = Strings::parse_float_or(&params[3], 1.0);
        }
    }

    fn on_apply(&mut self, _label: &FLabel, glyph: &mut FGlyph, local_index: i32, _delta: f32) {
        // Calculate progress
        let distance_mod = (1.0 / self.distance) * (1.0 - DEFAULT_DISTANCE);
        let frequency_mod = (1.0 / self.frequency) * DEFAULT_FREQUENCY;
        let progress = self.base.calculate_progress_full(frequency_mod, distance_mod * local_index as f32, false);

        // Calculate color
        let color = glyph.color.get_or_insert(Color::white);
        Color::hsv_to_rgb_into(360.0 * progress, self.saturation * 100.0, self.brightness * 100.0, color);
    }
}
