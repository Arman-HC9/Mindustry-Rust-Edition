// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/LevelsFilter.java

//! Controls levels of brightness and contrast
//! @author tsagrista

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct LevelsFilter {
    pub base: FxFilterBase,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub hue: f32,
    pub gamma: f32,
}

impl LevelsFilter {
    pub fn new() -> Self {
        let mut f = LevelsFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/levels.frag")))),
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            hue: 1.0,
            gamma: 1.0,
        };
        f.rebind();
        f
    }
}

impl Default for LevelsFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for LevelsFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_brightness", self.brightness);
        shader.set_uniformf("u_contrast", self.contrast);
        shader.set_uniformf("u_saturation", self.saturation);
        shader.set_uniformf("u_hue", self.hue);
        shader.set_uniformf("u_gamma", self.gamma);
    }
}
