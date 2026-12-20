// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/ChromaticAberrationFilter.java

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct ChromaticAberrationFilter {
    pub base: FxFilterBase,
    pub max_distortion: f32,
}

impl ChromaticAberrationFilter {
    pub fn new(passes: i32) -> Self {
        let mut f = ChromaticAberrationFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/screenspace.vert"),
                &classpath("vfxshaders/chromatic-aberration.frag"),
                &format!("#define PASSES {passes}"),
            ))),
            max_distortion: 1.2,
        };
        f.rebind();
        f
    }
}

impl FxFilter for ChromaticAberrationFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_maxDistortion", self.max_distortion);
    }
}
