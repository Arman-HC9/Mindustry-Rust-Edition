// port of: Arc-160.8/arc-core/src/arc/math/geom/Vector.java

use crate::math::interp::Interp;

/// Encapsulates a general vector. Mutating operations return `&mut Self` for chaining like Java.
pub trait Vector: Sized {
    fn cpy(&self) -> Self;
    fn len(&self) -> f32;
    fn len2(&self) -> f32;
    fn limit(&mut self, limit: f32) -> &mut Self;
    fn limit2(&mut self, limit2: f32) -> &mut Self;
    fn set_length(&mut self, len: f32) -> &mut Self;
    fn set_length2(&mut self, len2: f32) -> &mut Self;
    fn clamp(&mut self, min: f32, max: f32) -> &mut Self;
    fn set(&mut self, v: &Self) -> &mut Self;
    fn sub(&mut self, v: &Self) -> &mut Self;
    fn nor(&mut self) -> &mut Self;
    fn add(&mut self, v: &Self) -> &mut Self;
    fn dot(&self, v: &Self) -> f32;
    fn scl(&mut self, scalar: f32) -> &mut Self;
    /// `scl(T v)`
    fn scl_v(&mut self, v: &Self) -> &mut Self;
    fn div(&mut self, other: &Self) -> &mut Self;
    fn dst(&self, v: &Self) -> f32;
    fn dst2(&self, v: &Self) -> f32;
    fn lerp(&mut self, target: &Self, alpha: f32) -> &mut Self;
    fn interpolate(&mut self, target: &Self, alpha: f32, interpolator: &dyn Interp) -> &mut Self;
    fn set_to_random_direction(&mut self) -> &mut Self;
    fn is_unit(&self) -> bool;
    /// `isUnit(float margin)`
    fn is_unit_margin(&self, margin: f32) -> bool;
    fn is_zero(&self) -> bool;
    /// `isZero(float margin)`
    fn is_zero_margin(&self, margin: f32) -> bool;
    /// `isOnLine(T other, float epsilon)`
    fn is_on_line_eps(&self, other: &Self, epsilon: f32) -> bool;
    fn is_on_line(&self, other: &Self) -> bool;
    /// `isCollinear(T other, float epsilon)`
    fn is_collinear_eps(&self, other: &Self, epsilon: f32) -> bool;
    fn is_collinear(&self, other: &Self) -> bool;
    /// `isCollinearOpposite(T other, float epsilon)`
    fn is_collinear_opposite_eps(&self, other: &Self, epsilon: f32) -> bool;
    fn is_collinear_opposite(&self, other: &Self) -> bool;
    fn is_perpendicular(&self, other: &Self) -> bool;
    /// `isPerpendicular(T other, float epsilon)`
    fn is_perpendicular_eps(&self, other: &Self, epsilon: f32) -> bool;
    fn has_same_direction(&self, other: &Self) -> bool;
    fn has_opposite_direction(&self, other: &Self) -> bool;
    fn epsilon_equals(&self, other: &Self, epsilon: f32) -> bool;
    fn mul_add(&mut self, v: &Self, scalar: f32) -> &mut Self;
    /// `mulAdd(T v, T mulVec)`
    fn mul_add_v(&mut self, v: &Self, mul_vec: &Self) -> &mut Self;
    fn set_zero(&mut self) -> &mut Self;

    fn plus(&mut self, other: &Self) -> &mut Self {
        self.add(other)
    }
    fn minus(&mut self, other: &Self) -> &mut Self {
        self.sub(other)
    }
    fn unary_minus(&mut self) -> &mut Self {
        self.scl(-1.0)
    }
    fn times(&mut self, other: &Self) -> &mut Self {
        self.scl_v(other)
    }
}
