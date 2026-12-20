// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/NfaaFilter.java

//! Normal filtered anti-aliasing filter.
//! @author Toni Sagrista

use arc_core::math::geom::vec2::Vec2;

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct NfaaFilter {
    pub base: FxFilterBase,
    viewport_inverse: Vec2,
}

impl NfaaFilter {
    pub fn new() -> Self {
        Self::new_alpha(false)
    }

    /// `NfaaFilter(boolean supportAlpha)`
    pub fn new_alpha(support_alpha: bool) -> Self {
        NfaaFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/screenspace.vert"),
                &classpath("vfxshaders/nfaa.frag"),
                if support_alpha { "#define SUPPORT_ALPHA" } else { "" },
            ))),
            viewport_inverse: Vec2::default(),
        }
    }
}

impl Default for NfaaFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for NfaaFilter {
    crate::fx_base!();

    fn resize(&mut self, width: i32, height: i32) {
        self.viewport_inverse.set_xy(1.0 / width as f32, 1.0 / height as f32);
        self.rebind();
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf_vec2("u_viewportInverse", &self.viewport_inverse);
    }
}
