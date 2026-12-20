// port of: Arc-160.8/arc-core/src/arc/graphics/gl/GLFrameBuffer.java

//! Encapsulates OpenGL ES 2.0 frame buffer objects. This is a simple helper class which should cover most FBO uses. It will
//! automatically create a gltexture for the color attachment and a renderbuffer for the depth buffer. You can get a hold of the
//! gltexture by `getTexture()`. This class will only work with OpenGL ES 2.0.
//!
//! FrameBuffers are managed. In case of an OpenGL context loss, which only happens on Android when a user switches to another
//! application or receives an incoming call, the framebuffer will be automatically recreated.
//!
//! A FrameBuffer must be disposed if it is no longer needed
//! @author mzechner, realitix
//!
//! Port notes: the abstract `createTexture`/`disposeTexture`/`attachTexture` of the subclasses are a [`GLFrameBufferImpl`]
//! held by the frame buffer. The static `currentBoundFramebuffer` and each buffer's `lastBoundFramebuffer` are buffer ids;
//! a thread-local registry maps live ids to their handle and size (what `bind()`/`setFrameBufferViewport()` read).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::application::ApplicationType;
use crate::core::Core;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::gl20::*;
use crate::graphics::gl30::{GL_DEPTH24_STENCIL8, GL_DEPTH_STENCIL_ATTACHMENT};
use crate::graphics::gl_class::Gl;
use crate::graphics::pixmap::Format;
use crate::rt::nio::{ByteBuffer, ByteOrder};
use crate::struct_::seq::Seq;
use crate::util::buffers::Buffers;

pub const GL_DEPTH24_STENCIL8_OES: i32 = 0x88F0;

thread_local! {
    /// the currently bound framebuffer; null for the default one.
    static CURRENT_BOUND: Cell<Option<u64>> = const { Cell::new(None) };
    /// the default framebuffer handle, a.k.a screen.
    static DEFAULT_HANDLE: Cell<i32> = const { Cell::new(0) };
    /// # of nested buffers right now
    static BUFFER_NESTING: Cell<i32> = const { Cell::new(0) };
    /// true if we have polled for the default handle already.
    static DEFAULT_HANDLE_INITIALIZED: Cell<bool> = const { Cell::new(false) };
    /// live frame buffers: id → (handle, width, height)
    static REGISTRY: RefCell<HashMap<u64, (i32, i32, i32)>> = RefCell::new(HashMap::new());
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Default)]
pub struct FrameBufferTextureAttachmentSpec {
    pub internal_format: i32,
    pub format: i32,
    pub type_: i32,
    pub is_float: bool,
    pub is_gpu_only: bool,
    pub is_depth: bool,
    pub is_stencil: bool,
}

impl FrameBufferTextureAttachmentSpec {
    pub fn new(internalformat: i32, format: i32, type_: i32) -> Self {
        FrameBufferTextureAttachmentSpec { internal_format: internalformat, format, type_, ..Default::default() }
    }

    pub fn is_color_texture(&self) -> bool {
        !self.is_depth && !self.is_stencil
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FrameBufferRenderBufferAttachmentSpec {
    pub internal_format: i32,
}

/// `GLFrameBufferBuilder` (the subclass builders only differ by the buffer type they build).
#[derive(Clone, Debug, Default)]
pub struct GLFrameBufferBuilder {
    pub width: i32,
    pub height: i32,
    pub texture_attachment_specs: Seq<FrameBufferTextureAttachmentSpec>,
    pub stencil_render_buffer_spec: Option<FrameBufferRenderBufferAttachmentSpec>,
    pub depth_render_buffer_spec: Option<FrameBufferRenderBufferAttachmentSpec>,
    pub packed_stencil_depth_render_buffer_spec: Option<FrameBufferRenderBufferAttachmentSpec>,
    pub has_stencil_render_buffer: bool,
    pub has_depth_render_buffer: bool,
    pub has_packed_stencil_depth_render_buffer: bool,
}

impl GLFrameBufferBuilder {
    pub fn new(width: i32, height: i32) -> Self {
        GLFrameBufferBuilder { width, height, ..Default::default() }
    }

    pub fn add_color_texture_attachment(&mut self, internal_format: i32, format: i32, type_: i32) -> &mut Self {
        self.texture_attachment_specs.add(FrameBufferTextureAttachmentSpec::new(internal_format, format, type_));
        self
    }

    pub fn add_basic_color_texture_attachment(&mut self, format: Format) -> &mut Self {
        let gl_format = format.gl_format();
        let gl_type = format.gl_type();
        self.add_color_texture_attachment(gl_format, gl_format, gl_type)
    }

    pub fn add_float_attachment(&mut self, internal_format: i32, format: i32, type_: i32, gpu_only: bool) -> &mut Self {
        let mut spec = FrameBufferTextureAttachmentSpec::new(internal_format, format, type_);
        spec.is_float = true;
        spec.is_gpu_only = gpu_only;
        self.texture_attachment_specs.add(spec);
        self
    }

    pub fn add_depth_texture_attachment(&mut self, internal_format: i32, type_: i32) -> &mut Self {
        let mut spec = FrameBufferTextureAttachmentSpec::new(internal_format, GL_DEPTH_COMPONENT, type_);
        spec.is_depth = true;
        self.texture_attachment_specs.add(spec);
        self
    }

    pub fn add_stencil_texture_attachment(&mut self, internal_format: i32, type_: i32) -> &mut Self {
        let mut spec = FrameBufferTextureAttachmentSpec::new(internal_format, GL_STENCIL_ATTACHMENT, type_);
        spec.is_stencil = true;
        self.texture_attachment_specs.add(spec);
        self
    }

    pub fn add_depth_render_buffer(&mut self, internal_format: i32) -> &mut Self {
        self.depth_render_buffer_spec = Some(FrameBufferRenderBufferAttachmentSpec { internal_format });
        self.has_depth_render_buffer = true;
        self
    }

    pub fn add_stencil_render_buffer(&mut self, internal_format: i32) -> &mut Self {
        self.stencil_render_buffer_spec = Some(FrameBufferRenderBufferAttachmentSpec { internal_format });
        self.has_stencil_render_buffer = true;
        self
    }

    pub fn add_stencil_depth_packed_render_buffer(&mut self, internal_format: i32) -> &mut Self {
        self.packed_stencil_depth_render_buffer_spec = Some(FrameBufferRenderBufferAttachmentSpec { internal_format });
        self.has_packed_stencil_depth_render_buffer = true;
        self
    }

    pub fn add_basic_depth_render_buffer(&mut self) -> &mut Self {
        self.add_depth_render_buffer(GL_DEPTH_COMPONENT16)
    }

    pub fn add_basic_stencil_render_buffer(&mut self) -> &mut Self {
        self.add_stencil_render_buffer(GL_STENCIL_INDEX8)
    }

    pub fn add_basic_stencil_depth_packed_render_buffer(&mut self) -> &mut Self {
        self.add_stencil_depth_packed_render_buffer(GL_DEPTH24_STENCIL8)
    }
}

/// A texture type that can be attached to a frame buffer (`T extends GLTexture`).
pub trait FrameBufferTexture: Clone {
    fn gl_target(&self) -> i32;
}

/// The abstract methods of `GLFrameBuffer<T>`, implemented by each kind of frame buffer.
pub trait GLFrameBufferImpl<T> {
    /// Override this method in a derived class to set up the backing texture as you like.
    fn create_texture(&self, builder: &GLFrameBufferBuilder, attachment_spec: &FrameBufferTextureAttachmentSpec) -> T;

    /// Override this method in a derived class to dispose the backing texture as you like.
    fn dispose_texture(&self, color_texture: &T);

    /// Override this method in a derived class to attach the backing texture to the GL framebuffer object.
    fn attach_texture(&self, attachment: i32, texture: &T);
}

pub struct GLFrameBuffer<T: FrameBufferTexture> {
    id: u64,
    /// the color buffer texture
    pub texture_attachments: Seq<T>,
    /// the framebuffer that was bound before this one began (null to indicate that nothing was bound)
    last_bound_framebuffer: Option<u64>,
    /// the framebuffer handle
    pub framebuffer_handle: i32,
    /// the depthbuffer render object handle
    pub depthbuffer_handle: i32,
    /// the stencilbuffer render object handle
    pub stencilbuffer_handle: i32,
    /// the depth stencil packed render buffer object handle
    pub depth_stencil_packed_buffer_handle: i32,
    /// if has depth stencil packed buffer
    pub has_depth_stencil_packed_buffer: bool,
    /// if multiple texture attachments are present
    pub is_mrt: bool,
    pub buffer_builder: GLFrameBufferBuilder,
    imp: Rc<dyn GLFrameBufferImpl<T>>,
}

impl<T: FrameBufferTexture> GLFrameBuffer<T> {
    /// An unbuilt frame buffer (Java: the no-arg constructor; `build()` comes later).
    pub fn new_unbuilt(imp: Rc<dyn GLFrameBufferImpl<T>>) -> Self {
        GLFrameBuffer {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            texture_attachments: Seq::new(),
            last_bound_framebuffer: None,
            framebuffer_handle: 0,
            depthbuffer_handle: 0,
            stencilbuffer_handle: 0,
            depth_stencil_packed_buffer_handle: 0,
            has_depth_stencil_packed_buffer: false,
            is_mrt: false,
            buffer_builder: GLFrameBufferBuilder::default(),
            imp,
        }
    }

    /// Creates a GLFrameBuffer from the specifications provided by bufferBuilder
    pub fn new(buffer_builder: GLFrameBufferBuilder, imp: Rc<dyn GLFrameBufferImpl<T>>) -> Self {
        let mut f = Self::new_unbuilt(imp);
        f.buffer_builder = buffer_builder;
        f.build();
        f
    }

    /// @return number of nested buffers right now
    pub fn get_buffer_nesting() -> i32 {
        BUFFER_NESTING.with(|b| b.get())
    }

    /// Unbinds the framebuffer, all drawing will be performed to the normal framebuffer from here on.
    pub fn unbind() {
        Gl::bind_framebuffer(Gl::framebuffer, DEFAULT_HANDLE.with(|d| d.get()));
    }

    /// Convenience method to return the first Texture attachment present in the fbo
    pub fn get_texture(&self) -> &T {
        self.texture_attachments.first()
    }

    /// Return the Texture attachments attached to the fbo
    pub fn get_texture_attachments(&self) -> &Seq<T> {
        &self.texture_attachments
    }

    fn register(&self) {
        REGISTRY.with(|r| r.borrow_mut().insert(self.id, (self.framebuffer_handle, self.buffer_builder.width, self.buffer_builder.height)));
    }

    fn handle_of(id: u64) -> i32 {
        REGISTRY.with(|r| r.borrow().get(&id).map_or(0, |e| e.0))
    }

    pub fn build(&mut self) {
        self.check_valid_builder();

        // iOS uses a different framebuffer handle! (not necessarily 0)
        if !DEFAULT_HANDLE_INITIALIZED.with(|d| d.get()) {
            DEFAULT_HANDLE_INITIALIZED.with(|d| d.set(true));
            if Core::app_type() == Some(ApplicationType::iOS) {
                let mut bb = ByteBuffer::allocate_direct(16 * 32 / 8);
                bb.set_order(ByteOrder::native_order());
                let intbuf = bb.as_int_buffer();
                Gl::get_integerv(Gl::framebufferBinding, &intbuf);
                DEFAULT_HANDLE.with(|d| d.set(intbuf.get_at(0)));
            } else {
                DEFAULT_HANDLE.with(|d| d.set(0));
            }
        }

        let last_handle = match CURRENT_BOUND.with(|c| c.get()) {
            None => DEFAULT_HANDLE.with(|d| d.get()),
            Some(id) => Self::handle_of(id),
        };

        self.framebuffer_handle = Gl::gen_framebuffer();
        Gl::bind_framebuffer(Gl::framebuffer, self.framebuffer_handle);

        let width = self.buffer_builder.width;
        let height = self.buffer_builder.height;

        if self.buffer_builder.has_depth_render_buffer {
            self.depthbuffer_handle = Gl::gen_renderbuffer();
            Gl::bind_renderbuffer(Gl::renderbuffer, self.depthbuffer_handle);
            Gl::renderbuffer_storage(Gl::renderbuffer, self.buffer_builder.depth_render_buffer_spec.unwrap().internal_format, width, height);
        }

        if self.buffer_builder.has_stencil_render_buffer {
            self.stencilbuffer_handle = Gl::gen_renderbuffer();
            Gl::bind_renderbuffer(Gl::renderbuffer, self.stencilbuffer_handle);
            Gl::renderbuffer_storage(Gl::renderbuffer, self.buffer_builder.stencil_render_buffer_spec.unwrap().internal_format, width, height);
        }

        if self.buffer_builder.has_packed_stencil_depth_render_buffer {
            self.depth_stencil_packed_buffer_handle = Gl::gen_renderbuffer();
            Gl::bind_renderbuffer(Gl::renderbuffer, self.depth_stencil_packed_buffer_handle);
            Gl::renderbuffer_storage(
                Gl::renderbuffer,
                self.buffer_builder.packed_stencil_depth_render_buffer_spec.unwrap().internal_format,
                width,
                height,
            );
        }

        self.is_mrt = self.buffer_builder.texture_attachment_specs.size() > 1;
        let mut color_texture_counter = 0;
        if self.is_mrt {
            let specs: Vec<FrameBufferTextureAttachmentSpec> = self.buffer_builder.texture_attachment_specs.items.clone();
            for attachment_spec in &specs {
                let texture = self.imp.create_texture(&self.buffer_builder, attachment_spec);
                self.texture_attachments.add(texture.clone());
                if attachment_spec.is_color_texture() {
                    self.imp.attach_texture(Gl::colorAttachment0 + color_texture_counter, &texture);
                    color_texture_counter += 1;
                } else if attachment_spec.is_depth {
                    self.imp.attach_texture(Gl::depthAttachment, &texture);
                } else if attachment_spec.is_stencil {
                    self.imp.attach_texture(Gl::stencilAttachment, &texture);
                }
            }
        } else {
            let spec = *self.buffer_builder.texture_attachment_specs.first();
            let texture = self.imp.create_texture(&self.buffer_builder, &spec);
            self.texture_attachments.add(texture.clone());
            self.imp.attach_texture(Gl::colorAttachment0, &texture);
        }

        if self.is_mrt {
            let mut buffer = Buffers::new_int_buffer(color_texture_counter);
            for i in 0..color_texture_counter {
                buffer.put(GL_COLOR_ATTACHMENT0 + i);
            }
            buffer.set_position(0);
            Core::gl30().unwrap_or_else(|| panic!("NullPointerException: Core.gl30 is null")).gl_draw_buffers(color_texture_counter, &buffer);
        }

        if self.buffer_builder.has_depth_render_buffer {
            Gl::framebuffer_renderbuffer(Gl::framebuffer, GL_DEPTH_ATTACHMENT, Gl::renderbuffer, self.depthbuffer_handle);
        }

        if self.buffer_builder.has_stencil_render_buffer {
            Gl::framebuffer_renderbuffer(Gl::framebuffer, GL_STENCIL_ATTACHMENT, Gl::renderbuffer, self.stencilbuffer_handle);
        }

        if self.buffer_builder.has_packed_stencil_depth_render_buffer {
            Gl::framebuffer_renderbuffer(Gl::framebuffer, GL_DEPTH_STENCIL_ATTACHMENT, Gl::renderbuffer, self.depth_stencil_packed_buffer_handle);
        }

        Gl::bind_renderbuffer(Gl::renderbuffer, 0);
        for texture in self.texture_attachments.iter() {
            Gl::bind_texture(texture.gl_target(), 0);
        }

        let mut result = Gl::check_framebuffer_status(Gl::framebuffer);

        if result == Gl::framebufferUnsupported
            && self.buffer_builder.has_depth_render_buffer
            && self.buffer_builder.has_stencil_render_buffer
            && (Core::graphics().supports_extension("GL_OES_packed_depth_stencil") || Core::graphics().supports_extension("GL_EXT_packed_depth_stencil"))
        {
            if self.buffer_builder.has_depth_render_buffer {
                Gl::delete_renderbuffer(self.depthbuffer_handle);
                self.depthbuffer_handle = 0;
            }
            if self.buffer_builder.has_stencil_render_buffer {
                Gl::delete_renderbuffer(self.stencilbuffer_handle);
                self.stencilbuffer_handle = 0;
            }
            if self.buffer_builder.has_packed_stencil_depth_render_buffer {
                Gl::delete_renderbuffer(self.depth_stencil_packed_buffer_handle);
                self.depth_stencil_packed_buffer_handle = 0;
            }

            self.depth_stencil_packed_buffer_handle = Gl::gen_renderbuffer();
            self.has_depth_stencil_packed_buffer = true;
            Gl::bind_renderbuffer(Gl::renderbuffer, self.depth_stencil_packed_buffer_handle);
            Gl::renderbuffer_storage(Gl::renderbuffer, GL_DEPTH24_STENCIL8_OES, width, height);
            Gl::bind_renderbuffer(Gl::renderbuffer, 0);

            Gl::framebuffer_renderbuffer(Gl::framebuffer, GL_DEPTH_ATTACHMENT, Gl::renderbuffer, self.depth_stencil_packed_buffer_handle);
            Gl::framebuffer_renderbuffer(Gl::framebuffer, GL_STENCIL_ATTACHMENT, Gl::renderbuffer, self.depth_stencil_packed_buffer_handle);
            result = Gl::check_framebuffer_status(Gl::framebuffer);
        }

        Gl::bind_framebuffer(Gl::framebuffer, last_handle);

        if result != Gl::framebufferComplete {
            for texture in self.texture_attachments.iter() {
                self.imp.dispose_texture(texture);
            }

            if self.has_depth_stencil_packed_buffer {
                Gl::delete_buffer(self.depth_stencil_packed_buffer_handle);
            } else {
                if self.buffer_builder.has_depth_render_buffer {
                    Gl::delete_renderbuffer(self.depthbuffer_handle);
                }
                if self.buffer_builder.has_stencil_render_buffer {
                    Gl::delete_renderbuffer(self.stencilbuffer_handle);
                }
            }

            Gl::delete_framebuffer(self.framebuffer_handle);

            if result == Gl::framebufferIncompleteAttachment {
                panic!("IllegalStateException: Frame buffer couldn't be constructed: incomplete attachment ({width}x{height})");
            }
            if result == Gl::framebufferIncompleteDimensions {
                panic!("IllegalStateException: Frame buffer couldn't be constructed: incomplete dimensions");
            }
            if result == Gl::framebufferIncompleteMissingAttachment {
                panic!("IllegalStateException: Frame buffer couldn't be constructed: missing attachment");
            }
            if result == Gl::framebufferUnsupported {
                panic!("IllegalStateException: Frame buffer couldn't be constructed: unsupported combination of formats");
            }
            panic!("IllegalStateException: Frame buffer couldn't be constructed: unknown error {result}");
        }
        self.register();
    }

    fn check_valid_builder(&self) {
        let running_gl30 = Core::graphics().is_gl30_available();

        if !running_gl30 {
            if self.buffer_builder.has_packed_stencil_depth_render_buffer {
                panic!("ArcRuntimeException: Packed Stencil/Render render buffers are not available on GLES 2.0");
            }
            if self.buffer_builder.texture_attachment_specs.size() > 1 {
                panic!("ArcRuntimeException: Multiple render targets not available on GLES 2.0");
            }
            for spec in self.buffer_builder.texture_attachment_specs.iter() {
                if spec.is_depth {
                    panic!("ArcRuntimeException: Depth texture FrameBuffer Attachment not available on GLES 2.0");
                }
                if spec.is_stencil {
                    panic!("ArcRuntimeException: Stencil texture FrameBuffer Attachment not available on GLES 2.0");
                }
                if spec.is_float && !Core::graphics().supports_extension("OES_texture_float") {
                    panic!("ArcRuntimeException: Float texture FrameBuffer Attachment not available on GLES 2.0");
                }
            }
        }
    }

    /// Releases all resources associated with the FrameBuffer.
    pub fn dispose(&mut self) {
        for texture in self.texture_attachments.iter() {
            self.imp.dispose_texture(texture);
        }

        if self.has_depth_stencil_packed_buffer {
            Gl::delete_renderbuffer(self.depth_stencil_packed_buffer_handle);
        } else {
            if self.buffer_builder.has_depth_render_buffer {
                Gl::delete_renderbuffer(self.depthbuffer_handle);
            }
            if self.buffer_builder.has_stencil_render_buffer {
                Gl::delete_renderbuffer(self.stencilbuffer_handle);
            }
        }

        Gl::delete_framebuffer(self.framebuffer_handle);
    }

    /// Makes the frame buffer current so everything gets drawn to it.
    pub fn bind(&self) {
        Gl::bind_framebuffer(Gl::framebuffer, self.framebuffer_handle);
    }

    /// @return whether this framebuffer is currently bound
    pub fn is_bound(&self) -> bool {
        CURRENT_BOUND.with(|c| c.get()) == Some(self.id)
    }

    /// Binds the frame buffer and sets the viewport accordingly, so everything gets drawn to it. Clears the buffer with the
    /// specified color. (Java: `begin(Color clearColor)`)
    pub fn begin_clear(&mut self, clear_color: &Color) {
        self.begin();
        Gl::clear_color(clear_color.r, clear_color.g, clear_color.b, clear_color.a);
        Gl::clear(if self.depthbuffer_handle != 0 { Gl::colorBufferBit | Gl::depthBufferBit } else { Gl::colorBufferBit });
    }

    /// Binds the frame buffer and sets the viewport accordingly, so everything gets drawn to it.
    pub fn begin(&mut self) {
        Draw::flush();
        self.begin_bind();
        self.set_frame_buffer_viewport();
    }

    /// Binds this framebuffer for drawing.
    pub fn begin_bind(&mut self) {
        if CURRENT_BOUND.with(|c| c.get()) == Some(self.id) {
            panic!("IllegalArgumentException: Do not begin() twice.");
        }
        self.last_bound_framebuffer = CURRENT_BOUND.with(|c| c.get());
        CURRENT_BOUND.with(|c| c.set(Some(self.id)));
        BUFFER_NESTING.with(|b| b.set(b.get() + 1));
        self.bind();
    }

    /// Sets viewport to the dimensions of framebuffer. Called by `begin()`.
    pub fn set_frame_buffer_viewport(&self) {
        Gl::viewport(0, 0, self.buffer_builder.width, self.buffer_builder.height);
    }

    fn bind_id(id: u64, viewport: bool) {
        if let Some((handle, w, h)) = REGISTRY.with(|r| r.borrow().get(&id).copied()) {
            Gl::bind_framebuffer(Gl::framebuffer, handle);
            if viewport {
                Gl::viewport(0, 0, w, h);
            }
        }
    }

    /// Unbinds the framebuffer, all drawing will be performed to the normal framebuffer from here on.
    pub fn end(&mut self) {
        Draw::flush();
        match self.last_bound_framebuffer {
            Some(last) => Self::bind_id(last, true),
            None => {
                Self::unbind();
                Gl::viewport(0, 0, Core::graphics().get_back_buffer_width(), Core::graphics().get_back_buffer_height());
            }
        }
        BUFFER_NESTING.with(|b| b.set(b.get() - 1));
        CURRENT_BOUND.with(|c| c.set(self.last_bound_framebuffer));
        self.last_bound_framebuffer = None;
    }

    /// Unbinds the framebuffer. Does not change the viewport.
    pub fn end_bind(&mut self) {
        match self.last_bound_framebuffer {
            Some(last) => Self::bind_id(last, false),
            None => Self::unbind(),
        }
        BUFFER_NESTING.with(|b| b.set(b.get() - 1));
        CURRENT_BOUND.with(|c| c.set(self.last_bound_framebuffer));
        self.last_bound_framebuffer = None;
    }

    /// @return The OpenGL handle of the framebuffer (see `GL20#glGenFramebuffer()`)
    pub fn get_framebuffer_handle(&self) -> i32 {
        self.framebuffer_handle
    }

    /// @return The OpenGL handle of the (optional) depth buffer (see `GL20#glGenRenderbuffer()`). May return 0 even if depth
    /// buffer enabled
    pub fn get_depth_buffer_handle(&self) -> i32 {
        self.depthbuffer_handle
    }

    /// @return The OpenGL handle of the (optional) stencil buffer (see `GL20#glGenRenderbuffer()`). May return 0 even if
    /// stencil buffer enabled
    pub fn get_stencil_buffer_handle(&self) -> i32 {
        self.stencilbuffer_handle
    }

    /// @return The OpenGL handle of the packed depth & stencil buffer (GL_DEPTH24_STENCIL8_OES) or 0 if not used.
    pub fn get_depth_stencil_packed_buffer(&self) -> i32 {
        self.depth_stencil_packed_buffer_handle
    }

    /// @return the height of the framebuffer in pixels
    pub fn get_height(&self) -> i32 {
        self.buffer_builder.height
    }

    /// @return the width of the framebuffer in pixels
    pub fn get_width(&self) -> i32 {
        self.buffer_builder.width
    }

    /// Clears the state of a frame buffer before a rebuild (`resize`).
    pub(crate) fn reset_for_rebuild(&mut self, builder: GLFrameBufferBuilder) {
        self.buffer_builder = builder;
        self.texture_attachments.clear();
        self.framebuffer_handle = 0;
        self.depthbuffer_handle = 0;
        self.stencilbuffer_handle = 0;
        self.depth_stencil_packed_buffer_handle = 0;
        self.has_depth_stencil_packed_buffer = false;
        self.is_mrt = false;
    }
}

impl<T: FrameBufferTexture> Drop for GLFrameBuffer<T> {
    fn drop(&mut self) {
        let id = self.id;
        let _ = REGISTRY.try_with(|r| r.borrow_mut().remove(&id));
    }
}
