// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/RadialBlurFilter.java

use arc_core::util::align::Align;

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0};

pub struct RadialBlurFilter {
    pub base: FxFilterBase,
    pub passes: i32,
    pub strength: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub zoom: f32,
}

impl RadialBlurFilter {
    pub fn new(passes: i32) -> Self {
        let mut f = RadialBlurFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/radial-blur.vert"),
                &classpath("vfxshaders/radial-blur.frag"),
                &format!("#define PASSES {passes}"),
            ))),
            passes,
            strength: 0.2,
            origin_x: 0.5,
            origin_y: 0.5,
            zoom: 1.0,
        };
        f.rebind();
        f
    }

    pub fn get_origin_x(&self) -> f32 {
        self.origin_x
    }

    pub fn get_origin_y(&self) -> f32 {
        self.origin_y
    }

    /// Specify the zoom origin in `Align` bits.
    /// @see Align
    pub fn set_origin(&mut self, align: i32) {
        let origin_x = if (align & Align::left) != 0 {
            0.0
        } else if (align & Align::right) != 0 {
            1.0
        } else {
            0.5
        };

        let origin_y = if (align & Align::bottom) != 0 {
            0.0
        } else if (align & Align::top) != 0 {
            1.0
        } else {
            0.5
        };

        self.set_origin_xy(origin_x, origin_y);
    }

    /// Specify the zoom origin in normalized screen coordinates.
    /// @param originX horizontal origin [0..1].
    /// @param originY vertical origin [0..1].
    pub fn set_origin_xy(&mut self, origin_x: f32, origin_y: f32) {
        self.origin_x = origin_x;
        self.origin_y = origin_y;
    }
}

impl FxFilter for RadialBlurFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformf("u_blurDiv", self.strength / self.passes as f32);
        shader.set_uniformf("u_offsetX", self.origin_x);
        shader.set_uniformf("u_offsetY", self.origin_y);
        shader.set_uniformf("u_zoom", self.zoom);
    }
}
