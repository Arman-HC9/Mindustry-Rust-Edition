// port of: Arc-160.8/extensions/fx/src/arc/fx/filters/ThresholdFilter.java

use crate::fx::fx_filter::{FxFilter, FxFilterBase, U_TEXTURE0};

pub struct ThresholdFilter {
    pub base: FxFilterBase,
    pub gamma: f32,
}

impl ThresholdFilter {
    pub fn new() -> Self {
        let mut f = ThresholdFilter { base: FxFilterBase::new_named("screenspace", "threshold"), gamma: 0.0 };
        f.rebind();
        f
    }
}

impl Default for ThresholdFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl FxFilter for ThresholdFilter {
    crate::fx_base!();

    fn set_params(&mut self) {
        let shader = self.base.shader();
        shader.set_uniformi("u_texture0", U_TEXTURE0);
        //yet another person can't spell 'threshold' correctly
        shader.set_uniformf("treshold", self.gamma);
        shader.set_uniformf("tresholdInvTx", 1.0 / (1.0 - self.gamma));
    }
}
