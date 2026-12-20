// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/FilmGrainFilter.java

use arc_core::util::time::Time;

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct FilmGrainFilter {
    pub base: FxFilterBase,
    pub seed: f32,
}

impl FilmGrainFilter {
    pub fn new() -> Self {
        let mut f = FilmGrainFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/film-grain.frag")))),
            seed: 0.0,
        };
        f.rebind();
        f
    }

    pub fn set_seed(&mut self, seed: f32) {
        self.seed = seed;
        self.rebind();
    }
}

impl Default for FilmGrainFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for FilmGrainFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_seed", self.seed);
    }

    fn update(&mut self) {
        self.base.time = (self.base.time + Time::get().delta / 60.0) % 1.0;
        self.seed = self.base.time;
    }
}
