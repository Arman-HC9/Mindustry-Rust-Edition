// port of: Arc-160.8/arc-core/src/arc/audio/Soloud.java (the native engine: the C++ SoLoud mixer has no Java source)

//! The audio engine behind `arc_core::audio::soloud::Soloud`: a software mixer feeding an SDL audio device.
//!
//! Port notes: SoLoud is a native library whose natives are JNI without source, so this is a new implementation of the contract that
//! `arc.audio` relies on. Sounds (`wav_*`) are decoded completely at load time; music (`stream_*`) is decoded while it plays.
//! Supported: voices with volume / pan / pitch / looping / pause / seek / protection, per-source limits (`maxConcurrent`, single
//! instance), buses (a bus voice scales the voices played on it) and the global pause. The effect filters (biquad, echo, reverb…)
//! hand out handles and accept their parameters but do not process the audio.

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use arc_core::audio::soloud::SoloudBackend;
use sdl2_sys as sys;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{Decoder, DecoderOptions};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

const SAMPLE_RATE: i32 = 44100;
const BUFFER_FRAMES: u16 = 1024;

/// Encoded audio kept in memory (`wav_load_bytes`/`stream_load_bytes`) or on disk (`*_load_file`).
#[derive(Clone)]
enum Encoded {
    Bytes(Arc<Vec<u8>>),
    File(String),
}

struct SharedBytes(Arc<Vec<u8>>);

impl AsRef<[u8]> for SharedBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// An opened decoder producing stereo frames.
struct StreamDecoder {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    rate: u32,
    pending: Vec<f32>,
    pending_pos: usize,
    channels: usize,
}

impl StreamDecoder {
    fn open(src: &Encoded) -> Result<StreamDecoder, String> {
        let source: Box<dyn MediaSource> = match src {
            Encoded::Bytes(b) => Box::new(Cursor::new(SharedBytes(b.clone()))),
            Encoded::File(p) => Box::new(std::fs::File::open(p).map_err(|e| format!("{p}: {e}"))?),
        };
        let mss = MediaSourceStream::new(source, Default::default());
        let probed = symphonia::default::get_probe().format(&Hint::new(), mss, &FormatOptions::default(), &MetadataOptions::default()).map_err(|e| format!("unsupported audio format: {e}"))?;
        let format = probed.format;
        let track = format.default_track().ok_or("no audio track")?;
        let track_id = track.id;
        let rate = track.codec_params.sample_rate.ok_or("unknown sample rate")?;
        let channels = track.codec_params.channels.map_or(2, |c| c.count()).max(1);
        let decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).map_err(|e| format!("no decoder: {e}"))?;
        Ok(StreamDecoder { format, decoder, track_id, rate, pending: Vec::new(), pending_pos: 0, channels })
    }

    /// Decodes the next packet into `pending` (interleaved, `channels` per frame). False at the end of the stream.
    fn refill(&mut self) -> bool {
        loop {
            let packet = match self.format.next_packet() {
                Ok(p) => p,
                Err(_) => return false,
            };
            if packet.track_id() != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(buf) => {
                    let spec = *buf.spec();
                    let mut sb = SampleBuffer::<f32>::new(buf.capacity() as u64, spec);
                    sb.copy_interleaved_ref(buf);
                    self.channels = spec.channels.count().max(1);
                    self.pending.clear();
                    self.pending.extend_from_slice(sb.samples());
                    self.pending_pos = 0;
                    if !self.pending.is_empty() {
                        return true;
                    }
                }
                Err(SymError::DecodeError(_)) => continue,
                Err(_) => return false,
            }
        }
    }

    fn next_frame(&mut self) -> Option<[f32; 2]> {
        if self.pending_pos + self.channels > self.pending.len() && !self.refill() {
            return None;
        }
        let f = &self.pending[self.pending_pos..self.pending_pos + self.channels];
        self.pending_pos += self.channels;
        Some(if self.channels == 1 { [f[0], f[0]] } else { [f[0], f[1]] })
    }

    fn seek(&mut self, seconds: f64) -> bool {
        let t = Time::from(seconds.max(0.0));
        let ok = self.format.seek(SeekMode::Accurate, SeekTo::Time { time: t, track_id: Some(self.track_id) }).is_ok();
        self.decoder.reset();
        self.pending.clear();
        self.pending_pos = 0;
        ok
    }
}

/// Decodes a whole file (sound effects).
fn decode_all(src: &Encoded) -> Result<(Vec<f32>, u32), String> {
    let mut d = StreamDecoder::open(src)?;
    let mut out = Vec::new();
    while let Some(f) = d.next_frame() {
        out.push(f[0]);
        out.push(f[1]);
    }
    Ok((out, d.rate))
}

enum SourceData {
    /// Fully decoded stereo frames.
    Wav { samples: Arc<Vec<f32>>, rate: u32 },
    /// Decoded while playing.
    Stream { src: Encoded, rate: u32, length: f64 },
    Bus,
}

struct Source {
    data: SourceData,
    looping: bool,
    single_instance: bool,
    max_concurrent: i32,
}

enum Reader {
    Wav { samples: Arc<Vec<f32>>, pos: usize },
    Stream(Box<StreamDecoder>),
    Bus,
}

struct Voice {
    id: i32,
    source: i64,
    /// the bus source this voice plays on, if any
    bus: i64,
    reader: Reader,
    rate: f64,
    volume: f32,
    pan: f32,
    pitch: f32,
    looping: bool,
    paused: bool,
    protected: bool,
    /// interpolation window: the last two frames read and the fraction between them
    a: [f32; 2],
    b: [f32; 2],
    t: f64,
    frames_read: u64,
    ended: bool,
    primed: bool,
}

impl Voice {
    fn pull(&mut self, src_loop: bool, src: &Encoded) -> Option<[f32; 2]> {
        match &mut self.reader {
            Reader::Wav { samples, pos } => {
                if *pos + 1 >= samples.len() {
                    if !src_loop {
                        return None;
                    }
                    *pos = 0;
                    if samples.len() < 2 {
                        return None;
                    }
                }
                let f = [samples[*pos], samples[*pos + 1]];
                *pos += 2;
                self.frames_read += 1;
                Some(f)
            }
            Reader::Stream(d) => {
                let f = match d.next_frame() {
                    Some(f) => Some(f),
                    None if src_loop => {
                        // restart the stream
                        match StreamDecoder::open(src) {
                            Ok(n) => {
                                **d = n;
                                d.next_frame()
                            }
                            Err(_) => None,
                        }
                    }
                    None => None,
                };
                if f.is_some() {
                    self.frames_read += 1;
                }
                f
            }
            Reader::Bus => None,
        }
    }
}

struct Mixer {
    sources: HashMap<i64, Source>,
    next_handle: i64,
    voices: Vec<Voice>,
    next_voice: i32,
    paused_all: bool,
    device_rate: f64,
}

impl Mixer {
    fn new() -> Mixer {
        Mixer { sources: HashMap::new(), next_handle: 1, voices: Vec::new(), next_voice: 1, paused_all: false, device_rate: SAMPLE_RATE as f64 }
    }

    fn add_source(&mut self, data: SourceData) -> i64 {
        let h = self.next_handle;
        self.next_handle += 1;
        self.sources.insert(h, Source { data, looping: false, single_instance: false, max_concurrent: 0 });
        h
    }

    fn voice(&mut self, id: i32) -> Option<&mut Voice> {
        self.voices.iter_mut().find(|v| v.id == id)
    }

    fn bus_volume(&self, bus_voice: i64) -> f32 {
        if bus_voice == 0 {
            return 1.0;
        }
        // `bus` of a voice is the handle of the bus source: the bus voice is the first voice playing it
        self.voices.iter().find(|v| v.source == bus_voice && matches!(v.reader, Reader::Bus)).map_or(1.0, |v| v.volume)
    }

    fn play(&mut self, handle: i64, bus: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        let Some(src) = self.sources.get(&handle) else { return 0 };
        let (single, max, src_loop) = (src.single_instance, src.max_concurrent, src.looping);
        let (reader, rate) = match &src.data {
            SourceData::Wav { samples, rate } => (Reader::Wav { samples: samples.clone(), pos: 0 }, *rate as f64),
            SourceData::Stream { src, rate, .. } => match StreamDecoder::open(src) {
                Ok(d) => (Reader::Stream(Box::new(d)), *rate as f64),
                Err(_) => return 0,
            },
            SourceData::Bus => (Reader::Bus, 1.0),
        };
        if single {
            self.voices.retain(|v| v.source != handle || v.protected);
        }
        if max > 0 {
            let mut same: Vec<usize> = self.voices.iter().enumerate().filter(|(_, v)| v.source == handle && !v.protected).map(|(i, _)| i).collect();
            while same.len() as i32 >= max {
                let i = same.remove(0);
                self.voices[i].ended = true;
                self.voices.remove(i);
                same = same.iter().map(|x| if *x > i { x - 1 } else { *x }).collect();
            }
        }
        let id = self.next_voice;
        self.next_voice = if self.next_voice == i32::MAX { 1 } else { self.next_voice + 1 };
        self.voices.push(Voice {
            id,
            source: handle,
            bus,
            reader,
            rate,
            volume,
            pan,
            pitch,
            looping: looping || src_loop,
            paused: false,
            protected: false,
            a: [0.0; 2],
            b: [0.0; 2],
            t: 1.0,
            frames_read: 0,
            ended: false,
            primed: false,
        });
        id
    }

    /// Fills `out` (interleaved stereo f32).
    fn mix(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        if self.paused_all {
            return;
        }
        let frames = out.len() / 2;
        // volumes of the buses, computed once per callback
        let bus_vol: HashMap<i64, f32> = self.voices.iter().filter(|v| matches!(v.reader, Reader::Bus)).map(|v| (v.source, v.volume)).collect();
        let sources: *const HashMap<i64, Source> = &self.sources;
        let device_rate = self.device_rate;
        for v in self.voices.iter_mut() {
            if v.paused || matches!(v.reader, Reader::Bus) {
                continue;
            }
            // SAFETY: `sources` is not modified while the voices are iterated.
            let source = unsafe { (*sources).get(&v.source) };
            let Some(source) = source else {
                v.ended = true;
                continue;
            };
            let src_loop = v.looping;
            let encoded = match &source.data {
                SourceData::Stream { src, .. } => src.clone(),
                _ => Encoded::Bytes(Arc::new(Vec::new())),
            };
            let bus_gain = if v.bus != 0 { bus_vol.get(&v.bus).copied().unwrap_or(1.0) } else { 1.0 };
            let angle = (v.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
            let (gl, gr) = (angle.cos() * std::f32::consts::SQRT_2, angle.sin() * std::f32::consts::SQRT_2);
            let gain = v.volume * bus_gain;
            let step = (v.pitch.max(0.01) as f64) * v.rate / device_rate;
            if !v.primed {
                v.primed = true;
                v.b = v.pull(src_loop, &encoded).unwrap_or_else(|| {
                    v.ended = true;
                    [0.0; 2]
                });
                v.a = v.b;
                v.t = 0.0;
            }
            for i in 0..frames {
                if v.ended {
                    break;
                }
                let t = v.t as f32;
                let l = v.a[0] + (v.b[0] - v.a[0]) * t;
                let r = v.a[1] + (v.b[1] - v.a[1]) * t;
                out[i * 2] += l * gain * gl;
                out[i * 2 + 1] += r * gain * gr;
                v.t += step;
                while v.t >= 1.0 {
                    v.t -= 1.0;
                    v.a = v.b;
                    match v.pull(src_loop, &encoded) {
                        Some(f) => v.b = f,
                        None => {
                            v.ended = true;
                            break;
                        }
                    }
                }
            }
        }
        // finished voices disappear (their ids become invalid), buses stay until stopped
        self.voices.retain(|v| !v.ended);
        for s in out.iter_mut() {
            *s = s.clamp(-1.0, 1.0);
        }
    }
}

/// The audio engine installed with `Soloud::set_backend`.
pub struct SdlSoloud {
    mixer: Arc<Mutex<Mixer>>,
    device: AtomicU32,
    filter_handles: Mutex<i64>,
}

unsafe extern "C" fn audio_callback(userdata: *mut libc::c_void, stream: *mut u8, len: libc::c_int) {
    // SAFETY: `userdata` is the mixer owned by `SdlSoloud` (alive while the device is open) and SDL gives a buffer of `len` bytes.
    let (mixer, samples) = unsafe { (&*(userdata as *const Mutex<Mixer>), std::slice::from_raw_parts_mut(stream as *mut f32, len as usize / 4)) };
    match mixer.lock() {
        Ok(mut m) => m.mix(samples),
        Err(_) => samples.fill(0.0),
    }
}

impl SdlSoloud {
    pub fn new() -> Arc<SdlSoloud> {
        Arc::new(SdlSoloud { mixer: Arc::new(Mutex::new(Mixer::new())), device: AtomicU32::new(0), filter_handles: Mutex::new(0) })
    }

    fn with<R>(&self, f: impl FnOnce(&mut Mixer) -> R) -> R {
        f(&mut self.mixer.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn filter(&self) -> i64 {
        let mut h = self.filter_handles.lock().unwrap();
        *h += 1;
        *h
    }
}

impl SoloudBackend for SdlSoloud {
    fn init(&self) {
        if self.device.load(Ordering::Relaxed) != 0 {
            return;
        }
        unsafe {
            if sys::SDL_WasInit(sys::SDL_INIT_AUDIO) == 0 && sys::SDL_InitSubSystem(sys::SDL_INIT_AUDIO) != 0 {
                panic!("ArcRuntimeException: Failed to initialize the SDL audio subsystem");
            }
            let mut desired: sys::SDL_AudioSpec = std::mem::zeroed();
            desired.freq = SAMPLE_RATE;
            desired.format = sys::AUDIO_F32SYS as sys::SDL_AudioFormat;
            desired.channels = 2;
            desired.samples = BUFFER_FRAMES;
            desired.callback = Some(audio_callback);
            desired.userdata = Arc::as_ptr(&self.mixer) as *mut libc::c_void;
            let mut obtained: sys::SDL_AudioSpec = std::mem::zeroed();
            let dev = sys::SDL_OpenAudioDevice(std::ptr::null(), 0, &desired, &mut obtained, sys::SDL_AUDIO_ALLOW_FREQUENCY_CHANGE as i32);
            if dev == 0 {
                let err = std::ffi::CStr::from_ptr(sys::SDL_GetError()).to_string_lossy().to_string();
                panic!("ArcRuntimeException: Failed to open the audio device: {err}");
            }
            self.with(|m| m.device_rate = obtained.freq as f64);
            self.device.store(dev, Ordering::Relaxed);
            sys::SDL_PauseAudioDevice(dev, 0);
        }
    }

    fn deinit(&self) {
        let dev = self.device.swap(0, Ordering::Relaxed);
        if dev != 0 {
            unsafe { sys::SDL_CloseAudioDevice(dev) };
        }
    }

    fn backend_string(&self) -> String {
        "SDL2".to_string()
    }
    fn backend_id(&self) -> i32 {
        2
    }
    fn backend_channels(&self) -> i32 {
        2
    }
    fn backend_samplerate(&self) -> i32 {
        self.with(|m| m.device_rate as i32)
    }
    fn backend_buffer_size(&self) -> i32 {
        BUFFER_FRAMES as i32
    }
    fn version(&self) -> i32 {
        202020
    }
    fn active_voice_count(&self) -> i32 {
        self.with(|m| m.voices.iter().filter(|v| !matches!(v.reader, Reader::Bus)).count() as i32)
    }
    fn stop_all(&self) {
        self.with(|m| m.voices.clear());
    }
    fn pause_all(&self, paused: bool) {
        self.with(|m| m.paused_all = paused);
    }

    fn biquad_set(&self, _handle: i64, _type_: i32, _frequency: f32, _resonance: f32) {}
    fn echo_set(&self, _handle: i64, _delay: f32, _decay: f32, _filter: f32) {}
    fn lofi_set(&self, _handle: i64, _sample_rate: f32, _bit_depth: f32) {}
    fn flanger_set(&self, _handle: i64, _delay: f32, _frequency: f32) {}
    fn wave_shaper_set(&self, _handle: i64, _amount: f32) {}
    fn bass_boost_set(&self, _handle: i64, _amount: f32) {}
    fn robotize_set(&self, _handle: i64, _freq: f32, _waveform: i32) {}
    fn freeverb_set(&self, _handle: i64, _mode: f32, _room_size: f32, _damp: f32, _width: f32) {}

    fn filter_biquad(&self) -> i64 {
        self.filter()
    }
    fn filter_echo(&self) -> i64 {
        self.filter()
    }
    fn filter_lofi(&self) -> i64 {
        self.filter()
    }
    fn filter_flanger(&self) -> i64 {
        self.filter()
    }
    fn filter_bass_boost(&self) -> i64 {
        self.filter()
    }
    fn filter_wave_shaper(&self) -> i64 {
        self.filter()
    }
    fn filter_robotize(&self) -> i64 {
        self.filter()
    }
    fn filter_freeverb(&self) -> i64 {
        self.filter()
    }

    fn set_global_filter(&self, _index: i32, _handle: i64) {}
    fn filter_fade(&self, _voice: i32, _filter: i32, _attribute: i32, _value: f32, _time_sec: f32) {}
    fn filter_set(&self, _voice: i32, _filter: i32, _attribute: i32, _value: f32) {}

    fn bus_new(&self) -> i64 {
        self.with(|m| m.add_source(SourceData::Bus))
    }

    fn id_seek(&self, id: i32, seconds: f32) {
        self.with(|m| {
            let Some(v) = m.voice(id) else { return };
            match &mut v.reader {
                Reader::Wav { pos, samples } => *pos = (((seconds.max(0.0) as f64) * v.rate) as usize * 2).min(samples.len()),
                Reader::Stream(d) => {
                    d.seek(seconds as f64);
                }
                Reader::Bus => {}
            }
            v.frames_read = ((seconds.max(0.0) as f64) * v.rate) as u64;
            v.primed = false;
        });
    }
    fn id_volume(&self, id: i32, volume: f32) {
        self.with(|m| {
            if let Some(v) = m.voice(id) {
                v.volume = volume;
            }
        });
    }
    fn id_get_volume(&self, id: i32) -> f32 {
        self.with(|m| m.voice(id).map_or(0.0, |v| v.volume))
    }
    fn id_pan(&self, id: i32, pan: f32) {
        self.with(|m| {
            if let Some(v) = m.voice(id) {
                v.pan = pan;
            }
        });
    }
    fn id_pitch(&self, id: i32, pitch: f32) {
        self.with(|m| {
            if let Some(v) = m.voice(id) {
                v.pitch = pitch;
            }
        });
    }
    fn id_pause(&self, id: i32, pause: bool) {
        self.with(|m| {
            if let Some(v) = m.voice(id) {
                v.paused = pause;
            }
        });
    }
    fn id_get_pause(&self, voice: i32) -> bool {
        self.with(|m| m.voice(voice).is_some_and(|v| v.paused))
    }
    fn id_protected(&self, id: i32, protect: bool) {
        self.with(|m| {
            if let Some(v) = m.voice(id) {
                v.protected = protect;
            }
        });
    }
    fn id_stop(&self, voice: i32) {
        self.with(|m| m.voices.retain(|v| v.id != voice));
    }
    fn id_looping(&self, voice: i32, looping: bool) {
        self.with(|m| {
            if let Some(v) = m.voice(voice) {
                v.looping = looping;
            }
        });
    }
    fn id_get_looping(&self, voice: i32) -> bool {
        self.with(|m| m.voice(voice).is_some_and(|v| v.looping))
    }
    fn id_position(&self, voice: i32) -> f32 {
        self.with(|m| m.voice(voice).map_or(0.0, |v| if v.rate > 0.0 { (v.frames_read as f64 / v.rate) as f32 } else { 0.0 }))
    }
    fn id_valid(&self, voice: i32) -> bool {
        self.with(|m| m.voice(voice).is_some())
    }

    fn wav_load_bytes(&self, bytes: &[u8], length: i32) -> i64 {
        let data = Encoded::Bytes(Arc::new(bytes[..(length.max(0) as usize).min(bytes.len())].to_vec()));
        match decode_all(&data) {
            Ok((samples, rate)) => self.with(|m| m.add_source(SourceData::Wav { samples: Arc::new(samples), rate })),
            Err(e) => panic!("ArcRuntimeException: Could not load sound: {e}"),
        }
    }
    fn wav_load_file(&self, path: &str) -> i64 {
        match decode_all(&Encoded::File(path.to_string())) {
            Ok((samples, rate)) => self.with(|m| m.add_source(SourceData::Wav { samples: Arc::new(samples), rate })),
            Err(e) => panic!("ArcRuntimeException: Could not load sound: {e}"),
        }
    }
    fn stream_load_bytes(&self, bytes: &[u8], length: i32) -> i64 {
        let src = Encoded::Bytes(Arc::new(bytes[..(length.max(0) as usize).min(bytes.len())].to_vec()));
        self.open_stream(src)
    }
    fn stream_load_file(&self, path: &str) -> i64 {
        self.open_stream(Encoded::File(path.to_string()))
    }
    fn stream_length(&self, handle: i64) -> f64 {
        self.with(|m| match m.sources.get(&handle).map(|s| &s.data) {
            Some(SourceData::Stream { length, .. }) => *length,
            _ => 0.0,
        })
    }
    fn wav_length(&self, handle: i64) -> f64 {
        self.with(|m| match m.sources.get(&handle).map(|s| &s.data) {
            Some(SourceData::Wav { samples, rate }) => samples.len() as f64 / 2.0 / *rate as f64,
            _ => 0.0,
        })
    }

    fn source_destroy(&self, handle: i64) {
        self.with(|m| {
            m.voices.retain(|v| v.source != handle);
            m.sources.remove(&handle);
        });
    }
    fn source_inaudible(&self, _handle: i64, _tick: bool, _play: bool) {}
    fn source_play(&self, handle: i64) -> i32 {
        self.with(|m| m.play(handle, 0, 1.0, 1.0, 0.0, false))
    }
    fn source_count(&self, handle: i64) -> i32 {
        self.with(|m| m.voices.iter().filter(|v| v.source == handle).count() as i32)
    }
    fn source_play_params(&self, handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        self.with(|m| m.play(handle, 0, volume, pitch, pan, looping))
    }
    fn source_play_bus(&self, handle: i64, bus_handle: i64, volume: f32, pitch: f32, pan: f32, looping: bool) -> i32 {
        self.with(|m| m.play(handle, bus_handle, volume, pitch, pan, looping))
    }
    fn source_priority(&self, _handle: i64, _priority: f32) {}
    fn source_min_concurrent_interrupt(&self, _handle: i64, _value: f32) {}
    fn source_max_concurrent(&self, handle: i64, max_concurrent: i32) {
        self.with(|m| {
            if let Some(s) = m.sources.get_mut(&handle) {
                s.max_concurrent = max_concurrent;
            }
        });
    }
    fn source_concurrent_group(&self, _handle: i64, _group: i32) {}
    fn source_loop(&self, handle: i64, looping: bool) {
        self.with(|m| {
            if let Some(s) = m.sources.get_mut(&handle) {
                s.looping = looping;
            }
        });
    }
    fn source_single_instance(&self, handle: i64, single: bool) {
        self.with(|m| {
            if let Some(s) = m.sources.get_mut(&handle) {
                s.single_instance = single;
            }
        });
    }
    fn source_stop(&self, handle: i64) {
        self.with(|m| m.voices.retain(|v| v.source != handle));
    }
    fn source_filter(&self, _handle: i64, _index: i32, _filter: i64) {}

    fn pause_device(&self) -> i32 {
        let dev = self.device.load(Ordering::Relaxed);
        if dev != 0 {
            unsafe { sys::SDL_PauseAudioDevice(dev, 1) };
        }
        0
    }
    fn resume_device(&self) -> i32 {
        let dev = self.device.load(Ordering::Relaxed);
        if dev != 0 {
            unsafe { sys::SDL_PauseAudioDevice(dev, 0) };
        }
        0
    }
}

impl SdlSoloud {
    fn open_stream(&self, src: Encoded) -> i64 {
        // the length is needed up front (`Music.getLength`): count the frames once
        let probe = match StreamDecoder::open(&src) {
            Ok(p) => p,
            Err(e) => panic!("ArcRuntimeException: Could not load music: {e}"),
        };
        let rate = probe.rate;
        let length = match probe.format.default_track().and_then(|t| t.codec_params.n_frames) {
            Some(n) => n as f64 / rate as f64,
            None => 0.0,
        };
        self.with(|m| m.add_source(SourceData::Stream { src, rate, length }))
    }
}
