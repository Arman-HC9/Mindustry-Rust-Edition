// port of: Arc-160.8/arc-core/src/arc/math/Mat.java

//! A 3x3 column major matrix; useful for 2D transforms.

use std::fmt;

use super::affine2::Affine2;
use super::geom::vec2::Vec2;
use super::geom::vec3::Vec3;
use super::mathf;
use crate::rt::java::float_to_string;

pub const M00: usize = 0;
pub const M01: usize = 3;
pub const M02: usize = 6;
pub const M10: usize = 1;
pub const M11: usize = 4;
pub const M12: usize = 7;
pub const M20: usize = 2;
pub const M21: usize = 5;
pub const M22: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat {
    pub val: [f32; 9],
    tmp: [f32; 9],
}

impl Default for Mat {
    fn default() -> Self {
        Self::new()
    }
}

fn mul_arrays(mata: &mut [f32; 9], matb: &[f32; 9]) {
    let v00 = mata[M00] * matb[M00] + mata[M01] * matb[M10] + mata[M02] * matb[M20];
    let v01 = mata[M00] * matb[M01] + mata[M01] * matb[M11] + mata[M02] * matb[M21];
    let v02 = mata[M00] * matb[M02] + mata[M01] * matb[M12] + mata[M02] * matb[M22];
    let v10 = mata[M10] * matb[M00] + mata[M11] * matb[M10] + mata[M12] * matb[M20];
    let v11 = mata[M10] * matb[M01] + mata[M11] * matb[M11] + mata[M12] * matb[M21];
    let v12 = mata[M10] * matb[M02] + mata[M11] * matb[M12] + mata[M12] * matb[M22];
    let v20 = mata[M20] * matb[M00] + mata[M21] * matb[M10] + mata[M22] * matb[M20];
    let v21 = mata[M20] * matb[M01] + mata[M21] * matb[M11] + mata[M22] * matb[M21];
    let v22 = mata[M20] * matb[M02] + mata[M21] * matb[M12] + mata[M22] * matb[M22];
    mata[M00] = v00;
    mata[M10] = v10;
    mata[M20] = v20;
    mata[M01] = v01;
    mata[M11] = v11;
    mata[M21] = v21;
    mata[M02] = v02;
    mata[M12] = v12;
    mata[M22] = v22;
}

impl Mat {
    /// Creates an identity matrix.
    pub fn new() -> Self {
        let mut m = Mat { val: [0.0; 9], tmp: [0.0; 9] };
        m.idt();
        m
    }

    /// `Mat(float[] values)`
    pub fn from_values(values: &[f32]) -> Self {
        let mut m = Mat { val: [0.0; 9], tmp: [0.0; 9] };
        m.set_values(values);
        m
    }

    /// Sets this matrix to an orthographic projection.
    pub fn set_ortho(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        let right = x + width;
        let top = y + height;
        let x_orth = 2.0 / (right - x);
        let y_orth = 2.0 / (top - y);
        let tx = -(right + x) / (right - x);
        let ty = -(top + y) / (top - y);
        self.val[M00] = x_orth;
        self.val[M11] = y_orth;
        self.val[M02] = tx;
        self.val[M12] = ty;
        self.val[M22] = 1.0;
        self
    }

    /// Sets this matrix to the identity matrix.
    pub fn idt(&mut self) -> &mut Self {
        let val = &mut self.val;
        val[M00] = 1.0;
        val[M10] = 0.0;
        val[M20] = 0.0;
        val[M01] = 0.0;
        val[M11] = 1.0;
        val[M21] = 0.0;
        val[M02] = 0.0;
        val[M12] = 0.0;
        val[M22] = 1.0;
        self
    }

    /// Postmultiplies this matrix with the provided matrix (A = A * B).
    pub fn mul(&mut self, m: &Mat) -> &mut Self {
        let mv = m.val;
        mul_arrays(&mut self.val, &mv);
        self
    }

    /// Premultiplies this matrix with the provided matrix (A = B * A).
    pub fn mul_left(&mut self, m: &Mat) -> &mut Self {
        let mut a = m.val;
        mul_arrays(&mut a, &self.val);
        self.val = a;
        self
    }

    /// Sets this matrix to a rotation matrix (degrees, counter-clockwise).
    pub fn set_to_rotation(&mut self, degrees: f32) -> &mut Self {
        self.set_to_rotation_rad(mathf::degreesToRadians * degrees)
    }

    pub fn set_to_rotation_rad(&mut self, radians: f32) -> &mut Self {
        let cos = crate::rt::fdlibm::cos(radians as f64) as f32;
        let sin = crate::rt::fdlibm::sin(radians as f64) as f32;
        let val = &mut self.val;
        val[M00] = cos;
        val[M10] = sin;
        val[M20] = 0.0;
        val[M01] = -sin;
        val[M11] = cos;
        val[M21] = 0.0;
        val[M02] = 0.0;
        val[M12] = 0.0;
        val[M22] = 1.0;
        self
    }

    /// `setToRotation(Vec3 axis, float degrees)`
    pub fn set_to_rotation_axis(&mut self, axis: &Vec3, degrees: f32) -> &mut Self {
        self.set_to_rotation_axis_cs(axis, mathf::Mathf::cos_deg(degrees), mathf::Mathf::sin_deg(degrees))
    }

    /// `setToRotation(Vec3 axis, float cos, float sin)`
    pub fn set_to_rotation_axis_cs(&mut self, axis: &Vec3, cos: f32, sin: f32) -> &mut Self {
        let val = &mut self.val;
        let oc = 1.0 - cos;
        val[M00] = oc * axis.x * axis.x + cos;
        val[M10] = oc * axis.x * axis.y - axis.z * sin;
        val[M20] = oc * axis.z * axis.x + axis.y * sin;
        val[M01] = oc * axis.x * axis.y + axis.z * sin;
        val[M11] = oc * axis.y * axis.y + cos;
        val[M21] = oc * axis.y * axis.z - axis.x * sin;
        val[M02] = oc * axis.z * axis.x - axis.y * sin;
        val[M12] = oc * axis.y * axis.z + axis.x * sin;
        val[M22] = oc * axis.z * axis.z + cos;
        self
    }

    /// `setToTranslation(float x, float y)`
    pub fn set_to_translation(&mut self, x: f32, y: f32) -> &mut Self {
        let val = &mut self.val;
        val[M00] = 1.0;
        val[M10] = 0.0;
        val[M20] = 0.0;
        val[M01] = 0.0;
        val[M11] = 1.0;
        val[M21] = 0.0;
        val[M02] = x;
        val[M12] = y;
        val[M22] = 1.0;
        self
    }

    /// `setToTranslation(Vec2 translation)`
    pub fn set_to_translation_v(&mut self, translation: &Vec2) -> &mut Self {
        self.set_to_translation(translation.x, translation.y)
    }

    /// `setToScaling(float scaleX, float scaleY)`
    pub fn set_to_scaling(&mut self, scale_x: f32, scale_y: f32) -> &mut Self {
        let val = &mut self.val;
        val[M00] = scale_x;
        val[M10] = 0.0;
        val[M20] = 0.0;
        val[M01] = 0.0;
        val[M11] = scale_y;
        val[M21] = 0.0;
        val[M02] = 0.0;
        val[M12] = 0.0;
        val[M22] = 1.0;
        self
    }

    /// `setToScaling(Vec2 scale)`
    pub fn set_to_scaling_v(&mut self, scale: &Vec2) -> &mut Self {
        self.set_to_scaling(scale.x, scale.y)
    }

    /// The determinant of this matrix.
    pub fn det(&self) -> f32 {
        let val = &self.val;
        val[M00] * val[M11] * val[M22] + val[M01] * val[M12] * val[M20] + val[M02] * val[M10] * val[M21]
            - val[M00] * val[M12] * val[M21]
            - val[M01] * val[M10] * val[M22]
            - val[M02] * val[M11] * val[M20]
    }

    /// Inverts this matrix. Panics (ArcRuntimeException) if the matrix is singular.
    pub fn inv(&mut self) -> &mut Self {
        let det = self.det();
        if det == 0.0 {
            panic!("ArcRuntimeException: Can't invert a singular matrix");
        }
        let inv_det = 1.0 / det;
        let val = self.val;
        let tmp = &mut self.tmp;
        tmp[M00] = val[M11] * val[M22] - val[M21] * val[M12];
        tmp[M10] = val[M20] * val[M12] - val[M10] * val[M22];
        tmp[M20] = val[M10] * val[M21] - val[M20] * val[M11];
        tmp[M01] = val[M21] * val[M02] - val[M01] * val[M22];
        tmp[M11] = val[M00] * val[M22] - val[M20] * val[M02];
        tmp[M21] = val[M20] * val[M01] - val[M00] * val[M21];
        tmp[M02] = val[M01] * val[M12] - val[M11] * val[M02];
        tmp[M12] = val[M10] * val[M02] - val[M00] * val[M12];
        tmp[M22] = val[M00] * val[M11] - val[M10] * val[M01];
        for i in [M00, M10, M20, M01, M11, M21, M02, M12, M22] {
            self.val[i] = inv_det * self.tmp[i];
        }
        self
    }

    /// `set(Mat mat)`
    pub fn set(&mut self, mat: &Mat) -> &mut Self {
        self.val = mat.val;
        self
    }

    /// `set(Affine2 affine)`
    pub fn set_affine(&mut self, affine: &Affine2) -> &mut Self {
        let val = &mut self.val;
        val[M00] = affine.m00;
        val[M10] = affine.m10;
        val[M20] = 0.0;
        val[M01] = affine.m01;
        val[M11] = affine.m11;
        val[M21] = 0.0;
        val[M02] = affine.m02;
        val[M12] = affine.m12;
        val[M22] = 1.0;
        self
    }

    /// `set(float[] values)`
    pub fn set_values(&mut self, values: &[f32]) -> &mut Self {
        self.val.copy_from_slice(&values[..9]);
        self
    }

    /// `trn(Vec2 vector)`
    pub fn trn_v(&mut self, vector: &Vec2) -> &mut Self {
        self.val[M02] += vector.x;
        self.val[M12] += vector.y;
        self
    }

    /// `trn(float x, float y)`
    pub fn trn(&mut self, x: f32, y: f32) -> &mut Self {
        self.val[M02] += x;
        self.val[M12] += y;
        self
    }

    /// `trn(Vec3 vector)`
    pub fn trn_v3(&mut self, vector: &Vec3) -> &mut Self {
        self.val[M02] += vector.x;
        self.val[M12] += vector.y;
        self
    }

    /// Postmultiplies this matrix by a translation matrix.
    pub fn translate(&mut self, x: f32, y: f32) -> &mut Self {
        let tmp = &mut self.tmp;
        tmp[M00] = 1.0;
        tmp[M10] = 0.0;
        tmp[M20] = 0.0;
        tmp[M01] = 0.0;
        tmp[M11] = 1.0;
        tmp[M21] = 0.0;
        tmp[M02] = x;
        tmp[M12] = y;
        tmp[M22] = 1.0;
        let t = self.tmp;
        mul_arrays(&mut self.val, &t);
        self
    }

    /// `translate(Vec2 translation)`
    pub fn translate_v(&mut self, translation: &Vec2) -> &mut Self {
        self.translate(translation.x, translation.y)
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix (degrees).
    pub fn rotate(&mut self, degrees: f32) -> &mut Self {
        self.rotate_rad(mathf::degreesToRadians * degrees)
    }

    pub fn rotate_rad(&mut self, radians: f32) -> &mut Self {
        if radians == 0.0 {
            return self;
        }
        let cos = crate::rt::fdlibm::cos(radians as f64) as f32;
        let sin = crate::rt::fdlibm::sin(radians as f64) as f32;
        let tmp = &mut self.tmp;
        tmp[M00] = cos;
        tmp[M10] = sin;
        tmp[M20] = 0.0;
        tmp[M01] = -sin;
        tmp[M11] = cos;
        tmp[M21] = 0.0;
        tmp[M02] = 0.0;
        tmp[M12] = 0.0;
        tmp[M22] = 1.0;
        let t = self.tmp;
        mul_arrays(&mut self.val, &t);
        self
    }

    /// Postmultiplies this matrix with a scale matrix.
    pub fn scale(&mut self, scale_x: f32, scale_y: f32) -> &mut Self {
        let tmp = &mut self.tmp;
        tmp[M00] = scale_x;
        tmp[M10] = 0.0;
        tmp[M20] = 0.0;
        tmp[M01] = 0.0;
        tmp[M11] = scale_y;
        tmp[M21] = 0.0;
        tmp[M02] = 0.0;
        tmp[M12] = 0.0;
        tmp[M22] = 1.0;
        let t = self.tmp;
        mul_arrays(&mut self.val, &t);
        self
    }

    /// `scale(Vec2 scale)`
    pub fn scale_v(&mut self, scale: &Vec2) -> &mut Self {
        self.scale(scale.x, scale.y)
    }

    pub fn get_values(&mut self) -> &mut [f32; 9] {
        &mut self.val
    }

    pub fn get_translation(&self, position: &mut Vec2) -> Vec2 {
        position.x = self.val[M02];
        position.y = self.val[M12];
        *position
    }

    pub fn get_scale(&self, scale: &mut Vec2) -> Vec2 {
        let val = &self.val;
        scale.x = ((val[M00] * val[M00] + val[M01] * val[M01]) as f64).sqrt() as f32;
        scale.y = ((val[M10] * val[M10] + val[M11] * val[M11]) as f64).sqrt() as f32;
        *scale
    }

    pub fn get_rotation(&self) -> f32 {
        mathf::radiansToDegrees * crate::rt::fdlibm::atan2(self.val[M10] as f64, self.val[M00] as f64) as f32
    }

    pub fn get_rotation_rad(&self) -> f32 {
        crate::rt::fdlibm::atan2(self.val[M10] as f64, self.val[M00] as f64) as f32
    }

    /// Scale the matrix in both x and y components by the scalar value.
    pub fn scl(&mut self, scale: f32) -> &mut Self {
        self.val[M00] *= scale;
        self.val[M11] *= scale;
        self
    }

    /// `scl(Vec2 scale)`
    pub fn scl_v(&mut self, scale: &Vec2) -> &mut Self {
        self.val[M00] *= scale.x;
        self.val[M11] *= scale.y;
        self
    }

    /// `scl(Vec3 scale)`
    pub fn scl_v3(&mut self, scale: &Vec3) -> &mut Self {
        self.val[M00] *= scale.x;
        self.val[M11] *= scale.y;
        self
    }

    /// Transposes the current matrix.
    pub fn transpose(&mut self) -> &mut Self {
        let val = &mut self.val;
        let v01 = val[M10];
        let v02 = val[M20];
        let v10 = val[M01];
        let v12 = val[M21];
        let v20 = val[M02];
        let v21 = val[M12];
        val[M01] = v01;
        val[M02] = v02;
        val[M10] = v10;
        val[M12] = v12;
        val[M20] = v20;
        val[M21] = v21;
        self
    }
}

impl fmt::Display for Mat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = |i: usize| float_to_string(self.val[i]);
        write!(
            f,
            "[{}|{}|{}]\n[{}|{}|{}]\n[{}|{}|{}]",
            v(M00),
            v(M01),
            v(M02),
            v(M10),
            v(M11),
            v(M12),
            v(M20),
            v(M21),
            v(M22)
        )
    }
}
