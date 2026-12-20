// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/VignettingFilter.java

use std::rc::Rc;

use arc_core::graphics::texture::Texture;

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0, U_TEXTURE1};

pub struct VignettingFilter {
    pub base: FxFilterBase,
    lut_texture: Option<Rc<Texture>>,
    pub vignette_x: f32,
    pub vignette_y: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub intensity: f32,
    pub saturation: f32,
    pub saturation_mul: f32,
    pub saturation_enabled: bool,
    pub lut_enabled: bool,
    pub lut_intensity: f32,
    pub lut_index1: i32,
    pub lut_index2: i32,
    pub lut_step: f32,
    pub lut_step_offset: f32,
    pub lut_index_offset: f32,
}

impl VignettingFilter {
    pub fn new(control_saturation: bool) -> Self {
        let mut f = VignettingFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/screenspace.vert"),
                &classpath("vfxshaders/vignetting.frag"),
                if control_saturation { "#define CONTROL_SATURATION\n#define ENABLE_GRADIENT_MAPPING" } else { "#define ENABLE_GRADIENT_MAPPING" },
            ))),
            lut_texture: None,
            vignette_x: 0.8,
            vignette_y: 0.25,
            center_x: 0.5,
            center_y: 0.5,
            intensity: 1.0,
            saturation: 0.0,
            saturation_mul: 0.0,
            saturation_enabled: false,
            lut_enabled: false,
            lut_intensity: 1.0,
            lut_index1: -1,
            lut_index2: -1,
            lut_step: 0.0,
            lut_step_offset: 0.0,
            lut_index_offset: 0.0,
        };
        f.saturation_enabled = control_saturation;
        f.rebind();
        f
    }

    /// Sets the texture with which gradient mapping will be performed.
    pub fn set_lut(&mut self, texture: Option<Rc<Texture>>) {
        self.lut_texture = texture;
        self.lut_enabled = self.lut_texture.is_some();

        if let Some(texture) = &self.lut_texture {
            self.lut_step = 1.0 / texture.height() as f32;
            self.lut_step_offset = self.lut_step / 2.0; // center texel
        }
    }
}

impl FxFilter for VignettingFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);

        shader.set_uniformi("u_lutIndex1", self.lut_index1);
        shader.set_uniformi("u_lutIndex2", self.lut_index2);
        shader.set_uniformf("u_lutIndexOffset", self.lut_index_offset);

        shader.set_uniformi("u_texture1", U_TEXTURE1);
        shader.set_uniformf("u_lutIntensity", self.lut_intensity);
        shader.set_uniformf("u_lutStep", self.lut_step);
        shader.set_uniformf("u_lutStepOffset", self.lut_step_offset);

        if self.saturation_enabled {
            shader.set_uniformf("u_saturation", self.saturation);
            shader.set_uniformf("u_saturationMul", self.saturation_mul);
        }

        shader.set_uniformf("u_vignetteIntensity", self.intensity);
        shader.set_uniformf("u_vignetteX", self.vignette_x);
        shader.set_uniformf("u_vignetteY", self.vignette_y);
        shader.set_uniformf("u_centerX", self.center_x);
        shader.set_uniformf("u_centerY", self.center_y);
    }

    fn on_before_render(&mut self) {
        self.base.input_texture.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture is null")).bind_unit(U_TEXTURE0);
        if self.lut_enabled {
            self.lut_texture.as_ref().unwrap().bind_unit(U_TEXTURE1);
        }
    }
}
