// port of: Arc-160.8/extensions/fx/src/arc/fx/util/FxBufferQueue.java

//! Provides looped access to an array of Framebuffers.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::pixmap::Format;
use arc_core::graphics::texture::{TextureFilter, TextureWrap};

use crate::fx::fx_filter::FrameBufferRef;

pub struct FxBufferQueue {
    buffers: Vec<FrameBufferRef>,
    current_idx: usize,

    wrap_u: TextureWrap,
    wrap_v: TextureWrap,
    filter_min: TextureFilter,
    filter_mag: TextureFilter,
}

impl FxBufferQueue {
    pub fn new(pixel_format: Format, fbo_amount: i32) -> Self {
        if fbo_amount < 1 {
            panic!("IllegalArgumentException: FBO amount should be a positive number.");
        }
        let buffers = (0..fbo_amount).map(|_| Rc::new(RefCell::new(FrameBuffer::new_format(pixel_format, 4, 4)))).collect();
        FxBufferQueue {
            buffers,
            current_idx: 0,
            wrap_u: TextureWrap::clampToEdge,
            wrap_v: TextureWrap::clampToEdge,
            filter_min: TextureFilter::nearest,
            filter_mag: TextureFilter::nearest,
        }
    }

    pub fn dispose(&mut self) {
        for b in &self.buffers {
            b.borrow_mut().dispose();
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        for b in &self.buffers {
            b.borrow_mut().resize(width, height);
        }
    }

    /// Restores buffer OpenGL parameters. Could be useful in case of OpenGL context loss.
    pub fn rebind(&mut self) {
        for wrapper in &self.buffers {
            let w = wrapper.borrow();
            let texture = w.get_texture();
            texture.set_wrap_uv(self.wrap_u, self.wrap_v);
            texture.set_filter_min_mag(self.filter_min, self.filter_mag);
        }
    }

    pub fn get_current(&self) -> FrameBufferRef {
        self.buffers[self.current_idx].clone()
    }

    pub fn change_to_next(&mut self) -> FrameBufferRef {
        self.current_idx = (self.current_idx + 1) % self.buffers.len();
        self.get_current()
    }

    pub fn set_texture_params(&mut self, u: TextureWrap, v: TextureWrap, min: TextureFilter, mag: TextureFilter) {
        self.wrap_u = u;
        self.wrap_v = v;
        self.filter_min = min;
        self.filter_mag = mag;
        self.rebind();
    }
}
