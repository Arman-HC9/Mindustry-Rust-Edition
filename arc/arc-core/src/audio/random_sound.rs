// port of: Arc-160.8/arc-core/src/arc/audio/RandomSound.java

//! A sound that plays one of several sounds at random. It never loads anything itself.
//!
//! Port notes: a `RandomSound` is a [`Sound`] with its `random` list set (`load(Fi)` does nothing and `play` delegates).

use std::sync::Arc;

use super::sound::Sound;

pub struct RandomSound;

impl RandomSound {
    /// `RandomSound(Sound... sounds)`
    #[allow(clippy::new_ret_no_self)]
    pub fn new(sounds: Vec<Arc<Sound>>) -> Sound {
        let s = Sound::new();
        *s.random.write().unwrap() = Some(sounds);
        s
    }

    /// `RandomSound()`
    pub fn empty() -> Sound {
        Self::new(Vec::new())
    }

    /// `sounds = value`
    pub fn set_sounds(sound: &Sound, sounds: Vec<Arc<Sound>>) {
        *sound.random.write().unwrap() = Some(sounds);
    }

    /// `sounds` (empty for a plain sound)
    pub fn sounds(sound: &Sound) -> Vec<Arc<Sound>> {
        sound.random.read().unwrap().clone().unwrap_or_default()
    }
}
