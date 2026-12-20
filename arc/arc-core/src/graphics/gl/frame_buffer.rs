// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FrameBuffer.java

//! Encapsulates OpenGL ES 2.0 frame buffer objects. This is a simple helper class which should cover most FBO uses. It will
//! automatically create a texture for the color attachment and a renderbuffer for the depth buffer. You can get a hold of the
//! texture by `getTexture()`. This class will only work with OpenGL ES 2.0.
//!
//! FrameBuffers are managed. In case of an OpenGL context loss, which only happens on Android when a user switches to another
//! application or receives an incoming call, the framebuffer will be automatically recreated.
//!
//! A FrameBuffer must be disposed if it is no longer needed
//! @author mzechner, realitix
//!
//! Port notes: `FloatFrameBuffer` (a subclass) is a `FrameBuffer` built with [`float_frame_buffer`](super::float_frame_buffer)'s
//! texture factory; its `create`/`resize` overrides are the `float` flag checks below. The buffer derefs to its
//! [`GLFrameBuffer`] base.

use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::gl_frame_buffer::{FrameBufferTexture, FrameBufferTextureAttachmentSpec, GLFrameBuffer, GLFrameBufferBuilder, GLFrameBufferImpl};
use super::gl_only_texture_data::GLOnlyTextureData;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::Format;
use crate::graphics::texture::{Texture, TextureFilter, TextureWrap};

impl FrameBufferTexture for Rc<Texture> {
    fn gl_target(&self) -> i32 {
        self.gl_target
    }
}

/// `FrameBuffer.createTexture`/`disposeTexture`/`attachTexture`.
pub struct TextureFrameBufferImpl;

impl GLFrameBufferImpl<Rc<Texture>> for TextureFrameBufferImpl {
    fn create_texture(&self, builder: &GLFrameBufferBuilder, attachment_spec: &FrameBufferTextureAttachmentSpec) -> Rc<Texture> {
        let data = GLOnlyTextureData::new(builder.width, builder.height, 0, attachment_spec.internal_format, attachment_spec.format, attachment_spec.type_);
        let result = Rc::new(Texture::new_data(Box::new(data)));
        result.set_filter_min_mag(TextureFilter::linear, TextureFilter::linear);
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

pub struct FrameBuffer {
    base: GLFrameBuffer<Rc<Texture>>,
    format: Format,
    /// a `FloatFrameBuffer`
    pub(crate) float: bool,
}

impl Deref for FrameBuffer {
    type Target = GLFrameBuffer<Rc<Texture>>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for FrameBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl Default for FrameBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameBuffer {
    /// Creates a GLFrameBuffer from the specifications provided by bufferBuilder
    pub fn from_builder(buffer_builder: GLFrameBufferBuilder, imp: Rc<dyn GLFrameBufferImpl<Rc<Texture>>>, float: bool) -> Self {
        FrameBuffer { base: GLFrameBuffer::new(buffer_builder, imp), format: Format::rgba8888, float }
    }

    /// Creates a new 2x2 buffer. Resize before use.
    pub fn new() -> Self {
        Self::new_size(2, 2)
    }

    /// `FrameBuffer(int width, int height)`
    pub fn new_size(width: i32, height: i32) -> Self {
        Self::new_full(Format::rgba8888, width, height, false, false)
    }

    /// `FrameBuffer(Pixmap.Format format, int width, int height)`
    pub fn new_format(format: Format, width: i32, height: i32) -> Self {
        Self::new_full(format, width, height, false, false)
    }

    /// `FrameBuffer(Pixmap.Format format, int width, int height, boolean hasDepth)`
    pub fn new_format_depth(format: Format, width: i32, height: i32, has_depth: bool) -> Self {
        Self::new_full(format, width, height, has_depth, false)
    }

    /// `FrameBuffer(int width, int height, boolean hasDepth)`
    pub fn new_depth(width: i32, height: i32, has_depth: bool) -> Self {
        Self::new_full(Format::rgba8888, width, height, has_depth, false)
    }

    /// Creates a new FrameBuffer having the given dimensions and potentially a depth and a stencil buffer attached.
    /// @param format the format of the color buffer; according to the OpenGL ES 2.0 spec, only RGB565, RGBA4444 and RGB5_A1 are
    /// color-renderable
    /// @param width the width of the framebuffer in pixels
    /// @param height the height of the framebuffer in pixels
    /// @param hasDepth whether to attach a depth buffer
    /// @throws ArcRuntimeException in case the FrameBuffer could not be created
    pub fn new_full(format: Format, width: i32, height: i32, has_depth: bool, has_stencil: bool) -> Self {
        let mut f = FrameBuffer { base: GLFrameBuffer::new_unbuilt(Rc::new(TextureFrameBufferImpl)), format, float: false };
        f.create(format, width, height, has_depth, has_stencil);
        f
    }

    fn create(&mut self, format: Format, width: i32, height: i32, has_depth: bool, has_stencil: bool) {
        if self.float {
            //does nothing
            return;
        }
        let width = width.max(2);
        let height = height.max(2);
        self.format = format;
        let mut frame_buffer_builder = GLFrameBufferBuilder::new(width, height);
        frame_buffer_builder.add_basic_color_texture_attachment(format);
        if has_depth {
            frame_buffer_builder.add_basic_depth_render_buffer();
        }
        if has_stencil {
            frame_buffer_builder.add_basic_stencil_render_buffer();
        }
        self.base.buffer_builder = frame_buffer_builder;

        self.base.build();
    }

    pub fn blit(&self, shader: &dyn crate::graphics::gl::shader::ShaderImpl) {
        Draw::blit_buffer(self, shader);
    }

    /// @return whether the buffer was resized.
    pub fn resize_check(&mut self, width: i32, height: i32) -> bool {
        let last_width = self.get_width();
        let last_height = self.get_height();
        self.resize(width, height);
        last_width != self.get_width() || last_height != self.get_height()
    }

    /// Note that this does nothing if the width and height are the same.
    pub fn resize(&mut self, width: i32, height: i32) {
        if self.float {
            panic!("IllegalArgumentException: resize() is currently unsupported here.");
        }
        //prevent incomplete attachment issues.
        let width = width.max(2);
        let height = height.max(2);

        //ignore pointless resizing
        if width == self.get_width() && height == self.get_height() {
            return;
        }

        let min = self.get_texture().get_min_filter();
        let mag = self.get_texture().get_mag_filter();
        let has_depth = self.depthbuffer_handle != 0;
        let has_stencil = self.stencilbuffer_handle != 0;
        self.base.dispose();

        let mut frame_buffer_builder = GLFrameBufferBuilder::new(width, height);
        frame_buffer_builder.add_basic_color_texture_attachment(self.format);
        if has_depth {
            frame_buffer_builder.add_basic_depth_render_buffer();
        }
        if has_stencil {
            frame_buffer_builder.add_basic_stencil_render_buffer();
        }
        self.base.reset_for_rebuild(frame_buffer_builder);
        self.base.build();
        self.get_texture().set_filter_min_mag(min, mag);
    }

    /// See `GLFrameBuffer#unbind()`
    pub fn unbind() {
        GLFrameBuffer::<Rc<Texture>>::unbind();
    }

    pub fn dispose(&mut self) {
        self.base.dispose();
    }
}
