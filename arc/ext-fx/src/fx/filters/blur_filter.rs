// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/BlurFilter.java

use arc_core::graphics::blending::Blending;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::pixmap::Format;

use crate::fx::filters::copy_filter::CopyFilter;
use crate::fx::filters::gaussian_blur_filter::{BlurType, GaussianBlurFilter};
use crate::fx::filters::multipass_vfx_filter::MultipassVfxFilter;
use crate::fx::fx_filter::{FrameBufferRef, FxFilter, FxFilterBase};
use crate::fx::util::ping_pong_buffer::PingPongBuffer;

pub struct BlurFilter {
    pub base: FxFilterBase,
    pub blur: GaussianBlurFilter,
    ping_pong_buffer: PingPongBuffer,
    copy: CopyFilter,
    pub blending: Blending,

    /// To keep track of the first render call.
    first_render: bool,
}

impl BlurFilter {
    pub fn new() -> Self {
        Self::new_params(8, BlurType::gaussian5x5)
    }

    /// `BlurFilter(int blurPasses, GaussianBlurFilter.BlurType blurType)`
    pub fn new_params(blur_passes: i32, blur_type: BlurType) -> Self {
        let ping_pong_buffer = PingPongBuffer::new(Format::rgba8888);
        let copy = CopyFilter::new();
        let mut blur = GaussianBlurFilter::new();
        blur.set_passes(blur_passes);
        blur.set_type(blur_type);
        BlurFilter { base: FxFilterBase::new(None), blur, ping_pong_buffer, copy, blending: Blending::disabled, first_render: true }
    }
}

impl Default for BlurFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for BlurFilter {
    crate::fx_base!();

    fn dispose(&mut self) {
        self.ping_pong_buffer.dispose();
        self.blur.dispose();
        self.copy.dispose();
    }

    fn resize(&mut self, width: i32, height: i32) {
        self.ping_pong_buffer.resize(width, height);
        self.blur.resize(width, height);
        self.copy.resize(width, height);
    }

    fn rebind(&mut self) {
        self.ping_pong_buffer.rebind();
        self.blur.set_params();
        self.copy.rebind();
    }

    fn render_to(&mut self, src: &FrameBufferRef, dst: &FrameBufferRef) {
        if self.blur.get_passes() < 1 {
            // Do not apply blur filter.
            self.copy.set_input(src);
            self.copy.set_output(Some(dst.clone()));
            self.copy.render();
            return;
        }

        Gl::disable(Gl::blend);

        self.ping_pong_buffer.begin();
        self.copy.set_input(src);
        self.copy.set_output(Some(self.ping_pong_buffer.get_dst_buffer()));
        self.copy.render();
        self.ping_pong_buffer.swap();
        // Blur filter performs multiple passes of mixing ping-pong buffers and expects src and dst to have valid data.
        // So for the first run we just make both src and dst buffers identical.
        if self.first_render {
            self.first_render = false;
            self.copy.set_input(src);
            self.copy.set_output(Some(self.ping_pong_buffer.get_dst_buffer()));
            self.copy.render();
            self.ping_pong_buffer.swap();
        }
        self.blur.render(&mut self.ping_pong_buffer);
        self.ping_pong_buffer.end();

        if self.blending != Blending::disabled {
            self.blending.apply();
        }

        self.copy.set_input_texture(self.ping_pong_buffer.get_dst_texture());
        self.copy.set_output(Some(dst.clone()));
        self.copy.render();
    }
}
