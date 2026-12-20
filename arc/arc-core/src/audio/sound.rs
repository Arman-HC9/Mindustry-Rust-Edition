// port of: Arc-160.8/arc-core/src/arc/audio/Sound.java

//! A sound effect, loaded fully into memory (or streamed) and played on the sound bus.
//!
//! Port notes: sounds are shared between threads (`Arc<Sound>`: lazy sounds are loaded on `Core.executor`), so the state is
//! atomic / locked. `RandomSound` (a subclass that plays one of several sounds and never loads) is a `Sound` whose `sounds`
//! list is set, see `random_sound`. The `play`/`at`/`loop` overloads are suffixed by their arguments.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, RwLock};

use super::audio_bus::AudioBus;
use super::audio_source::{AudioSource, AudioSourceBase};
use super::soloud::Soloud;
use crate::application::ApplicationType;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::math::geom::position::Position;
use crate::math::mathf::Mathf;
use crate::rt::concurrent::AtomicF32;
use crate::rt::throwable::try_catch;
use crate::util::log::Log;
use crate::util::structs::Structs;
use crate::util::time::Time;

pub struct Sound {
    base: AudioSourceBase,
    pub bus: RwLock<Option<Arc<AudioBus>>>,
    pub file: RwLock<Option<Fi>>,
    falloff_offset: AtomicF32,
    min_interval: AtomicI64,
    last_time_played: AtomicI64,
    last_voice: AtomicI32,
    last_volume: AtomicF32,
    stream: AtomicBool,
    lazy_load: AtomicBool,
    currently_loading: AtomicBool,
    /// `RandomSound.sounds` (`None` for a plain sound).
    pub(crate) random: RwLock<Option<Vec<Arc<Sound>>>>,
}

impl Default for Sound {
    fn default() -> Self {
        Self::new()
    }
}

impl Sound {
    /// `new Sound()`: an empty sound that plays nothing.
    pub fn new() -> Self {
        Sound {
            base: AudioSourceBase::default(),
            bus: RwLock::new(if Core::has_audio() { Some(Core::audio().sound_bus()) } else { None }),
            file: RwLock::new(None),
            falloff_offset: AtomicF32::new(0.0),
            min_interval: AtomicI64::new(16),
            last_time_played: AtomicI64::new(0),
            last_voice: AtomicI32::new(0),
            last_volume: AtomicF32::new(0.0),
            stream: AtomicBool::new(false),
            lazy_load: AtomicBool::new(false),
            currently_loading: AtomicBool::new(false),
            random: RwLock::new(None),
        }
    }

    /// `new Sound(Fi file)`
    pub fn new_file(file: &Fi) -> Self {
        let s = Self::new();
        s.load_file(file);
        s
    }

    pub fn create_stream(file: &Fi) -> Sound {
        let sound = Sound::new();
        let r = try_catch(|| {
            *sound.file.write().unwrap() = Some(file.clone());
            sound.stream.store(true, Ordering::Relaxed);
            sound.base.set_handle(Soloud::stream_load_file(&file.path()));
        });
        if let Err(e) = r {
            Log::err_with(&format!("Failed loading sound from {file}"), &e);
        }
        sound
    }

    pub fn create_lazy(file: &Fi) -> Sound {
        let sound = Sound::new();
        sound.load_lazy(file);
        sound
    }

    fn is_random(&self) -> bool {
        self.random.read().unwrap().is_some()
    }

    /// `load(byte[] data, boolean stream)`
    pub fn load_bytes(&self, data: &[u8], stream: bool) {
        self.stream.store(stream, Ordering::Relaxed);
        let handle =
            if stream { Soloud::stream_load_bytes(data, data.len() as i32) } else { Soloud::wav_load_bytes(data, data.len() as i32) };
        self.base.set_handle(handle);
        if Core::has_audio() {
            let max = Core::audio().default_sound_max_concurrent.load(Ordering::Relaxed);
            if max > 0 {
                self.set_max_concurrent(max);
            }
        }
    }

    /// `load(Fi file)` (does nothing for a `RandomSound`)
    pub fn load_file(&self, file: &Fi) {
        if self.is_random() {
            return;
        }
        *self.file.write().unwrap() = Some(file.clone());
        self.load_bytes(&file.read_bytes(), false);
    }

    pub fn load_lazy(&self, file: &Fi) {
        *self.file.write().unwrap() = Some(file.clone());
        self.lazy_load.store(true, Ordering::Relaxed);
    }

    /// `isLazy()`
    pub fn is_lazy(&self) -> bool {
        self.lazy_load.load(Ordering::Relaxed) || self.currently_loading.load(Ordering::Relaxed)
    }

    /// Loads a lazy sound on `Core.executor`, then runs `complete` (on the executor thread, as in Java).
    pub fn check_lazy_load(self: &Arc<Self>, complete: impl FnOnce() + Send + 'static) {
        let file = self.file.read().unwrap().clone();
        if self.handle() == 0 && self.lazy_load.load(Ordering::Relaxed) && !self.currently_loading.load(Ordering::Relaxed) {
            if let Some(file) = file {
                self.currently_loading.store(true, Ordering::Relaxed);
                let this = self.clone();
                Core::executor().execute(move || {
                    let r = try_catch(|| {
                        //make sure it doesn't attempt lazy loading again
                        this.lazy_load.store(false, Ordering::Relaxed);
                        this.load_file(&file);
                        this.set_params_after_load();
                        this.currently_loading.store(false, Ordering::Relaxed);
                    });
                    match r {
                        Ok(()) => complete(),
                        Err(err) => {
                            this.currently_loading.store(false, Ordering::Relaxed);
                            Log::err_with(&format!("Error loading sound: {file}"), &err);
                        }
                    }
                });
            }
        }
    }

    /// `play(float volume, float pitch, float pan, boolean loop, boolean checkFrame, AudioBus bus)`
    pub fn play_full(self: &Arc<Self>, mut volume: f32, mut pitch: f32, mut pan: f32, looping: bool, check_frame: bool, bus: Option<&Arc<AudioBus>>) -> i32 {
        // RandomSound.play
        if let Some(sounds) = self.random.read().unwrap().as_ref() {
            if !sounds.is_empty() {
                return Structs::random(sounds).unwrap().play_full(volume, pitch, pan, looping, check_frame, bus);
            }
            return -1;
        }

        let audio = Core::audio();
        if !audio.initialized() || self.currently_loading.load(Ordering::Relaxed) {
            return -1;
        }

        if self.handle() == 0 && self.lazy_load.load(Ordering::Relaxed) {
            let (fvolume, fpitch, fpan) = (volume, pitch, pan);
            let this = self.clone();
            let fbus = bus.cloned();
            self.check_lazy_load(move || {
                if !looping {
                    this.play_full(fvolume, fpitch, fpan, looping, check_frame, fbus.as_ref());
                }
            });
        }

        let Some(bus) = bus else { return -1 };
        if self.handle() == 0 {
            return -1;
        }

        if check_frame && Time::time_since_millis(self.last_time_played.load(Ordering::Relaxed)) <= self.min_interval.load(Ordering::Relaxed) {
            //when a sound was already played this frame, intensify the volume of the last played voice instead of playing a new one
            let last_volume = self.last_volume.get();
            if volume > last_volume {
                let v = last_volume.max((last_volume + volume).min(volume * 1.25));
                self.last_volume.set(v);
                audio.set(self.last_voice.load(Ordering::Relaxed), pan, v);
            }
            return -1;
        }

        if volume.is_infinite() || volume.is_nan() {
            volume = 0.0;
        }
        if pan.is_infinite() || pan.is_nan() {
            pan = 0.0;
        }
        if pitch.is_infinite() || pitch.is_nan() {
            pitch = 1.0;
        }

        self.last_volume.set(volume);
        self.last_time_played.store(Time::millis(), Ordering::Relaxed);
        let voice = Soloud::source_play_bus(
            self.handle(),
            bus.handle(),
            volume,
            Mathf::clamp(pitch * audio.global_pitch.get(), 0.0001, 10.0),
            Mathf::clamp(pan, -1.0, 1.0),
            looping,
        );
        self.last_voice.store(voice, Ordering::Relaxed);
        voice
    }

    /// `play(float volume, float pitch, float pan, boolean loop, boolean checkFrame)`
    pub fn play_check(self: &Arc<Self>, volume: f32, pitch: f32, pan: f32, looping: bool, check_frame: bool) -> i32 {
        let bus = self.bus.read().unwrap().clone();
        self.play_full(volume, pitch, pan, looping, check_frame, bus.as_ref())
    }

    pub fn set_bus(&self, bus: Option<Arc<AudioBus>>) {
        *self.bus.write().unwrap() = bus;
    }

    pub fn calc_pan(&self, x: f32, _y: f32) -> f32 {
        if Core::app_type() == Some(ApplicationType::headless) {
            return 0.0;
        }
        let camera = Core::camera();
        Mathf::clamp((x - camera.position.x) / (camera.width / 2.0), -0.9, 0.9)
    }

    pub fn calc_volume(&self, x: f32, y: f32) -> f32 {
        self.calc_falloff(x, y) * Core::audio().sfx_volume.get()
    }

    pub fn calc_falloff(&self, x: f32, y: f32) -> f32 {
        if Core::app_type() == Some(ApplicationType::headless) {
            return 1.0;
        }
        let camera = Core::camera();
        let falloff_offset = self.falloff_offset.get();
        let dst2 = (Mathf::dst2(x, y, camera.position.x, camera.position.y) - falloff_offset * falloff_offset).max(0.0);
        Mathf::clamp01(1.0 / (dst2 / Core::audio().falloff.get()))
    }

    /// `at(float x, float y, float pitch)`
    pub fn at_pitch(self: &Arc<Self>, x: f32, y: f32, pitch: f32) -> i32 {
        self.at_volume(x, y, pitch, 1.0)
    }

    /// `at(float x, float y, float pitch, float volume, boolean checkFrame)`
    pub fn at_check(self: &Arc<Self>, x: f32, y: f32, pitch: f32, volume: f32, check_frame: bool) -> i32 {
        let vol = self.calc_volume(x, y) * volume;
        if vol < 0.005 {
            return -1; //discard
        }
        self.play_check(vol, pitch, self.calc_pan(x, y), false, check_frame)
    }

    /// `at(float x, float y, float pitch, float volume, AudioBus bus)`
    pub fn at_bus(self: &Arc<Self>, x: f32, y: f32, pitch: f32, volume: f32, bus: &Arc<AudioBus>) -> i32 {
        let vol = self.calc_volume(x, y) * volume;
        if vol < 0.005 {
            return -1; //discard
        }
        self.play_full(vol, pitch, self.calc_pan(x, y), false, true, Some(bus))
    }

    /// `at(Position pos, float pitch, float volume)`
    pub fn at_pos_volume(self: &Arc<Self>, pos: &dyn Position, pitch: f32, volume: f32) -> i32 {
        self.at_volume(pos.get_x(), pos.get_y(), pitch, volume)
    }

    /// `at(float x, float y, float pitch, float volume)`
    pub fn at_volume(self: &Arc<Self>, x: f32, y: f32, pitch: f32, volume: f32) -> i32 {
        self.at_check(x, y, pitch, volume, true)
    }

    /// `at(float x, float y)`
    pub fn at(self: &Arc<Self>, x: f32, y: f32) -> i32 {
        self.at_pitch(x, y, 1.0)
    }

    /// `at(Position pos)`
    pub fn at_pos(self: &Arc<Self>, pos: &dyn Position) -> i32 {
        self.at(pos.get_x(), pos.get_y())
    }

    /// `at(Position pos, float pitch)`
    pub fn at_pos_pitch(self: &Arc<Self>, pos: &dyn Position, pitch: f32) -> i32 {
        self.at_pitch(pos.get_x(), pos.get_y(), pitch)
    }

    /// `play()`
    pub fn play(self: &Arc<Self>) -> i32 {
        self.play_volume(Core::audio().sfx_volume.get())
    }

    /// `play(AudioBus bus)`
    pub fn play_on(self: &Arc<Self>, bus: &Arc<AudioBus>) -> i32 {
        self.play_full(Core::audio().sfx_volume.get(), 1.0, 0.0, false, true, Some(bus))
    }

    /// `play(float volume)`
    pub fn play_volume(self: &Arc<Self>, volume: f32) -> i32 {
        self.play_pan(volume, 1.0, 0.0)
    }

    /// `play(float volume, float pitch, float pan, boolean loop)`
    pub fn play_loop(self: &Arc<Self>, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        self.play_check(volume, pitch, pan, looping, true)
    }

    /// `play(float volume, float pitch, float pan)`
    pub fn play_pan(self: &Arc<Self>, volume: f32, pitch: f32, pan: f32) -> i32 {
        self.play_loop(volume, pitch, pan, false)
    }

    /// `loop()`
    pub fn r#loop(self: &Arc<Self>) -> i32 {
        self.loop_volume(1.0)
    }

    /// `loop(float volume)`
    pub fn loop_volume(self: &Arc<Self>, volume: f32) -> i32 {
        self.loop_pan(volume, 1.0, 0.0)
    }

    /// `loop(float volume, float pitch, float pan)`
    pub fn loop_pan(self: &Arc<Self>, volume: f32, pitch: f32, pan: f32) -> i32 {
        self.play_loop(volume, pitch, pan, true)
    }

    pub fn set_min_interval(&self, interval: i64) {
        self.min_interval.store(interval, Ordering::Relaxed);
    }

    pub fn set_falloff_offset(&self, falloff_offset: f32) {
        self.falloff_offset.set(falloff_offset);
    }
}

impl AudioSource for Sound {
    fn source(&self) -> &AudioSourceBase {
        &self.base
    }

    fn is_lazy(&self) -> bool {
        self.lazy_load.load(Ordering::Relaxed) || self.currently_loading.load(Ordering::Relaxed)
    }

    fn get_length(&self) -> f32 {
        if self.handle() == 0 || !Core::audio().initialized() {
            return 0.0;
        }
        if self.stream.load(Ordering::Relaxed) {
            Soloud::stream_length(self.handle()) as f32
        } else {
            Soloud::wav_length(self.handle()) as f32
        }
    }
}

impl std::fmt::Display for Sound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.file.read().unwrap().as_ref() {
            None => write!(f, "Sound: (uninitialized)"),
            Some(file) => write!(f, "Sound: {file}"),
        }
    }
}
