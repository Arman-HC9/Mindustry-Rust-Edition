// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/GaussianBlurFilter.java

use arc_core::rt::fdlibm;

use crate::fx::filters::convolve2d_filter::Convolve2dFilter;
use crate::fx::filters::multipass_vfx_filter::MultipassVfxFilter;
use crate::fx::util::ping_pong_buffer::PingPongBuffer;

arc_core::java_enum! {
    pub enum Tap {
        tap3x3,
        tap5x5,
        // Tap7x7(3),
    }
}

impl Tap {
    pub fn radius(self) -> i32 {
        match self {
            Tap::tap3x3 => 1,
            Tap::tap5x5 => 2,
        }
    }
}

arc_core::java_enum! {
    pub enum BlurType {
        gaussian3x3, gaussian3x3b, // R=5 (11x11, policy "higher-then-discard")
        gaussian5x5, gaussian5x5b, // R=9 (19x19, policy "higher-then-discard")
    }
}

impl BlurType {
    pub fn tap(self) -> Tap {
        match self {
            BlurType::gaussian3x3 | BlurType::gaussian3x3b => Tap::tap3x3,
            BlurType::gaussian5x5 | BlurType::gaussian5x5b => Tap::tap5x5,
        }
    }
}

pub struct GaussianBlurFilter {
    type_: Option<BlurType>,
    amount: f32,
    passes: i32,
    inv_width: f32,
    inv_height: f32,
    convolve: Option<Convolve2dFilter>,
}

impl GaussianBlurFilter {
    pub fn new() -> Self {
        Self::new_type(BlurType::gaussian5x5)
    }

    /// `GaussianBlurFilter(BlurType blurType)`
    pub fn new_type(blur_type: BlurType) -> Self {
        let mut f = GaussianBlurFilter { type_: None, amount: 1.0, passes: 1, inv_width: 0.0, inv_height: 0.0, convolve: None };
        f.set_type(blur_type);
        f
    }

    fn convolve(&mut self) -> &mut Convolve2dFilter {
        self.convolve.as_mut().unwrap()
    }

    pub fn get_type(&self) -> BlurType {
        self.type_.unwrap()
    }

    pub fn set_type(&mut self, type_: BlurType) {
        if self.type_ != Some(type_) {
            self.type_ = Some(type_);
            // Instantiate new matching convolve filter instance.
            if let Some(convolve) = &mut self.convolve {
                convolve.dispose();
            }
            self.convolve = Some(Convolve2dFilter::new(type_.tap().radius()));
            self.compute_blur_weightings();
        }
    }

    /// Warning: Not all blur types support custom amounts at this time
    pub fn get_amount(&self) -> f32 {
        self.amount
    }

    /// Warning: Not all blur types support custom amounts at this time
    pub fn set_amount(&mut self, amount: f32) {
        self.amount = amount;
        self.compute_blur_weightings();
    }

    pub fn get_passes(&self) -> i32 {
        self.passes
    }

    pub fn set_passes(&mut self, passes: i32) {
        self.passes = passes;
    }

    fn compute_blur_weightings(&mut self) {
        let mut has_data = true;

        let type_ = self.get_type();
        let (amount, inv_width, inv_height) = (self.amount, self.inv_width, self.inv_height);
        let convolve = self.convolve.as_ref().unwrap();
        let length = convolve.length as usize;
        let mut out_weights = convolve.weights.borrow_mut();
        let mut out_offsets_h = convolve.offsets_hor.borrow_mut();
        let mut out_offsets_v = convolve.offsets_vert.borrow_mut();

        let dx = inv_width;
        let dy = inv_height;

        match type_ {
            BlurType::gaussian3x3 | BlurType::gaussian5x5 => {
                Self::compute_kernel(type_.tap().radius(), amount, &mut out_weights);
                Self::compute_offsets(type_.tap().radius(), inv_width, inv_height, &mut out_offsets_h, &mut out_offsets_v);
            }
            BlurType::gaussian3x3b => {
                // Weights and offsets are computed from a binomial distribution
                // and reduced to be used *only* with bilinearly-filtered texture lookups
                // with radius = 1f

                // Weights
                out_weights[0] = 0.352941;
                out_weights[1] = 0.294118;
                out_weights[2] = 0.352941;

                // Horizontal offsets
                out_offsets_h[0] = -1.33333;
                out_offsets_h[1] = 0.0;
                out_offsets_h[2] = 0.0;
                out_offsets_h[3] = 0.0;
                out_offsets_h[4] = 1.33333;
                out_offsets_h[5] = 0.0;

                // Vertical offsets
                out_offsets_v[0] = 0.0;
                out_offsets_v[1] = -1.33333;
                out_offsets_v[2] = 0.0;
                out_offsets_v[3] = 0.0;
                out_offsets_v[4] = 0.0;
                out_offsets_v[5] = 1.33333;

                // Scale offsets from binomial space to screen space
                for i in 0..length * 2 {
                    out_offsets_h[i] *= dx;
                    out_offsets_v[i] *= dy;
                }
            }
            BlurType::gaussian5x5b => {
                // Weights and offsets are computed from a binomial distribution
                // and reduced to be used *only* with bilinearly-filtered texture lookups
                // with radius = 2f

                // weights
                out_weights[0] = 0.0702703;
                out_weights[1] = 0.316216;
                out_weights[2] = 0.227027;
                out_weights[3] = 0.316216;
                out_weights[4] = 0.0702703;

                // Horizontal offsets
                out_offsets_h[0] = -3.23077;
                out_offsets_h[1] = 0.0;
                out_offsets_h[2] = -1.38462;
                out_offsets_h[3] = 0.0;
                out_offsets_h[4] = 0.0;
                out_offsets_h[5] = 0.0;
                out_offsets_h[6] = 1.38462;
                out_offsets_h[7] = 0.0;
                out_offsets_h[8] = 3.23077;
                out_offsets_h[9] = 0.0;

                // Vertical offsets
                out_offsets_v[0] = 0.0;
                out_offsets_v[1] = -3.23077;
                out_offsets_v[2] = 0.0;
                out_offsets_v[3] = -1.38462;
                out_offsets_v[4] = 0.0;
                out_offsets_v[5] = 0.0;
                out_offsets_v[6] = 0.0;
                out_offsets_v[7] = 1.38462;
                out_offsets_v[8] = 0.0;
                out_offsets_v[9] = 3.23077;

                // Scale offsets from binomial space to screen space
                for i in 0..length * 2 {
                    out_offsets_h[i] *= dx;
                    out_offsets_v[i] *= dy;
                }
            }
            #[allow(unreachable_patterns)]
            _ => has_data = false,
        }

        drop((out_weights, out_offsets_h, out_offsets_v));
        if has_data {
            self.convolve().set_params();
        }
    }

    fn compute_kernel(blur_radius: i32, blur_amount: f32, out_kernel: &mut [f32]) {
        let radius = blur_radius;

        // float sigma = (float)radius / amount;
        let sigma = blur_amount;

        let two_sigma_square = 2.0 * sigma * sigma;
        let sigma_root = (two_sigma_square as f64 * std::f64::consts::PI).sqrt() as f32;
        let mut total = 0.0f32;
        let mut distance;
        let mut index;

        for i in -radius..=radius {
            distance = (i * i) as f32;
            index = (i + radius) as usize;
            out_kernel[index] = fdlibm::exp((-distance / two_sigma_square) as f64) as f32 / sigma_root;
            total += out_kernel[index];
        }

        let size = (radius * 2) + 1;
        for v in out_kernel.iter_mut().take(size as usize) {
            *v /= total;
        }
    }

    fn compute_offsets(blur_radius: i32, dx: f32, dy: f32, out_offset_h: &mut [f32], out_offset_v: &mut [f32]) {
        let radius = blur_radius;
        const X: usize = 0;
        const Y: usize = 1;

        let mut j = 0;
        for i in -radius..=radius {
            out_offset_h[j + X] = i as f32 * dx;
            out_offset_h[j + Y] = 0.0;

            out_offset_v[j + X] = 0.0;
            out_offset_v[j + Y] = i as f32 * dy;
            j += 2;
        }
    }
}

impl Default for GaussianBlurFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl MultipassVfxFilter for GaussianBlurFilter {
    fn dispose(&mut self) {
        self.convolve().dispose();
    }

    fn resize(&mut self, width: i32, height: i32) {
        self.inv_width = 1.0 / width as f32;
        self.inv_height = 1.0 / height as f32;

        self.convolve().resize(width, height);
        self.compute_blur_weightings();
    }

    fn set_params(&mut self) {
        self.convolve().set_params();
        self.compute_blur_weightings();
    }

    fn render(&mut self, buffer: &mut PingPongBuffer) {
        for i in 0..self.passes {
            self.convolve().render(buffer);

            if i < self.passes - 1 {
                buffer.swap();
            }
        }
    }
}
