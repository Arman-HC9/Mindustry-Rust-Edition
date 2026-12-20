// port of: Arc-160.8/arc-core/src/arc/graphics/gl/FrameBufferCubemap.java

//! Encapsulates OpenGL ES 2.0 frame buffer objects. This is a simple helper class which should cover most FBO uses. It will
//! automatically create a cubemap for the color attachment and a renderbuffer for the depth buffer. You can get a hold of the
//! cubemap by `getColorBufferTexture()`. This class will only work with OpenGL ES 2.0.
//!
//! FrameBuffers are managed. In case of an OpenGL context loss, which only happens on Android when a user switches to another
//! application or receives an incoming call, the framebuffer will be automatically recreated.
//!
//! A FrameBuffer must be disposed if it is no longer needed
//!
//! Typical use:
//! ```text
//! FrameBufferCubemap frameBuffer = new FrameBufferCubemap(Format.RGBA8888, fSize, fSize, true);
//! frameBuffer.begin();
//! while( frameBuffer.nextSide() ) {
//!   frameBuffer.getSide().getUp(camera.up);
//!   frameBuffer.getSide().getDirection(camera.direction);
//!   camera.update();
//!
//!   Gdx.gl.glClearColor(0, 0, 0, 1);
//!   Gdx.gl.glClear(GL20.GL_COLOR_BUFFER_BIT | GL20.GL_DEPTH_BUFFER_BIT);
//!   modelBatch.begin(camera);
//!   modelBatch.render(renderableProviders);
//!   modelBatch.end();
//! }
//! frameBuffer.end();
//! Cubemap cubemap = frameBuffer.getColorBufferCubemap();
//! ```
//! @author realitix

use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use super::gl_frame_buffer::{FrameBufferTexture, FrameBufferTextureAttachmentSpec, GLFrameBuffer, GLFrameBufferBuilder, GLFrameBufferImpl};
use super::gl_only_texture_data::GLOnlyTextureData;
use crate::graphics::cubemap::{Cubemap, CubemapSide};
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::Format;
use crate::graphics::texture::{TextureFilter, TextureWrap};
use crate::graphics::texture_data::TextureData;

impl FrameBufferTexture for Rc<Cubemap> {
    fn gl_target(&self) -> i32 {
        self.gl_target
    }
}

/// `FrameBufferCubemap.createTexture`/`disposeTexture`/`attachTexture`.
pub struct CubemapFrameBufferImpl;

impl GLFrameBufferImpl<Rc<Cubemap>> for CubemapFrameBufferImpl {
    fn create_texture(&self, builder: &GLFrameBufferBuilder, attachment_spec: &FrameBufferTextureAttachmentSpec) -> Rc<Cubemap> {
        // (Java passes the same data object for the six sides: six equal instances here)
        let data = || {
            Some(Box::new(GLOnlyTextureData::new(
                builder.width,
                builder.height,
                0,
                attachment_spec.internal_format,
                attachment_spec.format,
                attachment_spec.type_,
            )) as Box<dyn TextureData>)
        };
        let result = Rc::new(Cubemap::new_data(data(), data(), data(), data(), data(), data()));
        result.set_filter_min_mag(TextureFilter::linear, TextureFilter::linear);
        result.set_wrap_uv(TextureWrap::clampToEdge, TextureWrap::clampToEdge);
        result
    }

    fn dispose_texture(&self, color_texture: &Rc<Cubemap>) {
        color_texture.dispose();
    }

    fn attach_texture(&self, attachment: i32, texture: &Rc<Cubemap>) {
        let gl_handle = texture.get_texture_object_handle();
        for side in CubemapSide::all() {
            Gl::framebuffer_texture2d(Gl::framebuffer, attachment, side.gl_enum(), gl_handle, 0);
        }
    }
}

pub struct FrameBufferCubemap {
    base: GLFrameBuffer<Rc<Cubemap>>,
}

impl Deref for FrameBufferCubemap {
    type Target = GLFrameBuffer<Rc<Cubemap>>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for FrameBufferCubemap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl FrameBufferCubemap {
    /// Creates a GLFrameBuffer from the specifications provided by bufferBuilder
    pub fn from_builder(buffer_builder: GLFrameBufferBuilder) -> Self {
        FrameBufferCubemap { base: GLFrameBuffer::new(buffer_builder, Rc::new(CubemapFrameBufferImpl)) }
    }

    /// Creates a new FrameBuffer having the given dimensions and potentially a depth buffer attached.
    pub fn new(format: Format, width: i32, height: i32, has_depth: bool) -> Self {
        Self::new_stencil(format, width, height, has_depth, false)
    }

    /// Creates a new FrameBuffer having the given dimensions and potentially a depth and a stencil buffer attached.
    /// @param format the format of the color buffer; according to the OpenGL ES 2.0 spec, only RGB565, RGBA4444 and RGB5_A1 are
    /// color-renderable
    /// @param width the width of the cubemap in pixels
    /// @param height the height of the cubemap in pixels
    /// @param hasDepth whether to attach a depth buffer
    /// @param hasStencil whether to attach a stencil buffer
    /// @throws ArcRuntimeException in case the FrameBuffer could not be created
    pub fn new_stencil(format: Format, width: i32, height: i32, has_depth: bool, has_stencil: bool) -> Self {
        let mut frame_buffer_builder = GLFrameBufferBuilder::new(width, height);
        frame_buffer_builder.add_basic_color_texture_attachment(format);
        if has_depth {
            frame_buffer_builder.add_basic_depth_render_buffer();
        }
        if has_stencil {
            frame_buffer_builder.add_basic_stencil_render_buffer();
        }
        Self::from_builder(frame_buffer_builder)
    }

    pub fn each_side(&self, mut cons: impl FnMut(CubemapSide)) {
        for &side in CubemapSide::all() {
            cons(side);
        }
    }

    pub fn bind_side(&self, side: CubemapSide) {
        Gl::framebuffer_texture2d(Gl::framebuffer, Gl::colorAttachment0, side.gl_enum(), self.get_texture().get_texture_object_handle(), 0);
    }

    pub fn dispose(&mut self) {
        self.base.dispose();
    }
}
