//! arc.audio over a recording SoLoud backend: initialization, buses, sound playing rules, lazy loading on Core.executor,
//! RandomSound, Music; and the disabled path when no native backend is installed.
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

use arc_core::audio::audio::Audio;
use arc_core::audio::audio_source::AudioSource;
use arc_core::audio::music::Music;
use arc_core::audio::random_sound::RandomSound;
use arc_core::audio::sound::Sound;
use arc_core::audio::soloud::{Soloud, SoloudBackend};
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::mock::mock_application::MockApplication;
use arc_core::settings::Settings;

#[derive(Default)]
struct Rec {
    log: Mutex<Vec<String>>,
    handles: AtomicI64,
    voices: AtomicI32,
}

impl Rec {
    fn log(&self, s: String) {
        self.log.lock().unwrap().push(s);
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.log.lock().unwrap())
    }
}

#[allow(unused_variables)]
impl SoloudBackend for Rec {
    fn init(&self) {
        self.log("init".into());
    }
    fn deinit(&self) {
        self.log("deinit".into());
    }
    fn backend_string(&self) -> String {
        "test".into()
    }
    fn backend_id(&self) -> i32 {
        0
    }
    fn backend_channels(&self) -> i32 {
        2
    }
    fn backend_samplerate(&self) -> i32 {
        44100
    }
    fn backend_buffer_size(&self) -> i32 {
        512
    }
    fn version(&self) -> i32 {
        202002
    }
    fn active_voice_count(&self) -> i32 {
        3
    }
    fn stop_all(&self) {
        self.log("stopAll".into());
    }
    fn pause_all(&self, paused: bool) {}
    fn biquad_set(&self, handle: i64, type_: i32, frequency: f32, resonance: f32) {}
    fn echo_set(&self, handle: i64, delay: f32, decay: f32, filter: f32) {}
    fn lofi_set(&self, handle: i64, sample_rate: f32, bit_depth: f32) {}
    fn flanger_set(&self, handle: i64, delay: f32, frequency: f32) {}
    fn wave_shaper_set(&self, handle: i64, amount: f32) {}
    fn bass_boost_set(&self, handle: i64, amount: f32) {}
    fn robotize_set(&self, handle: i64, freq: f32, waveform: i32) {}
    fn freeverb_set(&self, handle: i64, mode: f32, room_size: f32, damp: f32, width: f32) {}
    fn filter_biquad(&self) -> i64 {
        100
    }
    fn filter_echo(&self) -> i64 {
        101
    }
    fn filter_lofi(&self) -> i64 {
        102
    }
    fn filter_flanger(&self) -> i64 {
        103
    }
    fn filter_bass_boost(&self) -> i64 {
        104
    }
    fn filter_wave_shaper(&self) -> i64 {
        105
    }
    fn filter_robotize(&self) -> i64 {
        106
    }
    fn filter_freeverb(&self) -> i64 {
        107
    }
    fn set_global_filter(&self, index: i32, handle: i64) {
        self.log(format!("globalFilter {index} {handle}"));
    }
    fn filter_fade(&self, voice: i32, filter: i32, attribute: i32, value: f32, time_sec: f32) {}
    fn filter_set(&self, voice: i32, filter: i32, attribute: i32, value: f32) {}
    fn bus_new(&self) -> i64 {
        let h = self.handles.fetch_add(1, Ordering::SeqCst) + 1;
        self.log(format!("busNew {h}"));
        h
    }
    fn id_seek(&self, id: i32, seconds: f32) {}
    fn id_volume(&self, id: i32, volume: f32) {
        self.log(format!("idVolume {id} {volume}"));
    }
    fn id_get_volume(&self, id: i32) -> f32 {
        1.0
    }
    fn id_pan(&self, id: i32, pan: f32) {
        self.log(format!("idPan {id} {pan}"));
    }
    fn id_pitch(&self, id: i32, pitch: f32) {}
    fn id_pause(&self, id: i32, pause: bool) {}
    fn id_get_pause(&self, voice: i32) -> bool {
        false
    }
    fn id_protected(&self, id: i32, protect: bool) {
        self.log(format!("protect {id} {protect}"));
    }
    fn id_stop(&self, voice: i32) {}
    fn id_looping(&self, voice: i32, looping: bool) {}
    fn id_get_looping(&self, voice: i32) -> bool {
        false
    }
    fn id_position(&self, voice: i32) -> f32 {
        0.0
    }
    fn id_valid(&self, voice: i32) -> bool {
        false
    }
    fn wav_load_bytes(&self, bytes: &[u8], length: i32) -> i64 {
        if bytes == b"bad" {
            panic!("ArcRuntimeException: File not found");
        }
        let h = self.handles.fetch_add(1, Ordering::SeqCst) + 1;
        self.log(format!("wavLoad {length} -> {h}"));
        h
    }
    fn wav_load_file(&self, path: &str) -> i64 {
        0
    }
    fn stream_load_bytes(&self, bytes: &[u8], length: i32) -> i64 {
        0
    }
    fn stream_load_file(&self, path: &str) -> i64 {
        let h = self.handles.fetch_add(1, Ordering::SeqCst) + 1;
        self.log(format!("streamLoad {} -> {h}", path.ends_with(".ogg")));
        h
    }
    fn stream_length(&self, handle: i64) -> f64 {
        12.5
    }
    fn wav_length(&self, handle: i64) -> f64 {
        0.25
    }
    fn source_destroy(&self, handle: i64) {}
    fn source_inaudible(&self, handle: i64, tick: bool, play: bool) {}
    fn source_play(&self, handle: i64) -> i32 {
        self.voices.fetch_add(1, Ordering::SeqCst) + 1
    }
    fn source_count(&self, handle: i64) -> i32 {
        1
    }
    fn source_play_params(&self, handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        0
    }
    fn source_play_bus(&self, handle: i64, bus_handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        let v = self.voices.fetch_add(1, Ordering::SeqCst) + 1;
        self.log(format!("play {handle} bus={bus_handle} vol={volume} pitch={pitch} pan={pan} loop={looping} -> {v}"));
        v
    }
    fn source_priority(&self, handle: i64, priority: f32) {}
    fn source_min_concurrent_interrupt(&self, handle: i64, value: f32) {
        self.log(format!("minInterrupt {handle} {value}"));
    }
    fn source_max_concurrent(&self, handle: i64, max_concurrent: i32) {
        self.log(format!("maxConcurrent {handle} {max_concurrent}"));
    }
    fn source_concurrent_group(&self, handle: i64, group: i32) {}
    fn source_loop(&self, handle: i64, looping: bool) {}
    fn source_single_instance(&self, handle: i64, single: bool) {}
    fn source_stop(&self, handle: i64) {}
    fn source_filter(&self, handle: i64, index: i32, filter: i64) {}
    fn pause_device(&self) -> i32 {
        0
    }
    fn resume_device(&self) -> i32 {
        0
    }
}

#[test]
fn audio_with_backend() {
    // no backend: initialization fails and sound is disabled (like Java without natives)
    let disabled = Audio::new();
    assert!(!disabled.initialized());
    assert_eq!(disabled.count_total_playing(), 0);

    Core::set_app(Box::new(MockApplication::new()));
    Core::set_settings(Settings::new());
    let rec = Arc::new(Rec::default());
    Soloud::set_backend(Some(rec.clone()));
    let audio = Audio::new();
    assert!(audio.initialized());
    Core::set_audio(audio.clone());
    assert_eq!(rec.take(), vec!["init", "busNew 1", "busNew 2"]);
    assert_eq!(audio.sound_bus().handle(), 1);
    assert_eq!(audio.music_bus().handle(), 2);
    assert_eq!(audio.count_total_playing(), 3);

    let sound = Arc::new(Sound::new());
    sound.load_bytes(b"abcd", false);
    assert_eq!(rec.take(), vec!["wavLoad 4 -> 3", "maxConcurrent 3 6"]);
    assert_eq!(sound.get_length(), 0.25);
    sound.set_min_concurrent_interrupt_fraction(0.1, 0.2);
    assert_eq!(rec.take(), vec!["minInterrupt 3 0.05"]);

    assert_eq!(sound.play_pan(0.5, 2.0, 0.25), 3);
    // played again within the same frame: the last voice gets louder instead
    assert_eq!(sound.play_pan(0.8, 1.0, 0.5), -1);
    assert_eq!(sound.play_pan(0.1, 1.0, 0.5), -1);
    assert_eq!(rec.take(), vec!["play 3 bus=1 vol=0.5 pitch=2 pan=0.25 loop=false -> 3", "idVolume 3 1", "idPan 3 0.5"]);
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(sound.play_loop(f32::NAN, 100.0, 5.0, true), 4);
    assert_eq!(rec.take(), vec!["play 3 bus=1 vol=0 pitch=10 pan=1 loop=true -> 4"]);

    // a bad file: newSound logs the error and returns an empty sound
    let dir = std::env::temp_dir().join(format!("audio-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bad.wav"), b"bad").unwrap();
    std::fs::write(dir.join("ok.wav"), b"okokok").unwrap();
    let bad = audio.new_sound(&Fi::new(dir.join("bad.wav").to_str().unwrap()));
    assert!(!bad.valid());
    rec.take();

    // lazy loading on Core.executor, then playing the requested sound once loaded
    let lazy = Arc::new(Sound::create_lazy(&Fi::new(dir.join("ok.wav").to_str().unwrap())));
    assert!(lazy.is_lazy());
    assert_eq!(lazy.play_pan(0.3, 1.0, 0.0), -1);
    for _ in 0..200 {
        if rec.log.lock().unwrap().iter().any(|l| l.starts_with("play")) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(rec.take(), vec!["wavLoad 6 -> 4", "maxConcurrent 4 6", "maxConcurrent 4 6", "play 4 bus=1 vol=0.3 pitch=1 pan=0 loop=false -> 5"]);
    assert!(!lazy.is_lazy() && lazy.valid());

    let random = Arc::new(RandomSound::new(vec![sound.clone()]));
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(random.play_pan(0.2, 1.0, 0.0), 6);
    assert!(!RandomSound::empty().valid());
    assert_eq!(Arc::new(RandomSound::empty()).play_pan(1.0, 1.0, 0.0), -1);
    rec.take();

    let music = Music::create(&Fi::new("music/menu.ogg"));
    music.set_volume(0.7);
    music.play();
    assert_eq!(music.get_length(), 12.5);
    assert_eq!(rec.take(), vec!["streamLoad true -> 5", "play 5 bus=2 vol=0.7 pitch=1 pan=0 loop=false -> 7", "protect 7 true"]);

    audio.set_filter(0, Some(&arc_core::audio::filters::EchoFilter::new()));
    audio.dispose();
    assert!(!audio.initialized());
    assert_eq!(rec.take(), vec!["globalFilter 0 101", "stopAll", "deinit"]);
    let _ = std::fs::remove_dir_all(&dir);
}
