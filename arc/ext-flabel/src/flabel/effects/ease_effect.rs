// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/EaseEffect.java

//! Moves the text vertically easing it into the final position. Doesn't repeat itself.

use arc_core::math::interp::{self, Interp};
use arc_core::rt::java::parse_boolean;
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{get_line_height, FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_DISTANCE: f32 = 0.15;
const DEFAULT_INTENSITY: f32 = 0.075;

pub struct EaseEffect {
    pub base: FEffectBase,
    /// How much of their height they should move
    pub distance: f32,
    /// How fast the glyphs should move
    pub intensity: f32,
    /// Whether or not the glyphs have an elastic movement
    pub elastic: bool,
    time_passed_by_glyph_index: IntFloatMap,
}

impl Default for EaseEffect {
    fn default() -> Self {
        EaseEffect { base: FEffectBase::default(), distance: 1.0, intensity: 1.0, elastic: false, time_passed_by_glyph_index: IntFloatMap::new() }
    }
}

impl FEffect for EaseEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.distance = Strings::parse_float_or(&params[0], 1.0);
        }
        if params.len() > 1 {
            self.intensity = Strings::parse_float_or(&params[1], 1.0);
        }
        if params.len() > 2 {
            self.elastic = parse_boolean(&params[2]);
        }
    }

    fn on_apply(&mut self, label: &FLabel, glyph: &mut FGlyph, local_index: i32, delta: f32) {
        // Calculate real intensity
        let real_intensity = self.intensity * (if self.elastic { 3.0 } else { 1.0 }) * DEFAULT_INTENSITY;

        // Calculate progress
        let time_passed = self.time_passed_by_glyph_index.increment_full(local_index, 0.0, delta);
        let progress = time_passed / real_intensity;
        if !(0.0..=1.0).contains(&progress) {
            return;
        }

        // Calculate offset
        let interpolation: &dyn Interp = if self.elastic { &interp::swingOut } else { &interp::sine };
        let interpolated_value = interpolation.apply_range(1.0, 0.0, progress);
        let y = get_line_height(label) * self.distance * interpolated_value * DEFAULT_DISTANCE;

        // Apply changes
        let mut g = glyph.glyph.borrow_mut();
        g.yoffset = (g.yoffset as f32 + y) as i32;
    }
}
