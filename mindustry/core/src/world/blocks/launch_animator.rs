// port of: Mindustry-160.8/core/src/mindustry/world/blocks/LaunchAnimator.java

// PORT-INCOMPLETE: landMusic (Musics.land: the music is registered with the audio backend).

/// `LaunchAnimator`
pub trait LaunchAnimator {
    /// `drawLaunch()`
    fn draw_launch(&self);

    /// `drawLaunchGlobalZ()`
    fn draw_launch_global_z(&self) {}

    /// `beginLaunch(boolean launching)`
    fn begin_launch(&self, launching: bool);

    /// `endLaunch()`
    fn end_launch(&self);

    /// `updateLaunch()`
    fn update_launch(&self);

    /// `launchDuration()`
    fn launch_duration(&self) -> f32;

    /// `zoomLaunch()`
    fn zoom_launch(&self) -> f32;
}
