// port of: Arc-160.8/extensions/flabel/src/arc/flabel/effects/SickEffect.java

//! Drips the text in a random pattern.

use arc_core::math::interp::{self, Interp};
use arc_core::rt::java::math_random;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::util::strings::Strings;

use crate::flabel::f_effect::{get_line_height, FEffect, FEffectBase};
use crate::flabel::f_glyph::FGlyph;
use crate::flabel::f_label::FLabel;

const DEFAULT_FREQUENCY: f32 = 50.0;
const DEFAULT_DISTANCE: f32 = 0.125;
const DEFAULT_INTENSITY: f32 = 1.0;

pub struct SickEffect {
    pub base: FEffectBase,
    /// How far the glyphs should move
    pub distance: f32,
    /// How fast the glyphs should move
    pub intensity: f32,
    indices: IntSeq,
}

impl Default for SickEffect {
    fn default() -> Self {
        SickEffect { base: FEffectBase::default(), distance: 1.0, intensity: 1.0, indices: IntSeq::new() }
    }
}

impl FEffect for SickEffect {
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
        // Calculate progress
        let progress_modifier = (1.0 / self.intensity) * DEFAULT_INTENSITY;
        let progress_offset = local_index as f32 / DEFAULT_FREQUENCY;
        let progress = self.base.calculate_progress_full(progress_modifier, -progress_offset, false);

        if progress < 0.01 && math_random() > 0.25 && !self.indices.contains(local_index) {
            self.indices.add(local_index);
        }
        if progress > 0.95 {
            self.indices.remove_value(local_index);
        }

        let ind = &self.indices;
        if !ind.contains(local_index)
            && !ind.contains(local_index - 1)
            && !ind.contains(local_index - 2)
            && !ind.contains(local_index + 2)
            && !ind.contains(local_index + 1)
        {
            return;
        }

        // Calculate offset
        let split = 0.5;
        let interpolation = if progress < split {
            interp::pow2Out.apply_range(0.0, 1.0, progress / split)
        } else {
            interp::pow2In.apply_range(1.0, 0.0, (progress - split) / (1.0 - split))
        };
        let mut y = get_line_height(label) * self.distance * interpolation * DEFAULT_DISTANCE;

        if ind.contains(local_index) {
            y *= 2.15;
        }
        if ind.contains(local_index - 1) || ind.contains(local_index + 1) {
            y *= 1.35;
        }

        // Calculate fadeout
        let fadeout = self.base.calculate_fadeout();
        y *= fadeout;

        // Apply changes
        let mut g = glyph.glyph.borrow_mut();
        g.yoffset = (g.yoffset as f32 - y) as i32;
    }
}
