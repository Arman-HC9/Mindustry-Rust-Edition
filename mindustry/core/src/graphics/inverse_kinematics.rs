// port of: Mindustry-160.8/core/src/mindustry/graphics/InverseKinematics.java

//! Port notes: the static scratch vectors are locals (they are fully rewritten before each use).

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};

/// `InverseKinematics`
pub struct InverseKinematics;

impl InverseKinematics {
    /// `solve(float lengthA, float lengthB, Vec2 end, boolean side, Vec2 result)`
    pub fn solve_side(length_a: f32, length_b: f32, end: &Vec2, side: bool, result: &mut Vec2) -> bool {
        let mut at1 = *end;
        at1.rotate(if side { 1.0 } else { -1.0 }).set_length(length_a + length_b).add_xy(end.x / 2.0, end.y / 2.0);
        Self::solve(length_a, length_b, end, &at1, result)
    }

    /// inputs: `lengthA` first line segment length, `lengthB` second line segment length, `end` length of the
    /// endpoint you want to reach, `attractor` direction you want the result to be closer to (since there are usually
    /// 2 solutions). output: `result` a point in-between (0, 0) and (end) such that (0, 0).dst(result) == lengthA and
    /// result.dst(end) == lengthB. @return whether IK succeeded (this can fail if end is too far, for example)
    /// `solve(float lengthA, float lengthB, Vec2 end, Vec2 attractor, Vec2 result)`
    pub fn solve(length_a: f32, length_b: f32, end: &Vec2, attractor: &Vec2, result: &mut Vec2) -> bool {
        let mut m20 = *end;
        m20.nor();
        let axis = m20;
        let mut temp2 = axis;
        temp2.scl(attractor.dot(&axis));
        let mut m21 = *attractor;
        m21.sub(&temp2).nor();
        let m10 = Vec2::new(m20.x, m21.x);
        let m11 = Vec2::new(m20.y, m21.y);
        result.set_xy(m20.dot(end), m21.dot(end));
        let len = result.len();
        let dist = java_fmax(0.0, java_fmin(length_a, (len + (length_a * length_a - length_b * length_b) / len) / 2.0));
        let src = Vec2::new(dist, Mathf::sqrt(length_a * length_a - dist * dist));
        result.set_xy(m10.dot(&src), m11.dot(&src));

        dist > 0.0 && dist < length_a
    }
}
