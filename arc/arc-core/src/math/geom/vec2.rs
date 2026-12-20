// port of: Arc-160.8/arc-core/src/arc/math/geom/Vec2.java

//! Encapsulates a 2D vector. Allows chaining methods by returning a reference to itself.
//! Java overloads get suffixed names (`set_xy`, `add_pos`, ...).

use std::fmt;

use super::position::Position;
use super::vec3::Vec3;
use super::vector::Vector;
use crate::math::angles::Angles;
use crate::math::interp::Interp;
use crate::math::mat::Mat;
use crate::math::mathf::{self, Mathf};
use crate::math::rand::Rand;
use crate::rt::java::{float_to_int_bits, JavaHash};
use crate::util::time::Time;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vec2 {
    /// the x-component of this vector
    pub x: f32,
    /// the y-component of this vector
    pub y: f32,
}

impl Vec2 {
    pub const X: Vec2 = Vec2 { x: 1.0, y: 0.0 };
    pub const Y: Vec2 = Vec2 { x: 0.0, y: 1.0 };
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    /// Constructs a vector with the given components.
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }

    /// `trns(float angle, float amount)`
    pub fn trns(&mut self, angle: f32, amount: f32) -> &mut Self {
        self.set_xy(amount, 0.0).rotate(angle)
    }

    /// `trns(float angle, float x, float y)`
    pub fn trns_xy(&mut self, angle: f32, x: f32, y: f32) -> &mut Self {
        self.set_xy(x, y).rotate(angle)
    }

    pub fn trns_exact(&mut self, angle: f32, amount: f32) -> &mut Self {
        self.set_xy(amount, 0.0).rotate_rad_exact(angle * mathf::degreesToRadians)
    }

    /// Casts both components to int and back.
    pub fn snap(&mut self) -> &mut Self {
        let (x, y) = (self.x as i32 as f32, self.y as i32 as f32);
        self.set_xy(x, y)
    }

    /// `set(Position v)`
    pub fn set_pos(&mut self, v: &dyn Position) -> &mut Self {
        self.x = v.get_x();
        self.y = v.get_y();
        self
    }

    /// `set(float x, float y)`
    pub fn set_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self
    }

    /// `set(Vec3 other)`
    pub fn set_vec3(&mut self, other: &Vec3) -> &mut Self {
        self.x = other.x;
        self.y = other.y;
        self
    }

    /// `sub(Position v)`
    pub fn sub_pos(&mut self, v: &dyn Position) -> &mut Self {
        self.sub_xy(v.get_x(), v.get_y())
    }

    /// `sub(float x, float y)`
    pub fn sub_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x -= x;
        self.y -= y;
        self
    }

    /// `sub(Vec3 v)`
    pub fn sub_vec3(&mut self, v: &Vec3) -> &mut Self {
        self.sub_xy(v.x, v.y)
    }

    /// `add(Position pos)`
    pub fn add_pos(&mut self, pos: &dyn Position) -> &mut Self {
        self.add_xy(pos.get_x(), pos.get_y())
    }

    /// `add(Vec2 vec, float scl)`
    pub fn add_scl(&mut self, vec: &Vec2, scl: f32) -> &mut Self {
        self.x += vec.x * scl;
        self.y += vec.y * scl;
        self
    }

    /// `add(float x, float y)`
    pub fn add_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x += x;
        self.y += y;
        self
    }

    /// `dot(float ox, float oy)`
    pub fn dot_xy(&self, ox: f32, oy: f32) -> f32 {
        self.x * ox + self.y * oy
    }

    /// Inverts this vector (`scl(-1)`).
    pub fn inv(&mut self) -> &mut Self {
        self.scl(-1.0)
    }

    /// `scl(float x, float y)`
    pub fn scl_xy(&mut self, x: f32, y: f32) -> &mut Self {
        self.x *= x;
        self.y *= y;
        self
    }

    /// `dst(float x, float y)`
    pub fn dst_xy(&self, x: f32, y: f32) -> f32 {
        let x_d = x - self.x;
        let y_d = y - self.y;
        ((x_d * x_d + y_d * y_d) as f64).sqrt() as f32
    }

    /// `dst2(float x, float y)`
    pub fn dst2_xy(&self, x: f32, y: f32) -> f32 {
        let xd = x - self.x;
        let yd = y - self.y;
        xd * xd + yd * yd
    }

    /// Clamps this vector's length to [min, max].
    pub fn clamp_length(&mut self, min: f32, max: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 >= max * max {
            return self.limit(max);
        } else if len2 <= min * min {
            return self.set_length(min);
        }
        self
    }

    /// `clamp(float minx, float miny, float maxx, float maxy)`
    pub fn clamp_rect(&mut self, minx: f32, miny: f32, maxx: f32, maxy: f32) -> &mut Self {
        self.x = Mathf::clamp(self.x, minx, maxx);
        self.y = Mathf::clamp(self.y, miny, maxy);
        self
    }

    /// Sets this from "(x,y)", or zero if malformed.
    pub fn try_from_string(&mut self, v: &str) -> &mut Self {
        if let Some((x, y)) = parse_vec2(v) {
            return self.set_xy(x, y);
        }
        self.set_zero()
    }

    /// Sets this from "(x,y)". Panics (ArcRuntimeException) if malformed.
    pub fn from_string(&mut self, v: &str) -> &mut Self {
        if let Some((x, y)) = parse_vec2(v) {
            return self.set_xy(x, y);
        }
        panic!("ArcRuntimeException: Malformed Vec2: {v}");
    }

    /// Left-multiplies this vector by the given matrix.
    pub fn mul(&mut self, mat: &Mat) -> &mut Self {
        let x = self.x * mat.val[0] + self.y * mat.val[3] + mat.val[6];
        let y = self.x * mat.val[1] + self.y * mat.val[4] + mat.val[7];
        self.x = x;
        self.y = y;
        self
    }

    /// Cross product.
    pub fn crs(&self, v: &Vec2) -> f32 {
        self.x * v.y - self.y * v.x
    }

    /// `crs(float x, float y)`
    pub fn crs_xy(&self, x: f32, y: f32) -> f32 {
        self.x * y - self.y * x
    }

    /// The angle in degrees of this vector relative to the x-axis, [0, 360).
    pub fn angle(&self) -> f32 {
        let mut angle = Mathf::atan2(self.x, self.y) * mathf::radiansToDegrees;
        if angle < 0.0 {
            angle += 360.0;
        }
        angle
    }

    /// `angle(Vec2 reference)`: signed angle in degrees to the reference vector.
    pub fn angle_to_ref(&self, reference: &Vec2) -> f32 {
        crate::rt::fdlibm::atan2(self.crs(reference) as f64, self.dot(reference) as f64) as f32 * mathf::radiansToDegrees
    }

    /// Sets this to a random direction with the given length.
    pub fn rnd(&mut self, length: f32) -> &mut Self {
        self.set_to_random_direction().scl(length);
        self
    }

    pub fn angle_rad(&self) -> f32 {
        crate::rt::fdlibm::atan2(self.y as f64, self.x as f64) as f32
    }

    /// `angleRad(Vec2 reference)`
    pub fn angle_rad_to_ref(&self, reference: &Vec2) -> f32 {
        crate::rt::fdlibm::atan2(self.crs(reference) as f64, self.dot(reference) as f64) as f32
    }

    pub fn set_angle(&mut self, degrees: f32) -> &mut Self {
        self.set_angle_rad(degrees * mathf::degreesToRadians)
    }

    pub fn set_angle_rad(&mut self, radians: f32) -> &mut Self {
        let l = self.len();
        self.set_xy(l, 0.0);
        self.rotate_rad(radians);
        self
    }

    pub fn rotate_to(&mut self, angle: f32, speed: f32) -> &mut Self {
        let a = Angles::move_toward(self.angle(), angle, speed);
        self.set_angle(a)
    }

    /// Rotates by the given angle in degrees (lookup-table trig).
    pub fn rotate(&mut self, degrees: f32) -> &mut Self {
        self.rotate_rad(degrees * mathf::degreesToRadians)
    }

    pub fn rotate_around(&mut self, reference: &Vec2, degrees: f32) -> &mut Self {
        self.sub(reference).rotate(degrees).add(reference)
    }

    pub fn rotate_rad(&mut self, radians: f32) -> &mut Self {
        let cos = Mathf::cos(radians);
        let sin = Mathf::sin(radians);
        let new_x = self.x * cos - self.y * sin;
        let new_y = self.x * sin + self.y * cos;
        self.x = new_x;
        self.y = new_y;
        self
    }

    pub fn rotate_rad_exact(&mut self, radians: f32) -> &mut Self {
        let cos = crate::rt::fdlibm::cos(radians as f64) as f32;
        let sin = crate::rt::fdlibm::sin(radians as f64) as f32;
        let new_x = self.x * cos - self.y * sin;
        let new_y = self.x * sin + self.y * cos;
        self.x = new_x;
        self.y = new_y;
        self
    }

    pub fn rotate_around_rad(&mut self, reference: &Vec2, radians: f32) -> &mut Self {
        self.sub(reference).rotate_rad(radians).add(reference)
    }

    /// Rotates by 90 degrees in the specified direction (>= 0: counter-clockwise).
    pub fn rotate90(&mut self, dir: i32) -> &mut Self {
        let x = self.x;
        if dir >= 0 {
            self.x = -self.y;
            self.y = x;
        } else {
            self.x = self.y;
            self.y = -x;
        }
        self
    }

    pub fn approach_delta(&mut self, target: &Vec2, alpha: f32) -> &mut Self {
        self.approach(target, Time::get().delta * alpha)
    }

    pub fn approach(&mut self, target: &Vec2, alpha: f32) -> &mut Self {
        let mut dx = self.x - target.x;
        let mut dy = self.y - target.y;
        let alpha2 = alpha * alpha;
        let len2 = Mathf::len2(dx, dy);
        if len2 > alpha2 {
            let scl = Mathf::sqrt(alpha2 / len2);
            dx *= scl;
            dy *= scl;
            self.sub_xy(dx, dy)
        } else {
            self.set(target)
        }
    }

    pub fn lerp_past(&mut self, target: &Vec2, alpha: f32) -> &mut Self {
        self.x = (self.x) + ((target.x - self.x) * alpha);
        self.y = (self.y) + ((target.y - self.y) * alpha);
        self
    }

    /// `lerpDelta(float tx, float ty, float alpha)`
    pub fn lerp_delta_xy(&mut self, tx: f32, ty: f32, alpha: f32) -> &mut Self {
        let alpha = Mathf::clamp01(alpha * Time::get().delta);
        let inv_alpha = 1.0 - alpha;
        self.x = (self.x * inv_alpha) + (tx * alpha);
        self.y = (self.y * inv_alpha) + (ty * alpha);
        self
    }

    /// `lerpDelta(Position target, float alpha)`
    pub fn lerp_delta(&mut self, target: &dyn Position, alpha: f32) -> &mut Self {
        let alpha = Mathf::clamp01(alpha * Time::get().delta);
        let inv_alpha = 1.0 - alpha;
        self.x = (self.x * inv_alpha) + (target.get_x() * alpha);
        self.y = (self.y * inv_alpha) + (target.get_y() * alpha);
        self
    }

    /// `lerp(Position target, float alpha)`
    pub fn lerp_pos(&mut self, target: &dyn Position, alpha: f32) -> &mut Self {
        let inv_alpha = 1.0 - alpha;
        self.x = (self.x * inv_alpha) + (target.get_x() * alpha);
        self.y = (self.y * inv_alpha) + (target.get_y() * alpha);
        self
    }

    /// `lerp(float tx, float ty, float alpha)`
    pub fn lerp_xy(&mut self, tx: f32, ty: f32, alpha: f32) -> &mut Self {
        let inv_alpha = 1.0 - alpha;
        self.x = (self.x * inv_alpha) + (tx * alpha);
        self.y = (self.y * inv_alpha) + (ty * alpha);
        self
    }

    /// `setToRandomDirection(Rand rand)`
    pub fn set_to_random_direction_with(&mut self, rand: &mut Rand) -> &mut Self {
        let theta = rand.random_range(0.0, mathf::PI2);
        self.set_xy(Mathf::cos(theta), Mathf::sin(theta))
    }

    /// `epsilonEquals(float x, float y, float epsilon)`
    pub fn epsilon_equals_xy(&self, x: f32, y: f32, epsilon: f32) -> bool {
        if (x - self.x).abs() > epsilon {
            return false;
        }
        (y - self.y).abs() <= epsilon || (y - self.y).is_nan()
    }

    /// `epsilonEquals(Vec2 other)`
    pub fn epsilon_equals_default(&self, other: &Vec2) -> bool {
        self.epsilon_equals(other, mathf::FLOAT_ROUNDING_ERROR)
    }

    /// `epsilonEquals(float x, float y)`
    pub fn epsilon_equals_xy_default(&self, x: f32, y: f32) -> bool {
        self.epsilon_equals_xy(x, y, mathf::FLOAT_ROUNDING_ERROR)
    }

    pub fn is_nan(&self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }

    pub fn is_infinite(&self) -> bool {
        self.x.is_infinite() || self.y.is_infinite()
    }
}

/// Parses "(x,y)" like `Vec2.fromString` (Java `Float.parseFloat` accepts surrounding whitespace).
fn parse_vec2(v: &str) -> Option<(f32, f32)> {
    let units: Vec<char> = v.chars().collect();
    if units.len() < 2 {
        return None;
    }
    let s = units.iter().skip(1).position(|c| *c == ',')? + 1;
    if units[0] != '(' || *units.last().unwrap() != ')' {
        return None;
    }
    let xs: String = units[1..s].iter().collect();
    let ys: String = units[s + 1..units.len() - 1].iter().collect();
    let x = crate::rt::java::parse_float(&xs).ok()?;
    let y = crate::rt::java::parse_float(&ys).ok()?;
    Some((x, y))
}

impl Vector for Vec2 {
    fn cpy(&self) -> Self {
        *self
    }

    fn len(&self) -> f32 {
        ((self.x * self.x + self.y * self.y) as f64).sqrt() as f32
    }

    fn len2(&self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    fn limit(&mut self, limit: f32) -> &mut Self {
        self.limit2(limit * limit)
    }

    fn limit2(&mut self, limit2: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 > limit2 {
            return self.scl(((limit2 / len2) as f64).sqrt() as f32);
        }
        self
    }

    fn set_length(&mut self, len: f32) -> &mut Self {
        self.set_length2(len * len)
    }

    fn set_length2(&mut self, len2: f32) -> &mut Self {
        let old_len2 = self.len2();
        if old_len2 == 0.0 || old_len2 == len2 { self } else { self.scl(((len2 / old_len2) as f64).sqrt() as f32) }
    }

    fn clamp(&mut self, min: f32, max: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 == 0.0 {
            return self;
        }
        let max2 = max * max;
        if len2 > max2 {
            return self.scl(((max2 / len2) as f64).sqrt() as f32);
        }
        let min2 = min * min;
        if len2 < min2 {
            return self.scl(((min2 / len2) as f64).sqrt() as f32);
        }
        self
    }

    fn set(&mut self, v: &Self) -> &mut Self {
        self.x = v.x;
        self.y = v.y;
        self
    }

    fn sub(&mut self, v: &Self) -> &mut Self {
        self.x -= v.x;
        self.y -= v.y;
        self
    }

    fn nor(&mut self) -> &mut Self {
        let len = self.len();
        if len != 0.0 {
            self.x /= len;
            self.y /= len;
        }
        self
    }

    fn add(&mut self, v: &Self) -> &mut Self {
        self.x += v.x;
        self.y += v.y;
        self
    }

    fn dot(&self, v: &Self) -> f32 {
        self.x * v.x + self.y * v.y
    }

    fn scl(&mut self, scalar: f32) -> &mut Self {
        self.x *= scalar;
        self.y *= scalar;
        self
    }

    fn scl_v(&mut self, v: &Self) -> &mut Self {
        self.x *= v.x;
        self.y *= v.y;
        self
    }

    fn div(&mut self, other: &Self) -> &mut Self {
        self.x /= other.x;
        self.y /= other.y;
        self
    }

    fn dst(&self, v: &Self) -> f32 {
        let x_d = v.x - self.x;
        let y_d = v.y - self.y;
        ((x_d * x_d + y_d * y_d) as f64).sqrt() as f32
    }

    fn dst2(&self, v: &Self) -> f32 {
        let x_d = v.x - self.x;
        let y_d = v.y - self.y;
        x_d * x_d + y_d * y_d
    }

    fn lerp(&mut self, target: &Self, alpha: f32) -> &mut Self {
        let inv_alpha = 1.0 - alpha;
        self.x = (self.x * inv_alpha) + (target.x * alpha);
        self.y = (self.y * inv_alpha) + (target.y * alpha);
        self
    }

    fn interpolate(&mut self, target: &Self, alpha: f32, interpolation: &dyn Interp) -> &mut Self {
        self.lerp(target, interpolation.apply(alpha))
    }

    fn set_to_random_direction(&mut self) -> &mut Self {
        let theta = Mathf::random_range(0.0, mathf::PI2);
        self.set_xy(Mathf::cos(theta), Mathf::sin(theta))
    }

    fn is_unit(&self) -> bool {
        self.is_unit_margin(0.000000001)
    }

    fn is_unit_margin(&self, margin: f32) -> bool {
        (self.len2() - 1.0).abs() < margin
    }

    fn is_zero(&self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    fn is_zero_margin(&self, margin: f32) -> bool {
        self.len2() < margin
    }

    fn is_on_line(&self, other: &Self) -> bool {
        Mathf::zero(self.x * other.y - self.y * other.x)
    }

    fn is_on_line_eps(&self, other: &Self, epsilon: f32) -> bool {
        Mathf::zero_tol(self.x * other.y - self.y * other.x, epsilon)
    }

    fn is_collinear_eps(&self, other: &Self, epsilon: f32) -> bool {
        self.is_on_line_eps(other, epsilon) && self.dot(other) > 0.0
    }

    fn is_collinear(&self, other: &Self) -> bool {
        self.is_on_line(other) && self.dot(other) > 0.0
    }

    fn is_collinear_opposite_eps(&self, other: &Self, epsilon: f32) -> bool {
        self.is_on_line_eps(other, epsilon) && self.dot(other) < 0.0
    }

    fn is_collinear_opposite(&self, other: &Self) -> bool {
        self.is_on_line(other) && self.dot(other) < 0.0
    }

    fn is_perpendicular(&self, vector: &Self) -> bool {
        Mathf::zero(self.dot(vector))
    }

    fn is_perpendicular_eps(&self, vector: &Self, epsilon: f32) -> bool {
        Mathf::zero_tol(self.dot(vector), epsilon)
    }

    fn has_same_direction(&self, vector: &Self) -> bool {
        self.dot(vector) > 0.0
    }

    fn has_opposite_direction(&self, vector: &Self) -> bool {
        self.dot(vector) < 0.0
    }

    fn epsilon_equals(&self, other: &Self, epsilon: f32) -> bool {
        // Java: if(abs(dx) > eps) return false; return !(abs(dy) > eps);
        if (other.x - self.x).abs() > epsilon {
            return false;
        }
        !((other.y - self.y).abs() > epsilon)
    }

    fn mul_add(&mut self, vec: &Self, scalar: f32) -> &mut Self {
        self.x += vec.x * scalar;
        self.y += vec.y * scalar;
        self
    }

    fn mul_add_v(&mut self, vec: &Self, mul_vec: &Self) -> &mut Self {
        self.x += vec.x * mul_vec.x;
        self.y += vec.y * mul_vec.y;
        self
    }

    fn set_zero(&mut self) -> &mut Self {
        self.x = 0.0;
        self.y = 0.0;
        self
    }
}

impl Position for Vec2 {
    fn get_x(&self) -> f32 {
        self.x
    }
    fn get_y(&self) -> f32 {
        self.y
    }
}

impl JavaHash for Vec2 {
    fn java_hash(&self) -> i32 {
        let prime = 31i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(float_to_int_bits(self.x));
        result = prime.wrapping_mul(result).wrapping_add(float_to_int_bits(self.y));
        result
    }
}

impl PartialEq for Vec2 {
    /// Java `equals`: compares `floatToIntBits` (so NaN == NaN and 0.0 != -0.0).
    fn eq(&self, other: &Self) -> bool {
        float_to_int_bits(self.x) == float_to_int_bits(other.x) && float_to_int_bits(self.y) == float_to_int_bits(other.y)
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use crate::rt::java::float_to_string;
        write!(f, "({},{})", float_to_string(self.x), float_to_string(self.y))
    }
}
