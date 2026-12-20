// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/WindEffect.java

//! Moves the text in a wind pattern.

use arc_core::util::noise::simplex::Simplex;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{get_line_height, FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_SPACING: f32 = 10.0;
const DEFAULT_DISTANCE: f32 = 0.33;
const DEFAULT_INTENSITY: f32 = 0.375;
const DISTANCE_X_RATIO: f32 = 1.5;
const DISTANCE_Y_RATIO: f32 = 1.0;

pub struct WindEffect {
    pub base: FEffectBase,
    noise_cursor_x: f32,
    noise_cursor_y: f32,
    /// How much of their line height glyphs should move in the X axis
    pub distance_x: f32,
    /// How much of their line height glyphs should move in the Y axis
    pub distance_y: f32,
    /// How much space there should be between waves
    pub spacing: f32,
    /// How strong the wind should be
    pub intensity: f32,
}

impl Default for WindEffect {
    fn default() -> Self {
        WindEffect { base: FEffectBase::default(), noise_cursor_x: 0.0, noise_cursor_y: 0.0, distance_x: 1.0, distance_y: 1.0, spacing: 1.0, intensity: 1.0 }
    }
}

/// `Math.signum(float)`
fn signum(f: f32) -> f32 {
    if f > 0.0 {
        1.0
    } else if f < 0.0 {
        -1.0
    } else {
        f
    }
}

impl FEffect for WindEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.distance_x = Strings::parse_float_or(&params[0], 1.0);
        }
        if params.len() > 1 {
            self.distance_y = Strings::parse_float_or(&params[1], 1.0);
        }
        if params.len() > 2 {
            self.spacing = Strings::parse_float_or(&params[2], 1.0);
        }
        if params.len() > 3 {
            self.intensity = Strings::parse_float_or(&params[3], 1.0);
        }
    }

    fn update(&mut self, delta: f32) {
        self.base.total_time += delta;

        // Update noise cursor
        self.noise_cursor_x += 0.1 * self.intensity * DEFAULT_INTENSITY;
        self.noise_cursor_y += 0.1 * self.intensity * DEFAULT_INTENSITY;
    }

    fn on_apply(&mut self, label: &FLabel, glyph: &mut FGlyph, local_index: i32, _delta: f32) {
        // Calculate progress
        let progress_modifier = (1.0 / self.intensity) * DEFAULT_INTENSITY;
        let normal_spacing = (1.0 / self.spacing) * DEFAULT_SPACING;
        let progress_offset = local_index as f32 / normal_spacing;
        let progress = self.base.calculate_progress_offset(progress_modifier, progress_offset);

        // Calculate noise
        let index_offset = local_index as f32 * 0.05 * self.spacing;
        let noise_x = Simplex::noise2d(1, 6.0, 0.0, 1.0, (self.noise_cursor_x + index_offset) as f64, 0.0);
        let noise_y = Simplex::noise2d(1, 6.0, 0.0, 1.0, (self.noise_cursor_y + index_offset) as f64, 0.0);

        // Calculate offset
        let line_height = get_line_height(label);
        let mut x = line_height * noise_x * progress * self.distance_x * DISTANCE_X_RATIO * DEFAULT_DISTANCE;
        let mut y = line_height * noise_y * progress * self.distance_y * DISTANCE_Y_RATIO * DEFAULT_DISTANCE;

        // Calculate fadeout
        let fadeout = self.base.calculate_fadeout();
        x *= fadeout;
        y *= fadeout;

        // Add flag effect to X offset
        x = x.abs() * -signum(self.distance_x);

        // Apply changes
        let mut g = glyph.glyph.borrow_mut();
        g.xoffset = (g.xoffset as f32 + x) as i32;
        g.yoffset = (g.yoffset as f32 + y) as i32;
    }
}
