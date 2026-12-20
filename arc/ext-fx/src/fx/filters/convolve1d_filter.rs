// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/Convolve1dFilter.java

//! Port notes: `weights`/`offsets` are shared arrays (`Convolve2dFilter` gives the horizontal filter's weights to the
//! vertical one, and `GaussianBlurFilter` writes into them), hence `Rc<RefCell<Vec<f32>>>`; `null` after `dispose` is
//! `None`.

use std::cell::RefCell;
use std::rc::Rc;

use crate::fx::fx_filter::{classpath, compile_shader_defines, FxFilter, FxFilterBase, U_TEXTURE0};

/// A shared `float[]`.
pub type FloatArray = Rc<RefCell<Vec<f32>>>;

pub struct Convolve1dFilter {
    pub base: FxFilterBase,
    pub length: i32,
    pub weights: Option<FloatArray>,
    pub offsets: Option<FloatArray>,
}

impl Convolve1dFilter {
    pub fn new(length: i32) -> Self {
        Self::new_full(length, Rc::new(RefCell::new(vec![0.0; length as usize])), Rc::new(RefCell::new(vec![0.0; length as usize * 2])))
    }

    /// `Convolve1dFilter(int length, float[] weights_data)`
    pub fn new_weights(length: i32, weights_data: FloatArray) -> Self {
        Self::new_full(length, weights_data, Rc::new(RefCell::new(vec![0.0; length as usize * 2])))
    }

    /// `Convolve1dFilter(int length, float[] weights_data, float[] offsets)`
    pub fn new_full(length: i32, weights_data: FloatArray, offsets: FloatArray) -> Self {
        let mut f = Convolve1dFilter {
            base: FxFilterBase::new(Some(compile_shader_defines(
                &classpath("vfxshaders/screenspace.vert"),
                &classpath("vfxshaders/convolve-1d.frag"),
                &format!("#define LENGTH {length}"),
            ))),
            length: 0,
            weights: None,
            offsets: None,
        };
        f.set_weights(length, weights_data, offsets);
        f.rebind();
        f
    }

    pub fn set_weights(&mut self, length: i32, weights: FloatArray, offsets: FloatArray) {
        self.weights = Some(weights);
        self.length = length;
        self.offsets = Some(offsets);
    }
}

impl FxFilter for Convolve1dFilter {
    crate::fx_base!();

    fn dispose(&mut self) {
        self.base.shader().dispose();
        self.weights = None;
        self.offsets = None;
        self.length = 0;
    }

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        let weights = self.weights.as_ref().unwrap_or_else(|| panic!("NullPointerException: weights is null")).borrow();
        shader.set_uniform1fv("SampleWeights", &weights, 0, self.length);
        let offsets = self.offsets.as_ref().unwrap_or_else(|| panic!("NullPointerException: offsets is null")).borrow();
        shader.set_uniform2fv("SampleOffsets", &offsets, 0, self.length * 2);
    }
}
