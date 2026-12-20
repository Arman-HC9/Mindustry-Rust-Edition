// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FloatFrameBuffer.java

//! This is a `FrameBuffer` variant backed by a float texture.

use std::rc::Rc;

use super::float_texture_data::FloatTextureData;
use super::frame_buffer::FrameBuffer;
use super::gl_frame_buffer::{FrameBufferTextureAttachmentSpec, GLFrameBufferBuilder, GLFrameBufferImpl};
use crate::application::ApplicationType;
use crate::core::Core;
use crate::graphics::gl20::{GL_FLOAT, GL_RGBA};
use crate::graphics::gl30::GL_RGBA32F;
use crate::graphics::gl_class::Gl;
use crate::graphics::texture::{Texture, TextureFilter, TextureWrap};

/// `FloatFrameBuffer.createTexture` (+ the inherited `disposeTexture`/`attachTexture`).
pub struct FloatFrameBufferImpl;

impl GLFrameBufferImpl<Rc<Texture>> for FloatFrameBufferImpl {
    fn create_texture(&self, builder: &GLFrameBufferBuilder, attachment_spec: &FrameBufferTextureAttachmentSpec) -> Rc<Texture> {
        let data = FloatTextureData::new(
            builder.width,
            builder.height,
            attachment_spec.internal_format,
            attachment_spec.format,
            attachment_spec.type_,
            attachment_spec.is_gpu_only,
        );
        let result = Rc::new(Texture::new_data(Box::new(data)));
        if Core::app_type().is_none_or(|t| t == ApplicationType::desktop) {
            result.set_filter_min_mag(TextureFilter::linear, TextureFilter::linear);
        } else {
            // no filtering for float textures in OpenGL ES
            result.set_filter_min_mag(TextureFilter::nearest, TextureFilter::nearest);
        }
        result.set_wrap_uv(TextureWrap::clampToEdge, TextureWrap::clampToEdge);
        result
    }

    fn dispose_texture(&self, color_texture: &Rc<Texture>) {
        color_texture.dispose();
    }

    fn attach_texture(&self, attachment: i32, texture: &Rc<Texture>) {
        Gl::framebuffer_texture2d(Gl::framebuffer, attachment, Gl::texture2d, texture.get_texture_object_handle(), 0);
    }
}

/// Constructors of float frame buffers (Java subclass of `FrameBuffer`; the result is a `FrameBuffer`).
pub struct FloatFrameBuffer;

impl FloatFrameBuffer {
    /// Creates a GLFrameBuffer from the specifications provided by bufferBuilder
    pub fn from_builder(buffer_builder: GLFrameBufferBuilder) -> FrameBuffer {
        FrameBuffer::from_builder(buffer_builder, Rc::new(FloatFrameBufferImpl), true)
    }

    /// Creates a new FrameBuffer with a float backing texture, having the given dimensions and potentially a depth buffer attached.
    /// @param width the width of the framebuffer in pixels
    /// @param height the height of the framebuffer in pixels
    /// @param hasDepth whether to attach a depth buffer
    /// @throws ArcRuntimeException in case the FrameBuffer could not be created
    #[allow(clippy::new_ret_no_self)]
    pub fn new(width: i32, height: i32, has_depth: bool) -> FrameBuffer {
        let mut buffer_builder = GLFrameBufferBuilder::new(width, height);
        buffer_builder.add_float_attachment(GL_RGBA32F, GL_RGBA, GL_FLOAT, false);
        if has_depth {
            buffer_builder.add_basic_depth_render_buffer();
        }
        Self::from_builder(buffer_builder)
    }
}
