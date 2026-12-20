// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/RadialDistortionFilter.java

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct RadialDistortionFilter {
    pub base: FxFilterBase,
    pub zoom: f32,
    pub distortion: f32,
}

impl RadialDistortionFilter {
    pub fn new() -> Self {
        let mut f = RadialDistortionFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/radial-distortion.frag")))),
            zoom: 1.0,
            distortion: 0.3,
        };
        f.rebind();
        f
    }
}

impl Default for RadialDistortionFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for RadialDistortionFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("distortion", self.distortion);
        shader.set_uniformf("zoom", self.zoom);
    }
}
