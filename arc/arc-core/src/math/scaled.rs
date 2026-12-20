// port of: Arc-160.8/arc-core/src/arc/math/Scaled.java

use super::interp::{self, Interp};

/// Something with a progress value `fin()` in [0, 1], plus derived curves.
pub trait Scaled {
    /// 0 to 1.
    fn fin(&self) -> f32;

    /// 1 to 0.
    fn fout(&self) -> f32 {
        1.0 - self.fin()
    }

    /// `fout(Interp i)`
    fn fout_interp(&self, i: &dyn Interp) -> f32 {
        i.apply(self.fout())
    }

    /// `fout(float margin)`: 1, then 1 to 0 over the last `margin`.
    fn fout_margin(&self, margin: f32) -> f32 {
        let f = self.fin();
        if f >= 1.0 - margin { 1.0 - (f - (1.0 - margin)) / margin } else { 1.0 }
    }

    /// `fin(Interp i)`
    fn fin_interp(&self, i: &dyn Interp) -> f32 {
        i.apply(self.fin())
    }

    /// 0 to 1, pow3Out.
    fn finpow(&self) -> f32 {
        interp::pow3Out.apply(self.fin())
    }

    /// 1 to 0, pow3Out.
    fn foutpow(&self) -> f32 {
        1.0 - interp::pow3Out.apply(self.fin())
    }

    /// 0 to 1, pow3In.
    fn finpowdown(&self) -> f32 {
        interp::pow3In.apply(self.fin())
    }

    /// 1 to 0, pow3In.
    fn foutpowdown(&self) -> f32 {
        1.0 - interp::pow3In.apply(self.fin())
    }

    /// 0 to 1 to 0.
    fn fslope(&self) -> f32 {
        (0.5 - (self.fin() - 0.5).abs()) * 2.0
    }
}
