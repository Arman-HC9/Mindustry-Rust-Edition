// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/BloomFilter.java

use arc_core::graphics::blending::Blending;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::pixmap::Format;

use crate::fx::filters::combine_filter::CombineFilter;
use crate::fx::filters::gaussian_blur_filter::GaussianBlurFilter;
use crate::fx::filters::multipass_vfx_filter::MultipassVfxFilter;
use crate::fx::filters::threshold_filter::ThresholdFilter;
use crate::fx::fx_filter::{FrameBufferRef, FxFilter, FxFilterBase};
use crate::fx::util::ping_pong_buffer::PingPongBuffer;

pub struct BloomFilter {
    pub base: FxFilterBase,
    pub buffer: PingPongBuffer,
    pub blur: GaussianBlurFilter,
    pub threshold: ThresholdFilter,
    pub combine: CombineFilter,
    pub blending: Blending,
    pub scaling: i32,
}

impl BloomFilter {
    pub fn new() -> Self {
        let buffer = PingPongBuffer::new(Format::rgba8888);
        let mut blur = GaussianBlurFilter::new();
        let mut threshold = ThresholdFilter::new();
        let mut combine = CombineFilter::new();

        blur.set_passes(2);
        blur.set_amount(10.0);
        threshold.gamma = 0.0;
        combine.src1int = 1.0;
        combine.src1sat = 1.0;
        combine.src2int = 2.0;
        combine.src2sat = 2.0;

        let mut f = BloomFilter { base: FxFilterBase::new(None), buffer, blur, threshold, combine, blending: Blending::normal, scaling: 4 };
        f.rebind();
        f
    }
}

impl Default for BloomFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for BloomFilter {
    crate::fx_base!();

    fn rebind(&mut self) {
        self.threshold.rebind();
        self.combine.rebind();
        self.buffer.rebind();
    }

    fn resize(&mut self, width: i32, height: i32) {
        let width = width / self.scaling;
        let height = height / self.scaling;
        self.buffer.resize(width, height);
        self.blur.resize(width, height);
        self.threshold.resize(width, height);
        self.combine.resize(width, height);
    }

    fn dispose(&mut self) {
        self.combine.dispose();
        self.threshold.dispose();
        self.blur.dispose();
        self.buffer.dispose();
    }

    fn render_to(&mut self, src: &FrameBufferRef, dst: &FrameBufferRef) {
        let tex_src = src.borrow().get_texture().clone();

        Gl::disable(Gl::blend);

        self.buffer.begin();
        // Threshold / high-pass filter
        // Only areas with pixels >= threshold are blit to smaller FBO
        self.threshold.set_input_texture(tex_src.clone());
        self.threshold.set_output(Some(self.buffer.get_dst_buffer()));
        self.threshold.render();
        self.buffer.swap();
        // Blur pass
        self.blur.render(&mut self.buffer);
        self.buffer.end();

        if self.blending != Blending::disabled {
            self.blending.apply();
        }

        // Mix original scene and blurred threshold, modulate via set(Base|BloomEffect)(Saturation|Intensity)
        self.combine.set_input_textures(tex_src, self.buffer.get_dst_texture());
        self.combine.set_output(Some(dst.clone()));
        self.combine.render();
    }
}
