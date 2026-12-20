// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/Convolve2dFilter.java

//! Encapsulates a separable 2D convolution kernel filter
//! @author bmanuel
//! @author metaphore

use crate::fx::filters::convolve1d_filter::{Convolve1dFilter, FloatArray};
use crate::fx::filters::multipass_vfx_filter::MultipassVfxFilter;
use crate::fx::fx_filter::FxFilter;
use crate::fx::util::ping_pong_buffer::PingPongBuffer;

pub struct Convolve2dFilter {
    pub radius: i32,
    /// NxN taps filter, w/ N=length
    pub length: i32,
    pub weights: FloatArray,
    pub offsets_hor: FloatArray,
    pub offsets_vert: FloatArray,
    pub hor: Convolve1dFilter,
    pub vert: Convolve1dFilter,
}

impl Convolve2dFilter {
    pub fn new(radius: i32) -> Self {
        let length = (radius * 2) + 1;
        let hor = Convolve1dFilter::new(length);
        let vert = Convolve1dFilter::new_weights(length, hor.weights.clone().unwrap());
        Convolve2dFilter {
            radius,
            length,
            weights: hor.weights.clone().unwrap(),
            offsets_hor: hor.offsets.clone().unwrap(),
            offsets_vert: vert.offsets.clone().unwrap(),
            hor,
            vert,
        }
    }
}

impl MultipassVfxFilter for Convolve2dFilter {
    fn dispose(&mut self) {
        self.hor.dispose();
        self.vert.dispose();
    }

    fn set_params(&mut self) {
        self.hor.rebind();
        self.vert.rebind();
    }

    fn render(&mut self, buffer: &mut PingPongBuffer) {
        self.hor.set_input_texture(buffer.get_src_texture());
        self.hor.set_output(Some(buffer.get_dst_buffer()));
        self.hor.render();

        buffer.swap();

        self.vert.set_input_texture(buffer.get_src_texture());
        self.vert.set_output(Some(buffer.get_dst_buffer()));
        self.vert.render();
    }
}
