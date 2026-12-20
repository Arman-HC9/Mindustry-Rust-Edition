// port of: Mindustry-160.8/core/src/mindustry/audio/AmbientSource.java

use std::sync::Arc;

use arc_core::audio::sound::Sound;
use arc_core::math::geom::position::Position;

/// `AmbientSource`
pub trait AmbientSource: Position {
    /// `isValid()`
    fn is_valid(&self) -> bool;
    /// `shouldAmbientSound()`
    fn should_ambient_sound(&self) -> bool;
    /// `getAmbientVolume()`
    fn get_ambient_volume(&self) -> f32;
    /// `getAmbientSound()`
    fn get_ambient_sound(&self) -> Arc<Sound>;
}
