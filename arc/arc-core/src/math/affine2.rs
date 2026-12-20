// port of: Arc-160.8/arc-core/src/arc/math/Affine2.java

//! A specialized 3x3 matrix that can represent sequences of 2D translations, scales, flips, rotations, and shears.

use std::fmt;

use super::geom::vec2::Vec2;
use super::mat::{self, Mat};
use super::mathf::Mathf;
use crate::rt::java::float_to_string;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine2 {
    pub m00: f32,
    pub m01: f32,
    pub m02: f32,
    pub m10: f32,
    pub m11: f32,
    pub m12: f32,
}

impl Default for Affine2 {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! set6 {
    ($s:ident, $a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr) => {{
        let (a, b, c, d, e, f) = ($a, $b, $c, $d, $e, $f);
        $s.m00 = a;
        $s.m01 = b;
        $s.m02 = c;
        $s.m10 = d;
        $s.m11 = e;
        $s.m12 = f;
    }};
}

impl Affine2 {
    /// Constructs an identity matrix.
    pub const fn new() -> Self {
        Affine2 { m00: 1.0, m01: 0.0, m02: 0.0, m10: 0.0, m11: 1.0, m12: 0.0 }
    }

    pub fn idt(&mut self) -> &mut Self {
        set6!(self, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0);
        self
    }

    /// `set(Affine2 other)`
    pub fn set(&mut self, other: &Affine2) -> &mut Self {
        *self = *other;
        self
    }

    /// `set(Mat matrix)`
    pub fn set_mat(&mut self, matrix: &Mat) -> &mut Self {
        let o = &matrix.val;
        set6!(self, o[mat::M00], o[mat::M01], o[mat::M02], o[mat::M10], o[mat::M11], o[mat::M12]);
        self
    }

    pub fn set_to_translation(&mut self, x: f32, y: f32) -> &mut Self {
        set6!(self, 1.0, 0.0, x, 0.0, 1.0, y);
        self
    }

    /// `setToTranslation(Vec2 trn)`
    pub fn set_to_translation_v(&mut self, trn: &Vec2) -> &mut Self {
        self.set_to_translation(trn.x, trn.y)
    }

    pub fn set_to_scaling(&mut self, scale_x: f32, scale_y: f32) -> &mut Self {
        set6!(self, scale_x, 0.0, 0.0, 0.0, scale_y, 0.0);
        self
    }

    /// `setToScaling(Vec2 scale)`
    pub fn set_to_scaling_v(&mut self, scale: &Vec2) -> &mut Self {
        self.set_to_scaling(scale.x, scale.y)
    }

    /// `setToRotation(float degrees)`
    pub fn set_to_rotation(&mut self, degrees: f32) -> &mut Self {
        let cos = Mathf::cos_deg(degrees);
        let sin = Mathf::sin_deg(degrees);
        set6!(self, cos, -sin, 0.0, sin, cos, 0.0);
        self
    }

    pub fn set_to_rotation_rad(&mut self, radians: f32) -> &mut Self {
        let cos = Mathf::cos(radians);
        let sin = Mathf::sin(radians);
        set6!(self, cos, -sin, 0.0, sin, cos, 0.0);
        self
    }

    /// `setToRotation(float cos, float sin)`
    pub fn set_to_rotation_cs(&mut self, cos: f32, sin: f32) -> &mut Self {
        set6!(self, cos, -sin, 0.0, sin, cos, 0.0);
        self
    }

    pub fn set_to_shearing(&mut self, shear_x: f32, shear_y: f32) -> &mut Self {
        set6!(self, 1.0, shear_x, 0.0, shear_y, 1.0, 0.0);
        self
    }

    /// `setToShearing(Vec2 shear)`
    pub fn set_to_shearing_v(&mut self, shear: &Vec2) -> &mut Self {
        self.set_to_shearing(shear.x, shear.y)
    }

    pub fn set_to_trn_rot_scl(&mut self, x: f32, y: f32, degrees: f32, scale_x: f32, scale_y: f32) -> &mut Self {
        self.m02 = x;
        self.m12 = y;
        if degrees == 0.0 {
            self.m00 = scale_x;
            self.m01 = 0.0;
            self.m10 = 0.0;
            self.m11 = scale_y;
        } else {
            let sin = Mathf::sin_deg(degrees);
            let cos = Mathf::cos_deg(degrees);
            self.m00 = cos * scale_x;
            self.m01 = -sin * scale_y;
            self.m10 = sin * scale_x;
            self.m11 = cos * scale_y;
        }
        self
    }

    /// `setToTrnRotScl(Vec2 trn, float degrees, Vec2 scale)`
    pub fn set_to_trn_rot_scl_v(&mut self, trn: &Vec2, degrees: f32, scale: &Vec2) -> &mut Self {
        self.set_to_trn_rot_scl(trn.x, trn.y, degrees, scale.x, scale.y)
    }

    pub fn set_to_trn_rot_rad_scl(&mut self, x: f32, y: f32, radians: f32, scale_x: f32, scale_y: f32) -> &mut Self {
        self.m02 = x;
        self.m12 = y;
        if radians == 0.0 {
            self.m00 = scale_x;
            self.m01 = 0.0;
            self.m10 = 0.0;
            self.m11 = scale_y;
        } else {
            let sin = Mathf::sin(radians);
            let cos = Mathf::cos(radians);
            self.m00 = cos * scale_x;
            self.m01 = -sin * scale_y;
            self.m10 = sin * scale_x;
            self.m11 = cos * scale_y;
        }
        self
    }

    /// `setToTrnRotRadScl(Vec2 trn, float radians, Vec2 scale)`
    pub fn set_to_trn_rot_rad_scl_v(&mut self, trn: &Vec2, radians: f32, scale: &Vec2) -> &mut Self {
        self.set_to_trn_rot_rad_scl(trn.x, trn.y, radians, scale.x, scale.y)
    }

    pub fn set_to_trn_scl(&mut self, x: f32, y: f32, scale_x: f32, scale_y: f32) -> &mut Self {
        set6!(self, scale_x, 0.0, x, 0.0, scale_y, y);
        self
    }

    /// `setToTrnScl(Vec2 trn, Vec2 scale)`
    pub fn set_to_trn_scl_v(&mut self, trn: &Vec2, scale: &Vec2) -> &mut Self {
        self.set_to_trn_scl(trn.x, trn.y, scale.x, scale.y)
    }

    /// Sets this matrix to the product of two matrices.
    pub fn set_to_product(&mut self, l: &Affine2, r: &Affine2) -> &mut Self {
        set6!(
            self,
            l.m00 * r.m00 + l.m01 * r.m10,
            l.m00 * r.m01 + l.m01 * r.m11,
            l.m00 * r.m02 + l.m01 * r.m12 + l.m02,
            l.m10 * r.m00 + l.m11 * r.m10,
            l.m10 * r.m01 + l.m11 * r.m11,
            l.m10 * r.m02 + l.m11 * r.m12 + l.m12
        );
        self
    }

    /// Inverts this matrix. Panics (ArcRuntimeException) if singular.
    pub fn inv(&mut self) -> &mut Self {
        let det = self.det();
        if det == 0.0 {
            panic!("ArcRuntimeException: Can't invert a singular affine matrix");
        }
        let inv_det = 1.0 / det;
        let tmp00 = self.m11;
        let tmp01 = -self.m01;
        let tmp02 = self.m01 * self.m12 - self.m11 * self.m02;
        let tmp10 = -self.m10;
        let tmp11 = self.m00;
        let tmp12 = self.m10 * self.m02 - self.m00 * self.m12;
        set6!(
            self,
            inv_det * tmp00,
            inv_det * tmp01,
            inv_det * tmp02,
            inv_det * tmp10,
            inv_det * tmp11,
            inv_det * tmp12
        );
        self
    }

    /// Postmultiplies this matrix with the provided matrix.
    pub fn mul(&mut self, other: &Affine2) -> &mut Self {
        let s = *self;
        set6!(
            self,
            s.m00 * other.m00 + s.m01 * other.m10,
            s.m00 * other.m01 + s.m01 * other.m11,
            s.m00 * other.m02 + s.m01 * other.m12 + s.m02,
            s.m10 * other.m00 + s.m11 * other.m10,
            s.m10 * other.m01 + s.m11 * other.m11,
            s.m10 * other.m02 + s.m11 * other.m12 + s.m12
        );
        self
    }

    /// Premultiplies this matrix with the provided matrix.
    pub fn pre_mul(&mut self, other: &Affine2) -> &mut Self {
        let s = *self;
        set6!(
            self,
            other.m00 * s.m00 + other.m01 * s.m10,
            other.m00 * s.m01 + other.m01 * s.m11,
            other.m00 * s.m02 + other.m01 * s.m12 + other.m02,
            other.m10 * s.m00 + other.m11 * s.m10,
            other.m10 * s.m01 + other.m11 * s.m11,
            other.m10 * s.m02 + other.m11 * s.m12 + other.m12
        );
        self
    }

    pub fn translate(&mut self, x: f32, y: f32) -> &mut Self {
        self.m02 += self.m00 * x + self.m01 * y;
        self.m12 += self.m10 * x + self.m11 * y;
        self
    }

    /// `translate(Vec2 trn)`
    pub fn translate_v(&mut self, trn: &Vec2) -> &mut Self {
        self.translate(trn.x, trn.y)
    }

    pub fn pre_translate(&mut self, x: f32, y: f32) -> &mut Self {
        self.m02 += x;
        self.m12 += y;
        self
    }

    /// `preTranslate(Vec2 trn)`
    pub fn pre_translate_v(&mut self, trn: &Vec2) -> &mut Self {
        self.pre_translate(trn.x, trn.y)
    }

    pub fn scale(&mut self, scale_x: f32, scale_y: f32) -> &mut Self {
        self.m00 *= scale_x;
        self.m01 *= scale_y;
        self.m10 *= scale_x;
        self.m11 *= scale_y;
        self
    }

    /// `scale(Vec2 scale)`
    pub fn scale_v(&mut self, scale: &Vec2) -> &mut Self {
        self.scale(scale.x, scale.y)
    }

    pub fn pre_scale(&mut self, scale_x: f32, scale_y: f32) -> &mut Self {
        self.m00 *= scale_x;
        self.m01 *= scale_x;
        self.m02 *= scale_x;
        self.m10 *= scale_y;
        self.m11 *= scale_y;
        self.m12 *= scale_y;
        self
    }

    /// `preScale(Vec2 scale)`
    pub fn pre_scale_v(&mut self, scale: &Vec2) -> &mut Self {
        self.pre_scale(scale.x, scale.y)
    }

    fn rotate_cs(&mut self, cos: f32, sin: f32) {
        let tmp00 = self.m00 * cos + self.m01 * sin;
        let tmp01 = self.m00 * -sin + self.m01 * cos;
        let tmp10 = self.m10 * cos + self.m11 * sin;
        let tmp11 = self.m10 * -sin + self.m11 * cos;
        self.m00 = tmp00;
        self.m01 = tmp01;
        self.m10 = tmp10;
        self.m11 = tmp11;
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix (degrees).
    pub fn rotate(&mut self, degrees: f32) -> &mut Self {
        if degrees == 0.0 {
            return self;
        }
        self.rotate_cs(Mathf::cos_deg(degrees), Mathf::sin_deg(degrees));
        self
    }

    pub fn rotate_rad(&mut self, radians: f32) -> &mut Self {
        if radians == 0.0 {
            return self;
        }
        self.rotate_cs(Mathf::cos(radians), Mathf::sin(radians));
        self
    }

    fn pre_rotate_cs(&mut self, cos: f32, sin: f32) {
        let s = *self;
        set6!(
            self,
            cos * s.m00 - sin * s.m10,
            cos * s.m01 - sin * s.m11,
            cos * s.m02 - sin * s.m12,
            sin * s.m00 + cos * s.m10,
            sin * s.m01 + cos * s.m11,
            sin * s.m02 + cos * s.m12
        );
    }

    /// Premultiplies this matrix with a (counter-clockwise) rotation matrix (degrees).
    pub fn pre_rotate(&mut self, degrees: f32) -> &mut Self {
        if degrees == 0.0 {
            return self;
        }
        self.pre_rotate_cs(Mathf::cos_deg(degrees), Mathf::sin_deg(degrees));
        self
    }

    pub fn pre_rotate_rad(&mut self, radians: f32) -> &mut Self {
        if radians == 0.0 {
            return self;
        }
        self.pre_rotate_cs(Mathf::cos(radians), Mathf::sin(radians));
        self
    }

    pub fn shear(&mut self, shear_x: f32, shear_y: f32) -> &mut Self {
        let mut tmp0 = self.m00 + shear_y * self.m01;
        let mut tmp1 = self.m01 + shear_x * self.m00;
        self.m00 = tmp0;
        self.m01 = tmp1;
        tmp0 = self.m10 + shear_y * self.m11;
        tmp1 = self.m11 + shear_x * self.m10;
        self.m10 = tmp0;
        self.m11 = tmp1;
        self
    }

    /// `shear(Vec2 shear)`
    pub fn shear_v(&mut self, shear: &Vec2) -> &mut Self {
        self.shear(shear.x, shear.y)
    }

    pub fn pre_shear(&mut self, shear_x: f32, shear_y: f32) -> &mut Self {
        let s = *self;
        set6!(
            self,
            s.m00 + shear_x * s.m10,
            s.m01 + shear_x * s.m11,
            s.m02 + shear_x * s.m12,
            s.m10 + shear_y * s.m00,
            s.m11 + shear_y * s.m01,
            s.m12 + shear_y * s.m02
        );
        self
    }

    /// `preShear(Vec2 shear)`
    pub fn pre_shear_v(&mut self, shear: &Vec2) -> &mut Self {
        self.pre_shear(shear.x, shear.y)
    }

    /// Calculates the determinant of the matrix.
    pub fn det(&self) -> f32 {
        self.m00 * self.m11 - self.m01 * self.m10
    }

    pub fn get_translation(&self, position: &mut Vec2) -> Vec2 {
        position.x = self.m02;
        position.y = self.m12;
        *position
    }

    pub fn is_translation(&self) -> bool {
        self.m00 == 1.0 && self.m11 == 1.0 && self.m01 == 0.0 && self.m10 == 0.0
    }

    pub fn is_idt(&self) -> bool {
        self.m00 == 1.0 && self.m02 == 0.0 && self.m12 == 0.0 && self.m11 == 1.0 && self.m01 == 0.0 && self.m10 == 0.0
    }

    /// Applies the affine transformation on a vector.
    pub fn apply_to(&self, point: &mut Vec2) {
        let x = point.x;
        let y = point.y;
        point.x = self.m00 * x + self.m01 * y + self.m02;
        point.y = self.m10 * x + self.m11 * y + self.m12;
    }
}

impl fmt::Display for Affine2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = float_to_string;
        write!(
            f,
            "[{}|{}|{}]\n[{}|{}|{}]\n[0.0|0.0|0.1]",
            s(self.m00),
            s(self.m01),
            s(self.m02),
            s(self.m10),
            s(self.m11),
            s(self.m12)
        )
    }
}
