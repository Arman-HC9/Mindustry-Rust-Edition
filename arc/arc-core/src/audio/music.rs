// port of: Arc-160.8/arc-core/src/arc/audio/Music.java

//! A streamed music track, played on the music bus.
//!
//! Port notes: shared like sounds (`Arc<Music>`, atomic state). `load` returns the Java checked exception as `Err`.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::RwLock;

use super::audio_source::{AudioSource, AudioSourceBase};
use super::soloud::Soloud;
use crate::application::ApplicationType;
use crate::core::Core;
use crate::files::fi::Fi;
use crate::files_class::FileType;
use crate::rt::concurrent::AtomicF32;
use crate::rt::jfile::JFile;
use crate::rt::system;
use crate::rt::throwable::{try_catch, Throwable};
use crate::util::log::Log;
use crate::util::os::OS;

pub struct Music {
    base: AudioSourceBase,
    pub file: RwLock<Option<Fi>>,
    voice: AtomicI32,
    looping: AtomicBool,
    volume: AtomicF32,
    pitch: AtomicF32,
    pan: AtomicF32,
}

impl Default for Music {
    fn default() -> Self {
        Self::new()
    }
}

impl Music {
    pub fn create(file: &Fi) -> Music {
        let music = Music::new();
        let r = try_catch(|| {
            *music.file.write().unwrap() = Some(file.clone());
            music.base.set_handle(Soloud::stream_load_file(&file.path()));
        });
        if let Err(e) = r {
            Log::err_with(&format!("Failed loading music from {file}"), &e);
        }
        music
    }

    /// `Music(Fi file) throws Exception`
    pub fn new_file(file: &Fi) -> Result<Music, Throwable> {
        let m = Music::new();
        m.load(file)?;
        Ok(m)
    }

    /// `Music()`
    pub fn new() -> Self {
        Music {
            base: AudioSourceBase::default(),
            file: RwLock::new(None),
            voice: AtomicI32::new(-1),
            looping: AtomicBool::new(false),
            volume: AtomicF32::new(1.0),
            pitch: AtomicF32::new(1.0),
            pan: AtomicF32::new(0.0),
        }
    }

    /// `load(byte[] bytes) throws Exception`
    pub fn load_bytes(&self, bytes: &[u8]) -> Result<(), Throwable> {
        let handle = try_catch(|| Soloud::stream_load_bytes(bytes, bytes.len() as i32))?;
        self.base.set_handle(handle);
        Ok(())
    }

    /// `load(Fi file) throws Exception`
    pub fn load(&self, file: &Fi) -> Result<(), Throwable> {
        self.load_cached(file, &Self::caches_of(file)?)
    }

    /// The files that `load(file)` tries as its cache. They depend on `Core.files` and `Core.settings`, which belong to the main thread:
    /// a background loader asks for them first and gives them to [`Music::load_cached`].
    pub fn caches_of(file: &Fi) -> Result<Vec<Fi>, Throwable> {
        Self::caches(&format!("{}__{}.{}", file.name_without_extension(), file.length(), file.extension()))
    }

    /// `load(Fi file)` with the files of `caches(...)` (any thread).
    pub fn load_cached(&self, file: &Fi, caches: &[Fi]) -> Result<(), Throwable> {
        *self.file.write().unwrap() = Some(file.clone());

        //on iOS, try to load from internal storage instead, as that prevents unnecessary copies
        if OS::get().is_ios && file.type_() == FileType::internal {
            let r = try_catch(|| {
                let path = Core::files().get_internal_storage_path();
                Soloud::stream_load_file(&format!("{}{}", if path.ends_with('/') { path.clone() } else { format!("{path}/") }, file.path()))
            });
            if let Ok(handle) = r {
                self.base.set_handle(handle);
                return Ok(());
            }
        }

        let mut last: Option<Throwable> = None;

        for result in caches {
            //check if file already exists (use length as "hash")
            if !(result.exists() && !result.is_directory() && result.length() == file.length()) {
                //save to the cached file
                try_catch(|| file.copy_to(result))?;
            }

            let jfile = result.file();
            let canonical = jfile.get_canonical_path().map_err(|e| Throwable::new("java.io.IOException", Some(&e.to_string())))?;
            match try_catch(|| Soloud::stream_load_file(&canonical)) {
                Ok(handle) => {
                    self.base.set_handle(handle);
                    return Ok(());
                }
                Err(e) => {
                    if let Ok(handle) = try_catch(|| Soloud::stream_load_file(&jfile.get_absolute_path())) {
                        self.base.set_handle(handle);
                        return Ok(());
                    }
                    last = Some(Throwable::new("arc.util.ArcRuntimeException", Some(&format!("Error loading music: {canonical}"))).with_cause(e));
                }
            }
        }

        match last {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    fn voice(&self) -> i32 {
        self.voice.load(Ordering::Relaxed)
    }

    pub fn play(&self) {
        if self.handle() == 0 || !Core::audio().initialized() {
            return;
        }

        if Soloud::id_valid(self.voice()) && Soloud::id_get_pause(self.voice()) {
            self.pause(false);
        } else {
            let voice = Soloud::source_play_bus(
                self.handle(),
                Core::audio().music_bus().handle(),
                self.volume.get(),
                self.pitch.get(),
                self.pan.get(),
                self.looping.load(Ordering::Relaxed),
            );
            self.voice.store(voice, Ordering::Relaxed);
            Soloud::id_protected(voice, true);
        }
    }

    pub fn pause(&self, pause: bool) {
        if self.handle() == 0 || self.voice() <= 0 {
            return;
        }
        Soloud::id_pause(self.voice(), pause);
    }

    pub fn is_playing(&self) -> bool {
        if self.handle() == 0 || self.voice() <= 0 {
            return false;
        }
        Soloud::id_valid(self.voice()) && !Soloud::id_get_pause(self.voice())
    }

    pub fn is_looping(&self) -> bool {
        self.looping.load(Ordering::Relaxed)
    }

    pub fn set_looping(&self, is_looping: bool) {
        self.looping.store(is_looping, Ordering::Relaxed);
        if self.handle() == 0 || self.voice() <= 0 {
            return;
        }
        Soloud::id_looping(self.voice(), is_looping);
    }

    pub fn get_volume(&self) -> f32 {
        self.volume.get()
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume.set(volume);
        if self.handle() == 0 || self.voice() <= 0 {
            return;
        }
        Soloud::id_volume(self.voice(), volume);
    }

    pub fn set(&self, pan: f32, volume: f32) {
        self.volume.set(volume);
        self.pan.set(pan);
        if self.handle() == 0 || self.voice() <= 0 {
            return;
        }
        Soloud::id_volume(self.voice(), volume);
        Soloud::id_pan(self.voice(), pan);
    }

    pub fn get_position(&self) -> f32 {
        if self.handle() == 0 {
            return 0.0;
        }
        Soloud::id_position(self.voice())
    }

    pub fn set_position(&self, position: f32) {
        if self.handle() == 0 || self.voice() <= 0 {
            return;
        }
        Soloud::id_seek(self.voice(), position);
    }

    /// The files a music track can be cached to, in order of preference.
    fn caches(name: &str) -> Result<Vec<Fi>, Throwable> {
        let dir = system::get_property("java.io.tmpdir");
        let tmp = match &dir {
            None => {
                let f = JFile::create_temp_file(name, Some("mind")).map_err(|e| Throwable::new("java.io.IOException", Some(&e.to_string())))?;
                Core::files().absolute(&f.get_absolute_path())
            }
            Some(dir) => Core::files().absolute(dir).child(name),
        };
        //prefer cache dir on android
        if Core::app_type() == Some(ApplicationType::android) {
            Ok(vec![Core::files().cache(name), Core::settings().get_data_directory().child("cache").child(name), tmp])
        } else {
            Ok(vec![Core::settings().get_data_directory().child("cache").child(name), Core::files().cache(name), tmp])
        }
    }
}

impl AudioSource for Music {
    fn source(&self) -> &AudioSourceBase {
        &self.base
    }

    fn stop(&self) {
        self.stop_base();
        self.voice.store(0, Ordering::Relaxed);
    }

    fn get_length(&self) -> f32 {
        if self.handle() == 0 || !Core::audio().initialized() {
            return 0.0;
        }
        Soloud::stream_length(self.handle()) as f32
    }
}

impl std::fmt::Display for Music {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.file.read().unwrap().as_ref() {
            None => write!(f, "SoloudMusic: null"),
            Some(file) => write!(f, "SoloudMusic: {file}"),
        }
    }
}
