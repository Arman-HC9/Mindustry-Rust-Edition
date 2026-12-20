// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/MixFilter.java

use std::rc::Rc;

use arc_core::graphics::texture::Texture;

use crate::fx::fx_filter::{classpath, compile_shader, FrameBufferRef, FxFilter, FxFilterBase, U_TEXTURE0, U_TEXTURE1};

pub struct MixFilter {
    pub base: FxFilterBase,
    input_texture2: Option<Rc<Texture>>,
    pub mix: f32,
}

impl MixFilter {
    pub fn new() -> Self {
        let mut f = MixFilter {
            base: FxFilterBase::new(Some(compile_shader(&classpath("vfxshaders/screenspace.vert"), &classpath("vfxshaders/mix.frag")))),
            input_texture2: None,
            mix: 0.5,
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

impl Default for MixFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for MixFilter {
    crate::fx_base!();

    fn set_input(&mut self, _input: &FrameBufferRef) {
        panic!("UnsupportedOperationException: Use #setInput(FboWrapper, FboWrapper)}} instead.");
    }

    fn set_input_texture(&mut self, _input: Rc<Texture>) {
        panic!("UnsupportedOperationException: Use #setInput(Texture, Texture)}} instead.");
    }

    fn resize(&mut self, _width: i32, _height: i32) {}

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        shader.set_uniformi("u_texture1", U_TEXTURE1);
        shader.set_uniformf("u_mix", self.mix);
    }

    fn on_before_render(&mut self) {
        self.base.input_texture.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture is null")).bind_unit(U_TEXTURE0);
        self.input_texture2.as_ref().unwrap_or_else(|| panic!("NullPointerException: inputTexture2 is null")).bind_unit(U_TEXTURE1);
    }
}
