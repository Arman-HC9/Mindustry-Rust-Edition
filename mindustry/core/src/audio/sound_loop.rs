// port of: Mindustry-160.8/core/src/mindustry/audio/SoundLoop.java

use std::sync::Arc;

use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

const FADE_SPEED: f32 = 0.05;

/// A simple class for playing a looping sound at a position.
pub struct SoundLoop {
    sound: Arc<Sound>,
    id: i32,
    volume: f32,
    base_volume: f32,
}

impl SoundLoop {
    /// `SoundLoop(Sound sound, float baseVolume)`
    pub fn new(sound: Arc<Sound>, base_volume: f32) -> SoundLoop {
        SoundLoop { sound, id: -1, volume: 0.0, base_volume }
    }

    /// `update(float x, float y, boolean play)`
    pub fn update(&mut self, x: f32, y: f32, play: bool) {
        self.update_scl(x, y, play, 1.0);
    }

    /// `update(float x, float y, boolean play, float volumeScl)`
    pub fn update_scl(&mut self, x: f32, y: f32, play: bool, volume_scl: f32) {
        if self.base_volume <= 0.0 {
            return;
        }

        if self.id < 0 {
            if play {
                self.id = self.sound.loop_pan(self.sound.calc_volume(x, y) * self.volume * self.base_volume * volume_scl, 1.0, self.sound.calc_pan(x, y));
            }
        } else {
            // fade the sound in or out
            if play {
                self.volume = Mathf::clamp01(self.volume + FADE_SPEED * Time::get().delta);
            } else {
                self.volume = Mathf::clamp01(self.volume - FADE_SPEED * Time::get().delta);
                if self.volume <= 0.001 {
                    Core::audio().stop_id(self.id);
                    self.id = -1;
                    return;
                }
            }

            Core::audio().set(self.id, self.sound.calc_pan(x, y), self.sound.calc_volume(x, y) * self.volume * self.base_volume * volume_scl);
        }
    }

    /// `stop()`
    pub fn stop(&mut self) {
        if self.id != -1 {
            Core::audio().stop_id(self.id);
            self.id = -1;
            self.volume = 0.0;
        }
    }
}
