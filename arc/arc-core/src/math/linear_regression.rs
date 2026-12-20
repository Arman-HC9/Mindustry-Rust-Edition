// port of: Arc-160.8/arc-core/src/arc/math/LinearRegression.java

use super::geom::vec2::Vec2;
use crate::struct_::seq::Seq;

/// Least-squares line fit.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinearRegression {
    pub intercept: f32,
    pub slope: f32,
}

impl LinearRegression {
    pub fn calculate(&mut self, v: &Seq<Vec2>) {
        let n = v.size();
        let mut sumx = 0.0f32;
        let mut sumy = 0.0f32;
        for i in 0..n {
            sumx += v.get(i).x;
            sumy += v.get(i).y;
        }
        let xbar = sumx / n as f32;
        let ybar = sumy / n as f32;
        let mut xxbar = 0.0f32;
        let mut xybar = 0.0f32;
        for i in 0..n {
            xxbar += (v.get(i).x - xbar) * (v.get(i).x - xbar);
            xybar += (v.get(i).x - xbar) * (v.get(i).y - ybar);
        }
        self.slope = xybar / xxbar;
        self.intercept = ybar - self.slope * xbar;
    }

    pub fn predict(&self, x: f32) -> f32 {
        self.slope * x + self.intercept
    }
}
