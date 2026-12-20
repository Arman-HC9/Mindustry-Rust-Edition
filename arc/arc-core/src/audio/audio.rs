// port of: Arc-160.8/arc-core/src/arc/audio/Audio.java

//! The audio system: initializes the native engine and controls playing voices.
//!
//! Port notes: `Core.audio` is read from worker threads too (lazy sound loading), so `Audio` is shared as `Arc<Audio>` with
//! atomic fields. `MockAudio` (a subclass that never initializes) is [`Audio::new_mock`].

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, RwLock};

use super::audio_bus::AudioBus;
use super::audio_filter::AudioFilter;
use super::audio_source::AudioSource;
use super::music::Music;
use super::sound::Sound;
use super::soloud::Soloud;
use crate::application_listener::ApplicationListener;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::rt::concurrent::AtomicF32;
use crate::rt::throwable::try_catch;
use crate::util::log::Log;

pub struct Audio {
    /// Global pitch multiplier for sounds. Does not affect music.
    pub global_pitch: AtomicF32,
    /// Sound falloff.
    pub falloff: AtomicF32,
    /// Default max concurrent instances of a sound, if <= 0 there is no limit
    pub default_sound_max_concurrent: AtomicI32,
    initialized: AtomicBool,
    /// Volume of sound effects. Updated every frame.
    pub sfx_volume: AtomicF32,
    /// Global bus for all sounds.
    sound_bus: RwLock<Arc<AudioBus>>,
    /// Global bus for all music.
    music_bus: RwLock<Arc<AudioBus>>,
}

/// The listener added by `initialize()`.
struct AudioListener(Arc<Audio>);

impl ApplicationListener for AudioListener {
    fn update(&mut self) {
        self.0.sfx_volume.set(Core::settings().get_int("sfxvol") as f32 / 100.0);
    }

    fn pause(&mut self) {
        if Core::app().is_mobile() {
            self.0.pause_all(true);
        }
    }

    fn resume(&mut self) {
        if Core::app().is_mobile() {
            self.0.pause_all(false);
        }
    }
}

impl Audio {
    fn fields() -> Audio {
        Audio {
            global_pitch: AtomicF32::new(1.0),
            falloff: AtomicF32::new(16000.0),
            default_sound_max_concurrent: AtomicI32::new(6),
            initialized: AtomicBool::new(false),
            sfx_volume: AtomicF32::new(0.0),
            sound_bus: RwLock::new(Arc::new(AudioBus::new())),
            music_bus: RwLock::new(Arc::new(AudioBus::new())),
        }
    }

    /// `Audio()`
    pub fn new() -> Arc<Audio> {
        let a = Arc::new(Self::fields());
        a.initialize();
        a
    }

    /// `Audio(boolean enabled)`
    pub fn new_enabled(enabled: bool) -> Arc<Audio> {
        let a = Arc::new(Self::fields());
        if enabled {
            a.initialize();
        }
        a
    }

    /// `new MockAudio()`: an audio system that doesn't even try to initialize.
    pub fn new_mock() -> Arc<Audio> {
        Arc::new(Self::fields())
    }

    pub fn initialized(&self) -> bool {
        self.initialized.load(Ordering::Relaxed)
    }

    pub fn sound_bus(&self) -> Arc<AudioBus> {
        self.sound_bus.read().unwrap().clone()
    }

    pub fn music_bus(&self) -> Arc<AudioBus> {
        self.music_bus.read().unwrap().clone()
    }

    fn initialize(self: &Arc<Self>) {
        let r = try_catch(|| {
            Soloud::init();

            Log::info(
                "[Audio] Initialized SoLoud @ using @ at @hz / @ samples / @ channels",
                &[&Soloud::version(), &Soloud::backend_string(), &Soloud::backend_samplerate(), &Soloud::backend_buffer_size(), &Soloud::backend_channels()],
            );

            self.initialized.store(true, Ordering::Relaxed);

            let sound_bus = AudioBus::default();
            sound_bus.init();
            *self.sound_bus.write().unwrap() = Arc::new(sound_bus);
            let music_bus = AudioBus::default();
            music_bus.init();
            *self.music_bus.write().unwrap() = Arc::new(music_bus);

            Core::app().add_listener(Rc::new(RefCell::new(AudioListener(self.clone()))));
        });
        if let Err(error) = r {
            Log::err_with("Failed to initialize audio, disabling sound", &error);
        }
    }

    fn pause_all(&self, paused: bool) {
        Soloud::pause_all(paused);
    }

    pub fn new_sound(&self, file: &Fi) -> Arc<Sound> {
        if !self.initialized() {
            return Arc::new(Sound::new());
        }
        match try_catch(|| Sound::new_file(file)) {
            Ok(s) => Arc::new(s),
            Err(t) => {
                Log::err_with(&format!("Error loading sound: {file}"), &t);
                Arc::new(Sound::new())
            }
        }
    }

    pub fn new_music(&self, file: &Fi) -> Arc<Music> {
        if !self.initialized() {
            return Arc::new(Music::new());
        }
        match try_catch(|| Music::new_file(file)) {
            Ok(Ok(m)) => Arc::new(m),
            Ok(Err(t)) | Err(t) => {
                Log::err_with(&format!("Error loading music: {file}"), &t);
                Arc::new(Music::new())
            }
        }
    }

    /// @return whether this sound is playing. (Java: `isPlaying(int soundId)`)
    pub fn is_playing(&self, sound_id: i32) -> bool {
        if !self.initialized() {
            return false;
        }
        sound_id > 0 && Soloud::id_valid(sound_id)
    }

    /// Sets whether a voice is protected, i.e. whether it can be stopped by the voice limit.
    pub fn protect(&self, voice: i32, protect: bool) {
        if !self.initialized() {
            return;
        }
        Soloud::id_protected(voice, protect);
    }

    pub fn play(&self, source: &dyn AudioSource, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        if !self.initialized() || source.handle() == 0 {
            return -1;
        }
        Soloud::source_play_params(source.handle(), volume, pitch, pan, looping)
    }

    /// `stop(AudioSource source)`
    pub fn stop(&self, source: &dyn AudioSource) {
        if !self.initialized() || source.handle() == 0 {
            return;
        }
        Soloud::source_stop(source.handle());
    }

    /// `stop(int soundId)`
    pub fn stop_id(&self, sound_id: i32) {
        if !self.initialized() {
            return;
        }
        Soloud::id_stop(sound_id);
    }

    pub fn set_paused(&self, sound_id: i32, paused: bool) {
        if !self.initialized() {
            return;
        }
        Soloud::id_pause(sound_id, paused);
    }

    pub fn set_looping(&self, sound_id: i32, looping: bool) {
        if !self.initialized() {
            return;
        }
        Soloud::id_looping(sound_id, looping);
    }

    pub fn set_pitch(&self, sound_id: i32, pitch: f32) {
        if !self.initialized() {
            return;
        }
        if !pitch.is_infinite() && !pitch.is_nan() {
            Soloud::id_pitch(sound_id, pitch.max(0.001));
        }
    }

    pub fn set_volume(&self, sound_id: i32, volume: f32) {
        if !self.initialized() {
            return;
        }
        if !volume.is_infinite() && !volume.is_nan() {
            Soloud::id_volume(sound_id, volume);
        }
    }

    pub fn set(&self, sound_id: i32, pan: f32, volume: f32) {
        if !self.initialized() {
            return;
        }
        if !volume.is_infinite() && !volume.is_nan() {
            Soloud::id_volume(sound_id, volume);
        }
        if !pan.is_infinite() && !pan.is_nan() {
            Soloud::id_pan(sound_id, pan);
        }
    }

    pub fn fade_filter_param(&self, voice: i32, filter: i32, attribute: i32, value: f32, time_sec: f32) {
        if !self.initialized() {
            return;
        }
        Soloud::filter_fade(voice, filter, attribute, value, time_sec);
    }

    pub fn set_filter_param(&self, voice: i32, filter: i32, attribute: i32, value: f32) {
        if !self.initialized() {
            return;
        }
        Soloud::filter_set(voice, filter, attribute, value);
    }

    pub fn set_filter(&self, index: i32, filter: Option<&AudioFilter>) {
        if !self.initialized() {
            return;
        }
        Soloud::set_global_filter(index, filter.map_or(0, |f| f.handle));
    }

    pub fn count_playing(&self, source: &dyn AudioSource) -> i32 {
        if !self.initialized() || source.handle() <= 0 {
            return 0;
        }
        Soloud::source_count(source.handle())
    }

    pub fn count_total_playing(&self) -> i32 {
        if !self.initialized() {
            return 0;
        }
        Soloud::active_voice_count()
    }

    pub fn dispose(&self) {
        if !self.initialized() {
            return;
        }
        Soloud::stop_all();
        Soloud::deinit();
        self.initialized.store(false, Ordering::Relaxed);
    }
}
