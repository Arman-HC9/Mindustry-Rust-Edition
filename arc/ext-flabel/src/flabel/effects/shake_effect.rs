// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/ShakeEffect.java

//! Shakes the text in a random pattern.

use arc_core::math::interp::{self, Interp};
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::math_round_f;
use arc_core::struct_::float_seq::FloatSeq;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{get_line_height, FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_DISTANCE: f32 = 0.12;
const DEFAULT_INTENSITY: f32 = 0.5;

pub struct ShakeEffect {
    pub base: FEffectBase,
    last_offsets: FloatSeq,
    /// How far the glyphs should move
    pub distance: f32,
    /// How fast the glyphs should move
    pub intensity: f32,
}

impl Default for ShakeEffect {
    fn default() -> Self {
        ShakeEffect { base: FEffectBase::default(), last_offsets: FloatSeq::new(), distance: 1.0, intensity: 1.0 }
    }
}

impl FEffect for ShakeEffect {
    crate::effect_base!();

    fn apply_params(&mut self, params: &[String]) {
        if !params.is_empty() {
            self.distance = Strings::parse_float_or(&params[0], 1.0);
        }
        if params.len() > 1 {
            self.intensity = Strings::parse_float_or(&params[1], 1.0);
        }
    }

    fn on_apply(&mut self, label: &FLabel, glyph: &mut FGlyph, local_index: i32, _delta: f32) {
        // Make sure we can hold enough entries for the current index
        if local_index >= self.last_offsets.size / 2 {
            let size = self.last_offsets.size;
            self.last_offsets.set_size(size + 16);
        }

        // Get last offsets
        let last_x = self.last_offsets.get(local_index * 2);
        let last_y = self.last_offsets.get(local_index * 2 + 1);

        // Calculate new offsets (`Mathf.random(-1, 1)` is the int overload)
        let mut x = get_line_height(label) * self.distance * Mathf::random_int_range(-1, 1) as f32 * DEFAULT_DISTANCE;
        let mut y = get_line_height(label) * self.distance * Mathf::random_int_range(-1, 1) as f32 * DEFAULT_DISTANCE;

        // Apply intensity
        let normal_intensity = Mathf::clamp(self.intensity * DEFAULT_INTENSITY, 0.0, 1.0);
        x = interp::linear.apply_range(last_x, x, normal_intensity);
        y = interp::linear.apply_range(last_y, y, normal_intensity);

        // Apply fadeout
        let fadeout = self.base.calculate_fadeout();
        x *= fadeout;
        y *= fadeout;
        x = math_round_f(x) as f32;
        y = math_round_f(y) as f32;

        // Store offsets for the next tick
        self.last_offsets.set(local_index * 2, x);
        self.last_offsets.set(local_index * 2 + 1, y);

        // Apply changes
        let mut g = glyph.glyph.borrow_mut();
        g.xoffset = (g.xoffset as f32 + x) as i32;
        g.yoffset = (g.yoffset as f32 + y) as i32;
    }
}
