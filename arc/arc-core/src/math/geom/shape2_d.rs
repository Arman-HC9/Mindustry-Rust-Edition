// port of: Arc-160.8/arc-core/src/arc/math/geom/Shape2D.java

use super::vec2::Vec2;

/// A 2D shape that can test whether it contains a point.
pub trait Shape2D {
    /// `contains(Vec2 point)`
    fn contains_point(&self, point: &Vec2) -> bool {
        self.contains(point.x, point.y)
    }

    fn contains(&self, x: f32, y: f32) -> bool;
}
