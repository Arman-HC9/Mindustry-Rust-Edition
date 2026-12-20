// port of: Arc-160.8/arc-core/src/arc/math/geom/Spring1D.java

use crate::math::mathf;

/// A damped spring (implicit Euler), see http://allenchou.net/2015/04/game-math-precise-control-over-numeric-springing/
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring1D {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub damping: f32,
    pub frequency: f32,
}

impl Spring1D {
    pub fn new(damping: f32, frequency: f32) -> Self {
        Spring1D { damping, frequency, ..Default::default() }
    }

    pub fn update(&mut self, delta_time: f32) {
        let mut angular_frequency = self.frequency;
        angular_frequency *= mathf::PI2;
        let f = 1.0 + 2.0 * delta_time * self.damping * angular_frequency;
        let oo = angular_frequency * angular_frequency;
        let hoo = delta_time * oo;
        let hhoo = delta_time * hoo;
        let det_inv = 1.0 / (f + hhoo);
        let det_x = f * self.value + delta_time * self.velocity + hhoo * self.target;
        let det_v = self.velocity + hoo * (self.target - self.value);
        self.value = det_x * det_inv;
        self.velocity = det_v * det_inv;
    }
}
