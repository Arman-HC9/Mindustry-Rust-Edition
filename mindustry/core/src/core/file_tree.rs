// port of: Mindustry-160.8/core/src/mindustry/core/FileTree.java

//! Handles files in a modded context.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::assets::asset_descriptor::{AssetDescriptorRef, AssetType};
use arc_core::assets::asset_loader_parameters::ParamsRef;
use arc_core::assets::loaders::music_loader::MusicParameter;
use arc_core::assets::loaders::sound_loader::SoundParameter;
use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::log::Log;

use crate::vars::Vars;

pub struct FileTree {
    files: RefCell<ObjectMap<String, Fi>>,
    loaded_sounds: RefCell<ObjectMap<String, Arc<Sound>>>,
    loaded_music: RefCell<ObjectMap<String, Arc<Music>>>,
}

/// `desc.errored = Throwable::printStackTrace`
fn print_errors(desc: AssetDescriptorRef) {
    desc.borrow_mut().errored = Some(Rc::new(|e| Log::err("@", &[&e.to_string()])));
}

impl Default for FileTree {
    fn default() -> Self {
        Self::new()
    }
}

impl FileTree {
    pub fn new() -> Self {
        Self { files: RefCell::new(ObjectMap::new()), loaded_sounds: RefCell::new(ObjectMap::new()), loaded_music: RefCell::new(ObjectMap::new()) }
    }

    /// `addFile(String path, Fi f)`
    pub fn add_file(&self, path: &str, f: Fi) {
        self.files.borrow_mut().put(path.replace('\\', "/"), f);
    }

    /// Gets an asset file.
    pub fn get(&self, path: &str) -> Fi {
        self.get_safe(path, false)
    }

    /// Gets an asset file.
    pub fn get_safe(&self, path: &str, safe: bool) -> Fi {
        let files = self.files.borrow();
        if let Some(f) = files.get(&path.to_string()) {
            f.clone()
        } else if let Some(f) = files.get(&format!("/{path}")) {
            f.clone()
        } else if !Core::has_files() && !safe {
            // headless
            Fi::get(path)
        } else {
            Core::files().internal(path)
        }
    }

    /// Clears all mod files.
    pub fn clear(&self) {
        self.files.borrow_mut().clear();
    }

    /// `resolve(String fileName)`
    pub fn resolve(&self, file_name: &str) -> Fi {
        self.get(file_name)
    }

    /// Loads a sound file by name from the sounds/ folder. OGG and MP3 are supported; the extension is automatically added to the end of the
    /// file name. Results are cached; consecutive calls to this method with the same name will return the same sound instance.
    /// `loadSound(String soundName)`
    pub fn load_sound(&self, sound_name: &str) -> Arc<Sound> {
        if Vars::headless() {
            return crate::gen_::Sounds::none();
        }
        if let Some(s) = self.loaded_sounds.borrow().get(&sound_name.to_string()) {
            return s.clone();
        }

        let sound = Arc::new(Sound::new());
        self.loaded_sounds.borrow_mut().put(sound_name.to_string(), sound.clone());
        if let Some(path) = Self::get_audio_path(&format!("sounds/{sound_name}")) {
            let params: ParamsRef = Rc::new(SoundParameter::new_sound(Some(sound.clone())));
            print_errors(Core::assets().load_params(&path, AssetType::of::<Arc<Sound>>(), Some(params)));
        }
        sound
    }

    /// Loads a music file by name from the music/ folder. OGG and MP3 are supported; the extension is automatically added to the end of the
    /// file name. Results are cached; consecutive calls to this method with the same name will return the same music instance.
    /// `loadMusic(String musicName)`
    pub fn load_music(&self, music_name: &str) -> Arc<Music> {
        if Vars::headless() {
            return Arc::new(Music::new());
        }
        if let Some(m) = self.loaded_music.borrow().get(&music_name.to_string()) {
            return m.clone();
        }

        let music = Arc::new(Music::new());
        self.loaded_music.borrow_mut().put(music_name.to_string(), music.clone());
        if let Some(path) = Self::get_audio_path(&format!("music/{music_name}")) {
            let params: ParamsRef = Rc::new(MusicParameter::new_music(Some(music.clone())));
            print_errors(Core::assets().load_params(&path, AssetType::of::<Arc<Music>>(), Some(params)));
        }
        music
    }

    /// `getAudioPath(String name)`
    pub fn get_audio_path(name: &str) -> Option<String> {
        let ogg = Vars::tree().get(&format!("{name}.ogg"));
        let mp3 = Vars::tree().get(&format!("{name}.mp3"));
        if ogg.exists() {
            return Some(format!("{name}.ogg"));
        }
        if mp3.exists() {
            return Some(format!("{name}.mp3"));
        }

        Log::warn(&format!("Audio file not found: {name} (.mp3 or .ogg)"), &[]);
        None
    }
}
