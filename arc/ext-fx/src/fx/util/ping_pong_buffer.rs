// port of: Arc-160.8/extensions/fx/src/arc/fx/util/PingPongBuffer.java

//! Encapsulates a framebuffer with the ability to ping-pong between two buffers.
//!
//! Upon `begin()` the buffer is reset to a known initial state, this is usually done just before the first usage of the
//! buffer.
//!
//! Subsequent `swap()` calls will initiate writing to the next available buffer, returning the previously used one,
//! effectively ping-ponging between the two. Until `end()` is called, chained rendering will be possible by retrieving the
//! necessary buffers via `getSrcTexture()`, `getSrcBuffer()`, `getDstTexture()` or `getDstBuffer`.
//!
//! When finished, `end()` should be called to stop capturing. When the OpenGL context is lost, `rebind()` should be called.
//! @author bmanuel
//! @author metaphore

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::pixmap::Format;
use arc_core::graphics::texture::{Texture, TextureFilter, TextureWrap};

use crate::fx::fx_filter::FrameBufferRef;

pub struct PingPongBuffer {
    buffer1: FrameBufferRef,
    buffer2: FrameBufferRef,

    buf_dst: FrameBufferRef,
    buf_src: FrameBufferRef,

    /// Keeps track of the current active buffer. false - first buffer, true - second buffer.
    write_state: bool,

    /// Where capturing is started. Should be true between `begin()` and `end()`.
    capturing: bool,

    wrap_u: TextureWrap,
    wrap_v: TextureWrap,
    filter_min: TextureFilter,
    filter_mag: TextureFilter,
}

impl PingPongBuffer {
    /// Initializes ping-pong buffer with the size of the client's area (usually window size). If you use different OpenGL
    /// viewport, better use `PingPongBuffer(Format, int, int)` and specify the size manually.
    pub fn new(fb_format: Format) -> Self {
        let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
        Self::new_size(fb_format, w, h)
    }

    pub fn new_size(fb_format: Format, width: i32, height: i32) -> Self {
        Self::new_full(fb_format, width, height, false, false)
    }

    /// Initializes ping-pong buffer with the given size.
    pub fn new_full(fb_format: Format, width: i32, height: i32, depth: bool, stencil: bool) -> Self {
        let buffer1 = Rc::new(RefCell::new(FrameBuffer::new_full(fb_format, width, height, depth, stencil)));
        let buffer2 = Rc::new(RefCell::new(FrameBuffer::new_full(fb_format, width, height, depth, stencil)));
        let mut b = PingPongBuffer {
            buf_dst: buffer1.clone(),
            buf_src: buffer2.clone(),
            buffer1,
            buffer2,
            write_state: false,
            capturing: false,
            wrap_u: TextureWrap::clampToEdge,
            wrap_v: TextureWrap::clampToEdge,
            filter_min: TextureFilter::linear,
            filter_mag: TextureFilter::linear,
        };
        b.rebind();

        // Setup src/dst buffers.
        b.write_state = false;
        b.buf_dst = b.buffer1.clone();
        b.buf_src = b.buffer2.clone();
        b
    }

    pub fn dispose(&mut self) {
        self.buffer1.borrow_mut().dispose();
        self.buffer2.borrow_mut().dispose();
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.buffer1.borrow_mut().resize(width, height);
        self.buffer2.borrow_mut().resize(width, height);
        self.rebind();
    }

    /// Restores buffer OpenGL parameters. Could be useful in case of OpenGL context loss.
    pub fn rebind(&mut self) {
        for buffer in [&self.buffer1, &self.buffer2] {
            let b = buffer.borrow();
            let texture = b.get_texture();
            texture.set_wrap_uv(self.wrap_u, self.wrap_v);
            texture.set_filter_min_mag(self.filter_min, self.filter_mag);
        }
    }

    /// Start capturing into the destination buffer. To swap buffers during capturing, call `swap()`. `end()` shall be
    /// called after rendering to ping-pong buffer is done.
    pub fn begin(&mut self) {
        if self.capturing {
            panic!("IllegalStateException: Ping pong buffer is already in capturing state.");
        }

        self.capturing = true;
        self.buf_dst.borrow_mut().begin();
    }

    /// Swaps source/target buffers. May be called outside of capturing state.
    pub fn swap(&mut self) {
        if self.capturing {
            self.buf_dst.borrow_mut().end();
        }

        // Swap buffers
        if self.write_state {
            self.buf_src = self.buffer1.clone();
            self.buf_dst = self.buffer2.clone();
        } else {
            self.buf_src = self.buffer2.clone();
            self.buf_dst = self.buffer1.clone();
        }

        if self.capturing {
            self.buf_dst.borrow_mut().begin();
        }

        self.write_state = !self.write_state;
    }

    /// Finishes ping-ponging. Must be called after `begin()`.
    pub fn end(&mut self) {
        if !self.capturing {
            panic!("IllegalStateException: Ping pong is not in capturing state. You should call begin() before calling end().");
        }
        self.buf_dst.borrow_mut().end();
        self.capturing = false;
    }

    /// @return the source texture of the current ping-pong chain.
    pub fn get_src_texture(&self) -> Rc<Texture> {
        self.buf_src.borrow().get_texture().clone()
    }

    /// @return the source buffer of the current ping-pong chain.
    pub fn get_src_buffer(&self) -> FrameBufferRef {
        self.buf_src.clone()
    }

    /// @return the result's texture of the latest `swap()`.
    pub fn get_dst_texture(&self) -> Rc<Texture> {
        self.buf_dst.borrow().get_texture().clone()
    }

    /// @return Returns the result's buffer of the latest `swap()`.
    pub fn get_dst_buffer(&self) -> FrameBufferRef {
        self.buf_dst.clone()
    }

    pub fn set_texture_params(&mut self, u: TextureWrap, v: TextureWrap, min: TextureFilter, mag: TextureFilter) {
        self.wrap_u = u;
        self.wrap_v = v;
        self.filter_min = min;
        self.filter_mag = mag;
        self.rebind();
    }

    /// Cleans up managed buffers with specified color.
    pub fn clear(&mut self, clear_color: &Color) {
        self.clear_rgba(clear_color.r, clear_color.g, clear_color.b, clear_color.a);
    }

    /// Cleans up managed buffers with specified color.
    pub fn clear_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) {
        let was_capturing = self.capturing;

        if !was_capturing {
            self.begin();
        }

        Gl::clear_color(r, g, b, a);
        Gl::clear(Gl::colorBufferBit);
        self.swap();
        Gl::clear(Gl::colorBufferBit);

        if !was_capturing {
            self.end();
        }
    }
}
