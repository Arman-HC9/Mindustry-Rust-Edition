// port of: Arc-160.8/arc-core/src/arc/math/geom/Position.java

use crate::math::angles::Angles;
use crate::math::mathf::Mathf;

/// Something with a 2D position.
pub trait Position {
    fn get_x(&self) -> f32;
    fn get_y(&self) -> f32;

    /// `angleTo(Position other)`
    fn angle_to(&self, other: &dyn Position) -> f32 {
        Angles::angle(self.get_x(), self.get_y(), other.get_x(), other.get_y())
    }

    /// `angleTo(float x, float y)`
    fn angle_to_xy(&self, x: f32, y: f32) -> f32 {
        Angles::angle(self.get_x(), self.get_y(), x, y)
    }

    /// `dst2(Position other)`
    fn dst2_pos(&self, other: &dyn Position) -> f32 {
        self.dst2_xy(other.get_x(), other.get_y())
    }

    /// `dst(Position other)`
    fn dst_pos(&self, other: &dyn Position) -> f32 {
        self.dst_xy(other.get_x(), other.get_y())
    }

    /// `dst(float x, float y)`
    fn dst_xy(&self, x: f32, y: f32) -> f32 {
        let xd = self.get_x() - x;
        let yd = self.get_y() - y;
        Mathf::sqrt(xd * xd + yd * yd)
    }

    /// `dst2(float x, float y)`
    fn dst2_xy(&self, x: f32, y: f32) -> f32 {
        let xd = self.get_x() - x;
        let yd = self.get_y() - y;
        xd * xd + yd * yd
    }

    /// `within(Position other, float dst)`
    fn within_pos(&self, other: &dyn Position, dst: f32) -> bool {
        self.within_xy(other.get_x(), other.get_y(), dst)
    }

    /// `within(float x, float y, float dst)`
    fn within_xy(&self, x: f32, y: f32, dst: f32) -> bool {
        Mathf::dst2(self.get_x(), self.get_y(), x, y) < dst * dst
    }
}
