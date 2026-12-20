// port of: Arc-160.8/arc-core/src/arc/math/geom/Spring2D.java

use super::vec2::Vec2;
use crate::math::mathf;

/// A 2D damped spring (each axis like `Spring1D`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring2D {
    pub value: Vec2,
    pub target: Vec2,
    pub velocity: Vec2,
    pub damping: f32,
    pub frequency: f32,
}

impl Spring2D {
    pub fn new(damping: f32, frequency: f32) -> Self {
        Spring2D { damping, frequency, ..Default::default() }
    }

    pub fn update(&mut self, delta_time: f32) {
        let mut angular_frequency = self.frequency;
        angular_frequency *= mathf::PI2;
        let f = 1.0 + 2.0 * delta_time * self.damping * angular_frequency;
        let oo = angular_frequency * angular_frequency;
        let hoo = delta_time * oo;
        let hhoo = delta_time * hoo;
        let det_inv = 1.0 / (f + hhoo);
        {
            let det_x = f * self.value.x + delta_time * self.velocity.x + hhoo * self.target.x;
            let det_v = self.velocity.x + hoo * (self.target.x - self.value.x);
            self.value.x = det_x * det_inv;
            self.velocity.x = det_v * det_inv;
        }
        {
            let det_x = f * self.value.y + delta_time * self.velocity.y + hhoo * self.target.y;
            let det_v = self.velocity.y + hoo * (self.target.y - self.value.y);
            self.value.y = det_x * det_inv;
            self.velocity.y = det_v * det_inv;
        }
    }
}
