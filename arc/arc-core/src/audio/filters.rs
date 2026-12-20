// port of: Arc-160.8/arc-core/src/arc/audio/Filters.java

//! The native audio filters. Each filter derefs to its `AudioFilter` handle.

use std::ops::Deref;

use super::audio_filter::AudioFilter;
use super::soloud::Soloud;

pub const PARAM_WET: i32 = 0;

/// `Filters.paramWet`
#[allow(non_upper_case_globals)]
pub const paramWet: i32 = PARAM_WET;

macro_rules! filter {
    ($(#[$m:meta])* $name:ident, $ctor:ident, fn set($($arg:ident: $t:ty),*) => $set:ident) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy)]
        pub struct $name(pub AudioFilter);

        impl $name {
            pub fn new() -> Self {
                $name(AudioFilter::new(Soloud::$ctor()))
            }

            pub fn set(&self, $($arg: $t),*) {
                Soloud::$set(self.0.handle, $($arg),*);
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl Deref for $name {
            type Target = AudioFilter;

            fn deref(&self) -> &AudioFilter {
                &self.0
            }
        }
    };
}

filter!(BiquadFilter, filter_biquad, fn set(type_: i32, frequency: f32, resonance: f32) => biquad_set);
filter!(EchoFilter, filter_echo, fn set(delay: f32, decay: f32, filter: f32) => echo_set);
filter!(LofiFilter, filter_lofi, fn set(sample_rate: f32, depth: f32) => lofi_set);
filter!(FlangerFilter, filter_flanger, fn set(delay: f32, frequency: f32) => flanger_set);
filter!(WaveShaperFilter, filter_wave_shaper, fn set(amount: f32) => wave_shaper_set);
filter!(BassBoostFilter, filter_bass_boost, fn set(amount: f32) => bass_boost_set);
filter!(RobotizeFilter, filter_robotize, fn set(freq: f32, waveform: i32) => robotize_set);
filter!(FreeverbFilter, filter_freeverb, fn set(mode: f32, room_size: f32, damp: f32, width: f32) => freeverb_set);
