// port of: Arc-160.8/arc-core/src/arc/audio/Soloud.java

//! JNI bindings for the Soloud library.
//!
//! Port notes: Java binds these functions to Arc's native library (a modified SoLoud: voice priorities, concurrency limits and
//! groups, ...) through JNI. The Rust port keeps the same functions and forwards them to a [`SoloudBackend`] installed by the
//! platform backend (`Soloud::set_backend`). Without a backend every function behaves like a missing native library: it throws
//! (`UnsatisfiedLinkError`), so `Audio` fails to initialize and disables sound, as Java does when the natives cannot be loaded
//! (headless server, tests). Native errors are `ArcRuntimeException` panics, the Java exceptions they replace.

use std::sync::{Arc, RwLock};

/// The native audio engine (SoLoud). Each method is the native function of the same name.
#[allow(clippy::too_many_arguments)]
pub trait SoloudBackend: Send + Sync {
    fn init(&self);
    fn deinit(&self);
    fn backend_string(&self) -> String;
    fn backend_id(&self) -> i32;
    fn backend_channels(&self) -> i32;
    fn backend_samplerate(&self) -> i32;
    fn backend_buffer_size(&self) -> i32;
    fn version(&self) -> i32;
    fn active_voice_count(&self) -> i32;
    fn stop_all(&self);
    fn pause_all(&self, paused: bool);

    fn biquad_set(&self, handle: i64, type_: i32, frequency: f32, resonance: f32);
    fn echo_set(&self, handle: i64, delay: f32, decay: f32, filter: f32);
    fn lofi_set(&self, handle: i64, sample_rate: f32, bit_depth: f32);
    fn flanger_set(&self, handle: i64, delay: f32, frequency: f32);
    fn wave_shaper_set(&self, handle: i64, amount: f32);
    fn bass_boost_set(&self, handle: i64, amount: f32);
    fn robotize_set(&self, handle: i64, freq: f32, waveform: i32);
    fn freeverb_set(&self, handle: i64, mode: f32, room_size: f32, damp: f32, width: f32);

    fn filter_biquad(&self) -> i64;
    fn filter_echo(&self) -> i64;
    fn filter_lofi(&self) -> i64;
    fn filter_flanger(&self) -> i64;
    fn filter_bass_boost(&self) -> i64;
    fn filter_wave_shaper(&self) -> i64;
    fn filter_robotize(&self) -> i64;
    fn filter_freeverb(&self) -> i64;

    fn set_global_filter(&self, index: i32, handle: i64);
    fn filter_fade(&self, voice: i32, filter: i32, attribute: i32, value: f32, time_sec: f32);
    fn filter_set(&self, voice: i32, filter: i32, attribute: i32, value: f32);

    fn bus_new(&self) -> i64;

    fn id_seek(&self, id: i32, seconds: f32);
    fn id_volume(&self, id: i32, volume: f32);
    fn id_get_volume(&self, id: i32) -> f32;
    fn id_pan(&self, id: i32, pan: f32);
    fn id_pitch(&self, id: i32, pitch: f32);
    fn id_pause(&self, id: i32, pause: bool);
    fn id_get_pause(&self, voice: i32) -> bool;
    fn id_protected(&self, id: i32, protect: bool);
    fn id_stop(&self, voice: i32);
    fn id_looping(&self, voice: i32, looping: bool);
    fn id_get_looping(&self, voice: i32) -> bool;
    fn id_position(&self, voice: i32) -> f32;
    fn id_valid(&self, voice: i32) -> bool;

    fn wav_load_bytes(&self, bytes: &[u8], length: i32) -> i64;
    fn wav_load_file(&self, path: &str) -> i64;
    fn stream_load_bytes(&self, bytes: &[u8], length: i32) -> i64;
    fn stream_load_file(&self, path: &str) -> i64;
    fn stream_length(&self, handle: i64) -> f64;
    fn wav_length(&self, handle: i64) -> f64;

    fn source_destroy(&self, handle: i64);
    fn source_inaudible(&self, handle: i64, tick: bool, play: bool);
    fn source_play(&self, handle: i64) -> i32;
    fn source_count(&self, handle: i64) -> i32;
    fn source_play_params(&self, handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32;
    fn source_play_bus(&self, handle: i64, bus_handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32;
    fn source_priority(&self, handle: i64, priority: f32);
    fn source_min_concurrent_interrupt(&self, handle: i64, value: f32);
    fn source_max_concurrent(&self, handle: i64, max_concurrent: i32);
    fn source_concurrent_group(&self, handle: i64, group: i32);
    fn source_loop(&self, handle: i64, looping: bool);
    fn source_single_instance(&self, handle: i64, single: bool);
    fn source_stop(&self, handle: i64);
    fn source_filter(&self, handle: i64, index: i32, filter: i64);

    fn pause_device(&self) -> i32;
    fn resume_device(&self) -> i32;
}

static BACKEND: RwLock<Option<Arc<dyn SoloudBackend>>> = RwLock::new(None);

fn backend() -> Arc<dyn SoloudBackend> {
    BACKEND.read().unwrap().clone().unwrap_or_else(|| panic!("UnsatisfiedLinkError: no native audio backend (arc.audio.Soloud)"))
}

/// The static native functions of `Soloud`.
pub struct Soloud;

macro_rules! natives {
    ($( $(#[$m:meta])* fn $name:ident($($arg:ident: $t:ty),*) $(-> $r:ty)?; )*) => {
        $(
            $(#[$m])*
            pub fn $name($($arg: $t),*) $(-> $r)? {
                backend().$name($($arg),*)
            }
        )*
    };
}

#[allow(clippy::too_many_arguments)]
impl Soloud {
    /// Installs the native engine (Java: loading the native library).
    pub fn set_backend(backend: Option<Arc<dyn SoloudBackend>>) {
        *BACKEND.write().unwrap() = backend;
    }

    /// Whether a native engine is installed.
    pub fn has_backend() -> bool {
        BACKEND.read().unwrap().is_some()
    }

    natives! {
        /// Initializes the global SoLoud instance. Throws an `ArcRuntimeException` on failure.
        fn init();
        fn deinit();
        fn backend_string() -> String;
        fn backend_id() -> i32;
        fn backend_channels() -> i32;
        fn backend_samplerate() -> i32;
        fn backend_buffer_size() -> i32;
        fn version() -> i32;
        fn active_voice_count() -> i32;
        fn stop_all();
        fn pause_all(paused: bool);

        fn biquad_set(handle: i64, type_: i32, frequency: f32, resonance: f32);
        fn echo_set(handle: i64, delay: f32, decay: f32, filter: f32);
        fn lofi_set(handle: i64, sample_rate: f32, bit_depth: f32);
        fn flanger_set(handle: i64, delay: f32, frequency: f32);
        fn wave_shaper_set(handle: i64, amount: f32);
        fn bass_boost_set(handle: i64, amount: f32);
        fn robotize_set(handle: i64, freq: f32, waveform: i32);
        fn freeverb_set(handle: i64, mode: f32, room_size: f32, damp: f32, width: f32);

        fn filter_biquad() -> i64;
        fn filter_echo() -> i64;
        fn filter_lofi() -> i64;
        fn filter_flanger() -> i64;
        fn filter_bass_boost() -> i64;
        fn filter_wave_shaper() -> i64;
        fn filter_robotize() -> i64;
        fn filter_freeverb() -> i64;

        fn set_global_filter(index: i32, handle: i64);
        fn filter_fade(voice: i32, filter: i32, attribute: i32, value: f32, time_sec: f32);
        fn filter_set(voice: i32, filter: i32, attribute: i32, value: f32);

        fn bus_new() -> i64;

        fn id_seek(id: i32, seconds: f32);
        fn id_volume(id: i32, volume: f32);
        fn id_get_volume(id: i32) -> f32;
        fn id_pan(id: i32, pan: f32);
        fn id_pitch(id: i32, pitch: f32);
        fn id_pause(id: i32, pause: bool);
        fn id_get_pause(voice: i32) -> bool;
        fn id_protected(id: i32, protect: bool);
        fn id_stop(voice: i32);
        fn id_looping(voice: i32, looping: bool);
        fn id_get_looping(voice: i32) -> bool;
        fn id_position(voice: i32) -> f32;
        fn id_valid(voice: i32) -> bool;

        /// Throws an `ArcRuntimeException` if the data cannot be decoded.
        fn wav_load_bytes(bytes: &[u8], length: i32) -> i64;
        /// Throws an `ArcRuntimeException` if the file cannot be loaded.
        fn wav_load_file(path: &str) -> i64;
        /// Throws an `ArcRuntimeException` if the data cannot be decoded.
        fn stream_load_bytes(bytes: &[u8], length: i32) -> i64;
        /// Throws an `ArcRuntimeException` if the file cannot be loaded.
        fn stream_load_file(path: &str) -> i64;
        fn stream_length(handle: i64) -> f64;
        fn wav_length(handle: i64) -> f64;

        fn source_destroy(handle: i64);
        fn source_inaudible(handle: i64, tick: bool, play: bool);
        /// `sourcePlay(long handle)`
        fn source_play(handle: i64) -> i32;
        fn source_count(handle: i64) -> i32;
        /// `sourcePlay(long handle, float volume, float pitch, float pan, boolean loop)`
        fn source_play_params(handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32;
        fn source_play_bus(handle: i64, bus_handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32;
        fn source_priority(handle: i64, priority: f32);
        fn source_min_concurrent_interrupt(handle: i64, value: f32);
        fn source_max_concurrent(handle: i64, max_concurrent: i32);
        fn source_concurrent_group(handle: i64, group: i32);
        fn source_loop(handle: i64, looping: bool);
        fn source_single_instance(handle: i64, single: bool);
        fn source_stop(handle: i64);
        fn source_filter(handle: i64, index: i32, filter: i64);

        fn pause_device() -> i32;
        fn resume_device() -> i32;
    }
}
