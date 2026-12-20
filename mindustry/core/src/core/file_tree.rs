// port of: Mindustry-160.8/core/src/mindustry/core/FileTree.java

// PORT-INCOMPLETE: loadSound/loadMusic (they build `Sound`/`Music` objects loaded by the asset manager, with the audio
// backend); getAudioPath is ported.

//! Handles files in a modded context.

use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::log::Log;

use crate::vars::Vars;

pub struct FileTree {
    files: RefCell<ObjectMap<String, Fi>>,
}

impl Default for FileTree {
    fn default() -> Self {
        Self::new()
    }
}

impl FileTree {
    pub fn new() -> Self {
        Self { files: RefCell::new(ObjectMap::new()) }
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
