// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/CombineFilter.java

use std::rc::Rc;

use arc_core::graphics::texture::Texture;

use crate::fx::fx_filter::{FrameBufferRef, FxFilter, FxFilterBase, U_TEXTURE0, U_TEXTURE1};

pub struct CombineFilter {
    pub base: FxFilterBase,
    pub src1int: f32,
    pub src1sat: f32,
    pub src2int: f32,
    pub src2sat: f32,
    pub input_texture2: Option<Rc<Texture>>,
}

impl CombineFilter {
    pub fn new() -> Self {
        let mut f = CombineFilter {
            base: FxFilterBase::new_named("screenspace", "combine"),
            src1int: 1.0,
            src1sat: 1.0,
            src2int: 1.0,
            src2sat: 1.0,
            input_texture2: None,
        };
        f.rebind();
        f
    }

    /// `setInput(FrameBuffer buffer1, FrameBuffer buffer2)`
    pub fn set_input_buffers(&mut self, buffer1: &FrameBufferRef, buffer2: &FrameBufferRef) -> &mut Self {
        self.base.input_texture = Some(buffer1.borrow().get_texture().clone());
        self.input_texture2 = Some(buffer2.borrow().get_texture().clone());
        self
    }

    /// `setInput(Texture texture1, Texture texture2)`
    pub fn set_input_textures(&mut self, texture1: Rc<Texture>, texture2: Rc<Texture>) -> &mut Self {
        self.base.input_texture = Some(texture1);
        self.input_texture2 = Some(texture2);
        self
    }
}

impl Default for CombineFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for CombineFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformi("u_texture1", U_TEXTURE1);
        shader.set_uniformf("u_src1Intensity", self.src1int);
        shader.set_uniformf("u_src2Intensity", self.src2int);
        shader.set_uniformf("u_src1Saturation", self.src1sat);
        shader.set_uniformf("u_src2Saturation", self.src2sat);
    }

    fn on_before_render(&mut self) {
        self.base.input_texture.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture is null")).bind_unit(U_TEXTURE0);
        self.input_texture2.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture2 is null")).bind_unit(U_TEXTURE1);
    }
}
