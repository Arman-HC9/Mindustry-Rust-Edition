// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/FisheyeDistortionFilter.java

//! Fisheye distortion filter
//! @author tsagrista

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase};

pub struct FisheyeDistortionFilter {
    pub base: FxFilterBase,
}

impl FisheyeDistortionFilter {
    pub fn new() -> Self {
        FisheyeDistortionFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/fisheye.frag")))),
        }
    }
}

impl Default for FisheyeDistortionFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for FisheyeDistortionFilter {
    crate::fx_base!();
}
