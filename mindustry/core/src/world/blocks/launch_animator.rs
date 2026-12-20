// port of: Mindustry-160.8/core/src/mindustry/world/blocks/LaunchAnimator.java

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

    /// `landMusic()`
    fn land_music(&self) -> Option<std::sync::Arc<arc_core::audio::music::Music>> {
        Some(crate::gen_::Musics::land())
    }

    /// `launchDuration()`
    fn launch_duration(&self) -> f32;

    /// `zoomLaunch()`
    fn zoom_launch(&self) -> f32;
}
