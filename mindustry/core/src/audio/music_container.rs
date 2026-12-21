// port of: Mindustry-160.8/core/src/mindustry/audio/MusicContainer.java

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use arc_core::audio::music::Music;
use mindustry_attrs::Reflect;

use crate::audio::sound_control::SoundControl;

/// In serialization contexts, data assets may not be loaded yet. This provides a way to lazily get music from the asset manager on demand.
#[derive(Clone, Default, Reflect)]
#[java(class = "mindustry.audio.MusicContainer")]
pub struct MusicContainer {
    pub name: String,

    #[java(skip)]
    cached: RefCell<Option<Arc<Music>>>,
    #[java(skip)]
    accessed: Cell<bool>,
}

impl MusicContainer {
    /// `MusicContainer(String name)`
    pub fn new(name: &str) -> MusicContainer {
        MusicContainer { name: name.to_string(), ..Default::default() }
    }

    /// `get()`
    pub fn get(&self) -> Option<Arc<Music>> {
        if !self.accessed.replace(true) {
            *self.cached.borrow_mut() = SoundControl::find_music(Some(&self.name));
        }
        self.cached.borrow().clone()
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        self.name.clone()
    }
}
