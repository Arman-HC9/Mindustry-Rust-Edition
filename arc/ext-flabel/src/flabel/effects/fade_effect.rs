// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/FadeEffect.java

//! Fades the text's color from between colors or alphas. Doesn't repeat itself.

use arc_core::graphics::color::Color;
use arc_core::graphics::colors::Colors;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

pub struct FadeEffect {
    pub base: FEffectBase,
    /// First color of the effect.
    color1: Option<Color>,
    /// Second color of the effect.
    color2: Option<Color>,
    /// First alpha of the effect, in case a color isn't provided.
    pub alpha1: f32,
    /// Second alpha of the effect, in case a color isn't provided.
    pub alpha2: f32,
    /// Duration of the fade effect
    pub fade_duration: f32,
    time_passed_by_glyph_index: IntFloatMap,
}

impl Default for FadeEffect {
    fn default() -> Self {
        FadeEffect {
            base: FEffectBase::default(),
            color1: None,
            color2: None,
            alpha1: 0.0,
            alpha2: 1.0,
            fade_duration: 1.0,
            time_passed_by_glyph_index: IntFloatMap::new(),
        }
    }
}

/// `Strings.parseColor(s, defaultValue)` with a nullable default.
fn parse_color(s: &str, default_value: Option<Color>) -> Option<Color> {
    if let Some(col) = Colors::get(s) {
        return Some(col);
    }
    let mut c = Color::new();
    if Strings::parse_color_or_null(&mut c, Some(s)).is_some() {
        return Some(c);
    }
    default_value
}

impl FEffect for FadeEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.color1 = parse_color(&params[0], self.color1);
        }
        if params.len() > 1 {
            self.color2 = parse_color(&params[1], self.color2);
        }
        if params.len() > 2 {
            self.alpha1 = Strings::parse_float_or(&params[2], 0.0);
        }
        if params.len() > 3 {
            self.alpha2 = Strings::parse_float_or(&params[3], 1.0);
        }
        if params.len() > 4 {
            self.fade_duration = Strings::parse_float_or(&params[4], 1.0);
        }
    }

    fn on_apply(&mut self, label: &FLabel, glyph: &mut FGlyph, local_index: i32, delta: f32) {
        // Calculate progress
        let time_passed = self.time_passed_by_glyph_index.increment_full(local_index, 0.0, delta);
        let progress = time_passed / self.fade_duration;
        if !(0.0..=1.0).contains(&progress) {
            return;
        }

        // Create glyph color if necessary
        if glyph.color.is_none() {
            glyph.color = Some(label.run_color(glyph.run));
        }
        let color = glyph.color.as_mut().unwrap();

        // Calculate initial color
        match &self.color1 {
            None => color.a = Mathf::lerp(color.a, self.alpha1, 1.0 - progress),
            Some(c1) => {
                color.lerp(c1, 1.0 - progress);
            }
        }

        // Calculate final color
        match &self.color2 {
            None => color.a = Mathf::lerp(color.a, self.alpha2, progress),
            Some(c2) => {
                color.lerp(c2, progress);
            }
        }
    }
}
