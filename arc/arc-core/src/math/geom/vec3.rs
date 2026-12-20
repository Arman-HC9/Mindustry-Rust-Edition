// port of: Arc-160.8/arc-core/src/arc/math/geom/Vec3.java

//! Encapsulates a 3D vector. Allows chaining operations by returning a reference to itself.

use std::fmt;

use super::vec2::Vec2;
use super::vector::Vector;
use crate::math::interp::Interp;
use crate::math::mat::{self, Mat};
use crate::math::mathf::{self, Mathf};
use crate::math::rand::Rand;
use crate::rt::java::{float_to_int_bits, float_to_string, JavaHash};

#[derive(Clone, Copy, Default, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const X: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };
    pub const Zero: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }

    /// `Vec3(double x, double y, double z)`
    pub fn from_doubles(x: f64, y: f64, z: f64) -> Self {
        Vec3::new(x as f32, y as f32, z as f32)
    }

    /// `Vec3(float[] values)`
    pub fn from_array(values: &[f32]) -> Self {
        Vec3::new(values[0], values[1], values[2])
    }

    /// `Vec3(Vec2 vector, float z)`
    pub fn from_vec2(vector: &Vec2, z: f32) -> Self {
        Vec3::new(vector.x, vector.y, z)
    }

    /// `static len(float x, float y, float z)`
    pub fn len_of(x: f32, y: f32, z: f32) -> f32 {
        ((x * x + y * y + z * z) as f64).sqrt() as f32
    }

    /// `static len2(float x, float y, float z)`
    pub fn len2_of(x: f32, y: f32, z: f32) -> f32 {
        x * x + y * y + z * z
    }

    /// `static dst(x1, y1, z1, x2, y2, z2)`
    pub fn dst_of(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) -> f32 {
        let a = x2 - x1;
        let b = y2 - y1;
        let c = z2 - z1;
        ((a * a + b * b + c * c) as f64).sqrt() as f32
    }

    /// `static dst2(x1, y1, z1, x2, y2, z2)`
    pub fn dst2_of(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) -> f32 {
        let a = x2 - x1;
        let b = y2 - y1;
        let c = z2 - z1;
        a * a + b * b + c * c
    }

    /// `static dot(x1, y1, z1, x2, y2, z2)`
    pub fn dot_of(x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) -> f32 {
        x1 * x2 + y1 * y2 + z1 * z2
    }

    /// `set(float x, float y, float z)`
    pub fn set_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self.z = z;
        self
    }

    /// `set(float[] values)`
    pub fn set_array(&mut self, values: &[f32]) -> &mut Self {
        self.set_xyz(values[0], values[1], values[2])
    }

    /// `set(float[] values, int offset)`
    pub fn set_array_offset(&mut self, values: &[f32], offset: usize) -> &mut Self {
        self.set_xyz(values[offset], values[offset + 1], values[offset + 2])
    }

    /// `set(Vec2 vector, float z)`
    pub fn set_vec2(&mut self, vector: &Vec2, z: f32) -> &mut Self {
        self.set_xyz(vector.x, vector.y, z)
    }

    pub fn set_from_spherical(&mut self, azimuthal_angle: f32, polar_angle: f32) -> &mut Self {
        let cos_polar = Mathf::cos(polar_angle);
        let sin_polar = Mathf::sin(polar_angle);
        let cos_azim = Mathf::cos(azimuthal_angle);
        let sin_azim = Mathf::sin(azimuthal_angle);
        self.set_xyz(cos_azim * sin_polar, sin_azim * sin_polar, cos_polar)
    }

    /// `setToRandomDirection(Rand rand)`
    pub fn set_to_random_direction_with(&mut self, rand: &mut Rand) -> &mut Self {
        let u = rand.random(1.0);
        let v = rand.random(1.0);
        let theta = mathf::PI2 * u; // azimuthal angle
        let phi = crate::rt::fdlibm::acos((2.0 * v - 1.0) as f64) as f32; // polar angle
        self.set_from_spherical(theta, phi)
    }

    /// `cpy(Vec3 dest)`
    pub fn cpy_into(&self, dest: &mut Vec3) -> Vec3 {
        *dest.set(self)
    }

    /// `add(Vec3 vector, float scale)`
    pub fn add_scl(&mut self, vector: &Vec3, scale: f32) -> &mut Self {
        self.add_xyz(vector.x * scale, vector.y * scale, vector.z * scale)
    }

    /// `sub(Vec3 vector, float scale)`
    pub fn sub_scl(&mut self, vector: &Vec3, scale: f32) -> &mut Self {
        self.sub_xyz(vector.x * scale, vector.y * scale, vector.z * scale)
    }

    /// `add(float x, float y, float z)`
    pub fn add_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        let (a, b, c) = (self.x + x, self.y + y, self.z + z);
        self.set_xyz(a, b, c)
    }

    /// `add(float values)`
    pub fn add_all(&mut self, values: f32) -> &mut Self {
        let (a, b, c) = (self.x + values, self.y + values, self.z + values);
        self.set_xyz(a, b, c)
    }

    /// `sub(float x, float y, float z)`
    pub fn sub_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        let (a, b, c) = (self.x - x, self.y - y, self.z - z);
        self.set_xyz(a, b, c)
    }

    /// `sub(float value)`
    pub fn sub_all(&mut self, value: f32) -> &mut Self {
        let (a, b, c) = (self.x - value, self.y - value, self.z - value);
        self.set_xyz(a, b, c)
    }

    /// `scl(float vx, float vy, float vz)`
    pub fn scl_xyz(&mut self, vx: f32, vy: f32, vz: f32) -> &mut Self {
        let (a, b, c) = (self.x * vx, self.y * vy, self.z * vz);
        self.set_xyz(a, b, c)
    }

    /// Exact equality of components.
    pub fn idt(&self, vector: &Vec3) -> bool {
        self.x == vector.x && self.y == vector.y && self.z == vector.z
    }

    /// `dst(float x, float y, float z)`
    pub fn dst_xyz(&self, x: f32, y: f32, z: f32) -> f32 {
        let a = x - self.x;
        let b = y - self.y;
        let c = z - self.z;
        ((a * a + b * b + c * c) as f64).sqrt() as f32
    }

    /// `dst2(float x, float y, float z)`
    pub fn dst2_xyz(&self, x: f32, y: f32, z: f32) -> f32 {
        let a = x - self.x;
        let b = y - self.y;
        let c = z - self.z;
        a * a + b * b + c * c
    }

    pub fn within(&self, v: &Vec3, dst: f32) -> bool {
        self.dst2(v) < dst * dst
    }

    pub fn angle_rad(&self, vector: &Vec3) -> f32 {
        let l = self.len();
        let l2 = vector.len();
        crate::rt::fdlibm::acos(Self::dot_of(
            self.x / l,
            self.y / l,
            self.z / l,
            vector.x / l2,
            vector.y / l2,
            vector.z / l2,
        ) as f64) as f32
    }

    pub fn angle(&self, vector: &Vec3) -> f32 {
        self.angle_rad(vector) * mathf::radDeg
    }

    /// `dot(float x, float y, float z)`
    pub fn dot_xyz(&self, x: f32, y: f32, z: f32) -> f32 {
        self.x * x + self.y * y + self.z * z
    }

    /// Sets this vector to the cross product between it and the other vector.
    pub fn crs(&mut self, vector: &Vec3) -> &mut Self {
        let (x, y, z) = (self.x, self.y, self.z);
        self.set_xyz(y * vector.z - z * vector.y, z * vector.x - x * vector.z, x * vector.y - y * vector.x)
    }

    /// `crs(float x, float y, float z)`
    pub fn crs_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        let (sx, sy, sz) = (self.x, self.y, self.z);
        self.set_xyz(sy * z - sz * y, sz * x - sx * z, sx * y - sy * x)
    }

    /// Left-multiplies the vector by the given 4x3 column major matrix.
    pub fn mul4x3(&mut self, matrix: &[f32]) -> &mut Self {
        let (x, y, z) = (self.x, self.y, self.z);
        self.set_xyz(
            x * matrix[0] + y * matrix[3] + z * matrix[6] + matrix[9],
            x * matrix[1] + y * matrix[4] + z * matrix[7] + matrix[10],
            x * matrix[2] + y * matrix[5] + z * matrix[8] + matrix[11],
        )
    }

    /// Left-multiplies the vector by the given matrix.
    pub fn mul(&mut self, matrix: &Mat) -> &mut Self {
        let l = &matrix.val;
        let (x, y, z) = (self.x, self.y, self.z);
        self.set_xyz(
            x * l[mat::M00] + y * l[mat::M01] + z * l[mat::M02],
            x * l[mat::M10] + y * l[mat::M11] + z * l[mat::M12],
            x * l[mat::M20] + y * l[mat::M21] + z * l[mat::M22],
        )
    }

    /// Multiplies the vector by the transpose of the given matrix.
    pub fn tra_mul(&mut self, matrix: &Mat) -> &mut Self {
        let l = &matrix.val;
        let (x, y, z) = (self.x, self.y, self.z);
        self.set_xyz(
            x * l[mat::M00] + y * l[mat::M10] + z * l[mat::M20],
            x * l[mat::M01] + y * l[mat::M11] + z * l[mat::M21],
            x * l[mat::M02] + y * l[mat::M12] + z * l[mat::M22],
        )
    }

    /// Rotates this vector by the given angle in degrees around the given axis.
    pub fn rotate(&mut self, axis: &Vec3, degrees: f32) -> &mut Self {
        let mut tmp_mat = Mat::new();
        tmp_mat.set_to_rotation_axis(axis, degrees);
        self.mul(&tmp_mat)
    }

    /// Spherically interpolates between this vector and the target vector by alpha.
    pub fn slerp(&mut self, target: &Vec3, alpha: f32) -> &mut Self {
        let dot = self.dot(target);
        if dot as f64 > 0.9995 || (dot as f64) < -0.9995 {
            return self.lerp(target, alpha);
        }
        let theta0 = crate::rt::fdlibm::acos(dot as f64) as f32;
        let theta = theta0 * alpha;
        let st = crate::rt::fdlibm::sin(theta as f64) as f32;
        let tx = target.x - self.x * dot;
        let ty = target.y - self.y * dot;
        let tz = target.z - self.z * dot;
        let l2 = tx * tx + ty * ty + tz * tz;
        let dl = st * (if l2 < 0.0001 { 1.0 } else { 1.0 / (l2 as f64).sqrt() as f32 });
        self.scl(crate::rt::fdlibm::cos(theta as f64) as f32).add_xyz(tx * dl, ty * dl, tz * dl).nor()
    }

    /// Sets this from "(x,y,z)". Panics (ArcRuntimeException) if malformed.
    pub fn from_string(&mut self, v: &str) -> &mut Self {
        let chars: Vec<char> = v.chars().collect();
        let find = |from: usize| chars.iter().skip(from).position(|c| *c == ',').map(|p| p + from);
        if chars.len() >= 2 {
            if let (Some(s0), true) = (find(1), true) {
                if let Some(s1) = find(s0 + 1) {
                    if chars[0] == '(' && *chars.last().unwrap() == ')' {
                        let part = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
                        if let (Ok(x), Ok(y), Ok(z)) = (
                            crate::rt::java::parse_float(&part(1, s0)),
                            crate::rt::java::parse_float(&part(s0 + 1, s1)),
                            crate::rt::java::parse_float(&part(s1 + 1, chars.len() - 1)),
                        ) {
                            return self.set_xyz(x, y, z);
                        }
                    }
                }
            }
        }
        panic!("ArcRuntimeException: Malformed Vec3: {v}");
    }

    /// `epsilonEquals(float x, float y, float z, float epsilon)`
    pub fn epsilon_equals_xyz(&self, x: f32, y: f32, z: f32, epsilon: f32) -> bool {
        if (x - self.x).abs() > epsilon {
            return false;
        }
        if (y - self.y).abs() > epsilon {
            return false;
        }
        !((z - self.z).abs() > epsilon)
    }

    /// `epsilonEquals(Vec3 other)`
    pub fn epsilon_equals_default(&self, other: &Vec3) -> bool {
        self.epsilon_equals(other, mathf::FLOAT_ROUNDING_ERROR)
    }

    /// `epsilonEquals(float x, float y, float z)`
    pub fn epsilon_equals_xyz_default(&self, x: f32, y: f32, z: f32) -> bool {
        self.epsilon_equals_xyz(x, y, z, mathf::FLOAT_ROUNDING_ERROR)
    }
}

impl Vector for Vec3 {
    fn cpy(&self) -> Self {
        *self
    }

    fn len(&self) -> f32 {
        ((self.x * self.x + self.y * self.y + self.z * self.z) as f64).sqrt() as f32
    }

    fn len2(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    fn limit(&mut self, limit: f32) -> &mut Self {
        self.limit2(limit * limit)
    }

    fn limit2(&mut self, limit2: f32) -> &mut Self {
        let len2 = self.len2();
        if len2 > limit2 {
            self.scl(((limit2 / len2) as f64).sqrt() as f32);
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

    fn set(&mut self, vector: &Self) -> &mut Self {
        self.set_xyz(vector.x, vector.y, vector.z)
    }

    fn sub(&mut self, a_vec: &Self) -> &mut Self {
        self.sub_xyz(a_vec.x, a_vec.y, a_vec.z)
    }

    fn nor(&mut self) -> &mut Self {
        let len2 = self.len2();
        if len2 == 0.0 || len2 == 1.0 {
            return self;
        }
        self.scl(1.0 / (len2 as f64).sqrt() as f32)
    }

    fn add(&mut self, vector: &Self) -> &mut Self {
        self.add_xyz(vector.x, vector.y, vector.z)
    }

    fn dot(&self, vector: &Self) -> f32 {
        self.x * vector.x + self.y * vector.y + self.z * vector.z
    }

    fn scl(&mut self, scalar: f32) -> &mut Self {
        let (a, b, c) = (self.x * scalar, self.y * scalar, self.z * scalar);
        self.set_xyz(a, b, c)
    }

    fn scl_v(&mut self, other: &Self) -> &mut Self {
        let (a, b, c) = (self.x * other.x, self.y * other.y, self.z * other.z);
        self.set_xyz(a, b, c)
    }

    fn div(&mut self, other: &Self) -> &mut Self {
        self.x /= other.x;
        self.y /= other.y;
        self.z /= other.z;
        self
    }

    fn dst(&self, vector: &Self) -> f32 {
        let a = vector.x - self.x;
        let b = vector.y - self.y;
        let c = vector.z - self.z;
        ((a * a + b * b + c * c) as f64).sqrt() as f32
    }

    fn dst2(&self, point: &Self) -> f32 {
        let a = point.x - self.x;
        let b = point.y - self.y;
        let c = point.z - self.z;
        a * a + b * b + c * c
    }

    fn lerp(&mut self, target: &Self, alpha: f32) -> &mut Self {
        self.x += alpha * (target.x - self.x);
        self.y += alpha * (target.y - self.y);
        self.z += alpha * (target.z - self.z);
        self
    }

    fn interpolate(&mut self, target: &Self, alpha: f32, interpolator: &dyn Interp) -> &mut Self {
        self.lerp(target, interpolator.apply_range(0.0, 1.0, alpha))
    }

    fn set_to_random_direction(&mut self) -> &mut Self {
        let r = Mathf::rand();
        self.set_to_random_direction_with(r)
    }

    fn is_unit(&self) -> bool {
        self.is_unit_margin(0.000000001)
    }

    fn is_unit_margin(&self, margin: f32) -> bool {
        (self.len2() - 1.0).abs() < margin
    }

    fn is_zero(&self) -> bool {
        self.x == 0.0 && self.y == 0.0 && self.z == 0.0
    }

    fn is_zero_margin(&self, margin: f32) -> bool {
        self.len2() < margin
    }

    fn is_on_line_eps(&self, other: &Self, epsilon: f32) -> bool {
        Self::len2_of(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        ) <= epsilon
    }

    fn is_on_line(&self, other: &Self) -> bool {
        self.is_on_line_eps(other, mathf::FLOAT_ROUNDING_ERROR)
    }

    fn is_collinear_eps(&self, other: &Self, epsilon: f32) -> bool {
        self.is_on_line_eps(other, epsilon) && self.has_same_direction(other)
    }

    fn is_collinear(&self, other: &Self) -> bool {
        self.is_on_line(other) && self.has_same_direction(other)
    }

    fn is_collinear_opposite_eps(&self, other: &Self, epsilon: f32) -> bool {
        self.is_on_line_eps(other, epsilon) && self.has_opposite_direction(other)
    }

    fn is_collinear_opposite(&self, other: &Self) -> bool {
        self.is_on_line(other) && self.has_opposite_direction(other)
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
        if (other.x - self.x).abs() > epsilon {
            return false;
        }
        if (other.y - self.y).abs() > epsilon {
            return false;
        }
        !((other.z - self.z).abs() > epsilon)
    }

    fn mul_add(&mut self, vec: &Self, scalar: f32) -> &mut Self {
        self.x += vec.x * scalar;
        self.y += vec.y * scalar;
        self.z += vec.z * scalar;
        self
    }

    fn mul_add_v(&mut self, vec: &Self, mul_vec: &Self) -> &mut Self {
        self.x += vec.x * mul_vec.x;
        self.y += vec.y * mul_vec.y;
        self.z += vec.z * mul_vec.z;
        self
    }

    fn set_zero(&mut self) -> &mut Self {
        self.x = 0.0;
        self.y = 0.0;
        self.z = 0.0;
        self
    }
}

impl JavaHash for Vec3 {
    fn java_hash(&self) -> i32 {
        let prime = 31i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(float_to_int_bits(self.x));
        result = prime.wrapping_mul(result).wrapping_add(float_to_int_bits(self.y));
        result = prime.wrapping_mul(result).wrapping_add(float_to_int_bits(self.z));
        result
    }
}

impl PartialEq for Vec3 {
    fn eq(&self, other: &Self) -> bool {
        float_to_int_bits(self.x) == float_to_int_bits(other.x)
            && float_to_int_bits(self.y) == float_to_int_bits(other.y)
            && float_to_int_bits(self.z) == float_to_int_bits(other.z)
    }
}

impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{},{})", float_to_string(self.x), float_to_string(self.y), float_to_string(self.z))
    }
}
