// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/BiasFilter.java

//! Bias filter.
//! @author Toni Sagrista
//!
//! Port note: the Java constructor reads the fragment shader from the classpath path `bias` (not
//! `vfxshaders/bias.frag`), kept as is.

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct BiasFilter {
    pub base: FxFilterBase,
    pub bias: f32,
}

impl BiasFilter {
    pub fn new() -> Self {
        let mut f = BiasFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("bias")))),
            bias: 0.0,
        };
        f.rebind();
        f
    }
}

impl Default for BiasFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for BiasFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_bias", self.bias);
    }
}
