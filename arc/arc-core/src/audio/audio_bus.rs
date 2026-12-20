// port of: Arc-160.8/arc-core/src/arc/audio/AudioBus.java

//! A bus that sounds can be played on; filters and volume apply to everything playing on it.

use std::sync::atomic::{AtomicI32, Ordering};

use super::audio_filter::AudioFilter;
use super::audio_source::{AudioSource, AudioSourceBase};
use super::soloud::Soloud;
use crate::core::Core;

#[derive(Debug, Default)]
pub struct AudioBus {
    base: AudioSourceBase,
    pub id: AtomicI32,
}

impl AudioBus {
    pub fn new() -> Self {
        let b = AudioBus::default();
        if Core::has_audio() && Core::audio().initialized() {
            b.init();
        }
        b
    }

    /// `init()`: creates the native bus and starts playing it.
    pub(crate) fn init(&self) -> &Self {
        if self.handle() != 0 {
            return self;
        }
        self.base.set_handle(Soloud::bus_new());
        self.id.store(Soloud::source_play(self.handle()), Ordering::Relaxed);
        self
    }

    pub fn id(&self) -> i32 {
        self.id.load(Ordering::Relaxed)
    }

    pub fn playing(&self) -> bool {
        self.handle() != 0 && Core::audio().is_playing(self.id())
    }

    pub fn play(&self) {
        if self.handle() == 0 || Soloud::id_valid(self.id()) {
            return;
        }
        self.id.store(Soloud::source_play(self.handle()), Ordering::Relaxed);
    }

    pub fn fade_filter_param(&self, filter: i32, attribute: i32, value: f32, time_sec: f32) {
        Core::audio().fade_filter_param(self.id(), filter, attribute, value, time_sec);
    }

    pub fn set_filter_param(&self, filter: i32, attribute: i32, value: f32) {
        Core::audio().set_filter_param(self.id(), filter, attribute, value);
    }

    pub fn set_volume(&self, volume: f32) {
        Core::audio().set_volume(self.id(), volume);
    }
}

impl AudioSource for AudioBus {
    fn source(&self) -> &AudioSourceBase {
        &self.base
    }

    fn set_filter_index(&self, index: i32, filter: Option<&AudioFilter>) {
        if self.handle() == 0 {
            return;
        }
        Soloud::source_filter(self.handle(), index, filter.map_or(0, |f| f.handle));
    }

    fn stop(&self) {
        Core::audio().stop_id(self.id());
        self.id.store(0, Ordering::Relaxed);
    }

    fn get_length(&self) -> f32 {
        0.0
    }
}
