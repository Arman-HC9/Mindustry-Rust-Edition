// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FloatTextureData.java

//! A `TextureData` implementation which should be used to create float textures.

use crate::application::ApplicationType;
use crate::core::Core;
use crate::graphics::gl::gl_version::GlType;
use crate::graphics::gl20::*;
use crate::graphics::gl30::*;
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::{Format, Pixmap};
use crate::graphics::texture_data::TextureData;
use crate::rt::nio_typed::{Buffer, FloatBuffer};

pub struct FloatTextureData {
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    type_: i32,
    is_gpu_only: bool,
    is_prepared: bool,
    buffer: Option<FloatBuffer>,
}

impl FloatTextureData {
    pub fn new(w: i32, h: i32, internal_format: i32, format: i32, type_: i32, is_gpu_only: bool) -> Self {
        FloatTextureData { width: w, height: h, internal_format, format, type_, is_gpu_only, is_prepared: false, buffer: None }
    }

    pub fn get_buffer(&self) -> Option<&FloatBuffer> {
        self.buffer.as_ref()
    }

    pub fn type_(&self) -> i32 {
        self.type_
    }
}

impl TextureData for FloatTextureData {
    fn is_custom(&self) -> bool {
        true
    }

    fn is_prepared(&self) -> bool {
        self.is_prepared
    }

    fn prepare(&mut self) {
        if self.is_prepared {
            panic!("ArcRuntimeException: Already prepared");
        }
        if !self.is_gpu_only {
            let mut amount_of_floats = 4;
            if Core::graphics().get_gl_version().type_ == GlType::OpenGL {
                let f = self.internal_format;
                if f == GL_RGBA16F || f == GL_RGBA32F {
                    amount_of_floats = 4;
                }
                if f == GL_RGB16F || f == GL_RGB32F {
                    amount_of_floats = 3;
                }
                if f == GL_RG16F || f == GL_RG32F {
                    amount_of_floats = 2;
                }
                if f == GL_R16F || f == GL_R32F {
                    amount_of_floats = 1;
                }
            }
            // Buffers.newFloatBuffer: direct, native order
            self.buffer = Some(FloatBuffer::allocate(self.width * self.height * amount_of_floats));
        }
        self.is_prepared = true;
    }

    fn consume_custom_data(&mut self, target: i32) {
        if matches!(Core::app_type(), Some(ApplicationType::android | ApplicationType::iOS | ApplicationType::web)) {
            if !Core::graphics().supports_extension("OES_texture_float") {
                panic!("ArcRuntimeException: Extension OES_texture_float not supported!");
            }

            // GLES and WebGL defines texture format by 3rd and 8th argument,
            // so to get a float texture one needs to supply GL_RGBA and GL_FLOAT there.
            Gl::tex_image2d(target, 0, GL_RGBA, self.width, self.height, 0, GL_RGBA, GL_FLOAT, self.buffer.as_ref().map(|b| b as &dyn Buffer));
            return;
        }
        if !Core::graphics().is_gl30_available() {
            if !Core::graphics().supports_extension("GL_ARB_texture_float") {
                panic!("ArcRuntimeException: Extension GL_ARB_texture_float not supported!");
            }
        }
        // in desktop OpenGL the texture format is defined only by the third argument,
        // hence we need to use GL_RGBA32F there (this constant is unavailable in GLES/WebGL)
        Gl::tex_image2d(target, 0, self.internal_format, self.width, self.height, 0, self.format, GL_FLOAT, self.buffer.as_ref().map(|b| b as &dyn Buffer));
    }

    fn consume_pixmap(&mut self) -> Option<Pixmap> {
        panic!("ArcRuntimeException: This TextureData implementation does not return a Pixmap");
    }

    fn dispose_pixmap(&self) -> bool {
        panic!("ArcRuntimeException: This TextureData implementation does not return a Pixmap");
    }

    fn get_width(&self) -> i32 {
        self.width
    }

    fn get_height(&self) -> i32 {
        self.height
    }

    fn get_format(&self) -> Format {
        Format::rgba8888 // it's not true, but FloatTextureData.getFormat() isn't used anywhere
    }

    fn use_mip_maps(&self) -> bool {
        false
    }
}
