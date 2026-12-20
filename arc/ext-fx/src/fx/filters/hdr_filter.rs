// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/HdrFilter.java

//! HDR filter.
//! @author Toni Sagrista

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct HdrFilter {
    pub base: FxFilterBase,
    pub exposure: f32,
    pub gamma: f32,
}

impl HdrFilter {
    pub fn new() -> Self {
        Self::new_params(3.0, 2.2)
    }

    /// `HdrFilter(float exposure, float gamma)` (does not rebind, like the Java constructor)
    pub fn new_params(exposure: f32, gamma: f32) -> Self {
        HdrFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/hdr.frag")))),
            exposure,
            gamma,
        }
    }
}

impl Default for HdrFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for HdrFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        // reimplement super to batch every parameter
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_exposure", self.exposure);
        shader.set_uniformf("u_gamma", self.gamma);
    }
}
