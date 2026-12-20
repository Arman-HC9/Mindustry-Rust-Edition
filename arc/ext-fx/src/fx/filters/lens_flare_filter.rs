// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/LensFlareFilter.java

//! Lens flare effect.
//! @author Toni Sagrista

use arc_core::graphics::color::Color;
use arc_core::math::geom::vec2::Vec2;

use crate::fx::fx_filter::{classpath, compile_shader, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct LensFlareFilter {
    pub base: FxFilterBase,
    viewport: Vec2,
    pub light_position: Vec2,
    pub color: Color,
    pub intensity: f32,
}

impl LensFlareFilter {
    pub fn new() -> Self {
        let mut f = LensFlareFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/lensflare.frag")))),
            viewport: Vec2::default(),
            light_position: Vec2::new(0.5, 0.5),
            color: Color::rgbaf(1.0, 0.8, 0.2, 1.0),
            intensity: 5.0,
        };
        f.rebind();
        f
    }
}

impl Default for LensFlareFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for LensFlareFilter {
    crate::fx_base!();

    fn resize(&mut self, width: i32, height: i32) {
        self.viewport.set_xy(width as f32, height as f32);
        self.rebind();
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf_vec2("u_lightPosition", &self.light_position);
        shader.set_uniformf("u_intensity", self.intensity);
        shader.set_uniformf3("u_color", self.color.r, self.color.g, self.color.b);
        shader.set_uniformf_vec2("u_viewport", &self.viewport);
    }
}
