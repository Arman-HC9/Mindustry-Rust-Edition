// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/FxaaFilter.java

//! Fast approximate anti-aliasing filter.
//! @author Toni Sagrista

use arc_core::math::geom::vec2::Vec2;

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct FxaaFilter {
    pub base: FxFilterBase,
    pub viewport_inverse: Vec2,
    pub fxaa_reduce_min: f32,
    pub fxaa_reduce_mul: f32,
    pub fxaa_span_max: f32,
}

impl FxaaFilter {
    pub fn new() -> Self {
        Self::new_params(1.0 / 128.0, 1.0 / 8.0, 8.0, true)
    }

    /// `FxaaFilter(float fxaaReduceMin, float fxaaReduceMul, float fxaaSpanMax, boolean supportAlpha)`
    pub fn new_params(fxaa_reduce_min: f32, fxaa_reduce_mul: f32, fxaa_span_max: f32, support_alpha: bool) -> Self {
        let mut f = FxaaFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/screenspace.vert"),
                &classpath("vfxshaders/fxaa.frag"),
                if support_alpha { "#define SUPPORT_ALPHA" } else { "" },
            ))),
            viewport_inverse: Vec2::default(),
            fxaa_reduce_min,
            fxaa_reduce_mul,
            fxaa_span_max,
        };
        f.rebind();
        f
    }
}

impl Default for FxaaFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for FxaaFilter {
    crate::fx_base!();

    fn resize(&mut self, width: i32, height: i32) {
        self.viewport_inverse.set_xy(1.0 / width as f32, 1.0 / height as f32);
        self.rebind();
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf_vec2("u_viewportInverse", &self.viewport_inverse);
        shader.set_uniformf("u_fxaaReduceMin", self.fxaa_reduce_min);
        shader.set_uniformf("u_fxaaReduceMul", self.fxaa_reduce_mul);
        shader.set_uniformf("u_fxaaSpanMax", self.fxaa_span_max);
    }
}
