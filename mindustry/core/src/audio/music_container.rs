// port of: Mindustry-160.8/core/src/mindustry/audio/MusicContainer.java


use std::cell::{Cell, RefCell};
use std::sync::Arc;

use arc_core::audio::music::Music;

/// In serialization contexts, data assets may not be loaded yet. This provides a way to lazily get music from the asset manager on demand.
#[derive(Default)]
pub struct MusicContainer {
    pub name: String,
    cached: RefCell<Option<Arc<Music>>>,
    accessed: Cell<bool>,
}

impl MusicContainer {
    /// `MusicContainer(String name)`
    pub fn new(name: &str) -> MusicContainer {
        MusicContainer { name: name.to_string(), ..Default::default() }
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        self.name.clone()
    }
}
