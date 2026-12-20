// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/OldTvFilter.java

use arc_core::math::geom::vec2::Vec2;

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct OldTvFilter {
    pub base: FxFilterBase,
    resolution: Vec2,
}

impl OldTvFilter {
    pub fn new() -> Self {
        let mut f = OldTvFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/old-tv.frag")))),
            resolution: Vec2::default(),
        };
        f.rebind();
        f
    }
}

impl Default for OldTvFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for OldTvFilter {
    crate::fx_base!();

    fn resize(&mut self, width: i32, height: i32) {
        self.resolution.set_xy(width as f32, height as f32);
        self.rebind();
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf_vec2("u_resolution", &self.resolution);
        shader.set_uniformf("u_time", self.base.time);
    }
}
