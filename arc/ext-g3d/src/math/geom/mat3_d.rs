// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Mat3D.java

//! Encapsulates a <a href="http://en.wikipedia.org/wiki/Row-major_order#Column-major_order">column major</a> 4 by 4
//! matrix. Like the `Vec3` class it allows the chaining of methods by returning a reference to itself. For example:
//!
//! ```text
//! Mat3D mat = new Mat3D().trn(position).mul(camera.combined);
//! ```
//! @author badlogicgames@gmail.com
//!
//! Port notes: overloads are suffixed (signature in each doc comment); the static temporaries (`tmp`, `quat`, `l_vez`…)
//! are locals. The long formulas keep the Java operation order. `Math.tan` is `rt::fdlibm::tan`.

use std::fmt;

use arc_core::math::affine2::Affine2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mat::Mat;
use arc_core::math::mathf::Mathf;
use arc_core::rt::fdlibm;
use arc_core::rt::java::float_to_string;

use crate::math::geom::quat::Quat;

/// XX: Typically the unrotated X component for scaling, also the cosine of the angle when rotated on the Y and/or Z axis.
/// On Vec3 multiplication this value is multiplied with the source X component and added to the target X component.
pub const M00: usize = 0;
/// XY: Typically the negative sine of the angle when rotated on the Z axis. On Vec3 multiplication this value is
/// multiplied with the source Y component and added to the target X component.
pub const M01: usize = 4;
/// XZ: Typically the sine of the angle when rotated on the Y axis. On Vec3 multiplication this value is multiplied with
/// the source Z component and added to the target X component.
pub const M02: usize = 8;
/// XW: Typically the translation of the X component. On Vec3 multiplication this value is added to the target X component.
pub const M03: usize = 12;
/// YX: Typically the sine of the angle when rotated on the Z axis. On Vec3 multiplication this value is multiplied with
/// the source X component and added to the target Y component.
pub const M10: usize = 1;
/// YY: Typically the unrotated Y component for scaling, also the cosine of the angle when rotated on the X and/or Z axis.
/// On Vec3 multiplication this value is multiplied with the source Y component and added to the target Y component.
pub const M11: usize = 5;
/// YZ: Typically the negative sine of the angle when rotated on the X axis. On Vec3 multiplication this value is
/// multiplied with the source Z component and added to the target Y component.
pub const M12: usize = 9;
/// YW: Typically the translation of the Y component. On Vec3 multiplication this value is added to the target Y component.
pub const M13: usize = 13;
/// ZX: Typically the negative sine of the angle when rotated on the Y axis. On Vec3 multiplication this value is
/// multiplied with the source X component and added to the target Z component.
pub const M20: usize = 2;
/// ZY: Typical the sine of the angle when rotated on the X axis. On Vec3 multiplication this value is multiplied with the
/// source Y component and added to the target Z component.
pub const M21: usize = 6;
/// ZZ: Typically the unrotated Z component for scaling, also the cosine of the angle when rotated on the X and/or Y axis.
/// On Vec3 multiplication this value is multiplied with the source Z component and added to the target Z component.
pub const M22: usize = 10;
/// ZW: Typically the translation of the Z component. On Vec3 multiplication this value is added to the target Z component.
pub const M23: usize = 14;
/// WX: Typically the value zero. On Vec3 multiplication this value is ignored.
pub const M30: usize = 3;
/// WY: Typically the value zero. On Vec3 multiplication this value is ignored.
pub const M31: usize = 7;
/// WZ: Typically the value zero. On Vec3 multiplication this value is ignored.
pub const M32: usize = 11;
/// WW: Typically the value one. On Vec3 multiplication this value is ignored.
pub const M33: usize = 15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3D {
    pub val: [f32; 16],
}

impl Default for Mat3D {
    /// Constructs an identity matrix
    fn default() -> Self {
        let mut val = [0.0; 16];
        val[M00] = 1.0;
        val[M11] = 1.0;
        val[M22] = 1.0;
        val[M33] = 1.0;
        Mat3D { val }
    }
}

impl Mat3D {
    /// Constructs an identity matrix
    pub fn new() -> Self {
        Self::default()
    }

    /// Constructs a matrix from the given float array. The array must have at least 16 elements; the first 16 will be
    /// copied. (`Mat3D(float[] values)`)
    pub fn from_values(values: &[f32]) -> Self {
        let mut m = Self::default();
        m.set_values(values);
        m
    }

    /// Constructs a rotation matrix from the given `Quat`. (`Mat3D(Quat quat)`)
    pub fn from_quat(quat: &Quat) -> Self {
        let mut m = Self::default();
        m.set_quat(quat);
        m
    }

    /// Construct a matrix from the given translation, rotation and scale. (`Mat3D(Vec3 position, Quat rotation, Vec3 scale)`)
    /// @param rotation The rotation, must be normalized
    pub fn from_trs(position: &Vec3, rotation: &Quat, scale: &Vec3) -> Self {
        let mut m = Self::default();
        m.set_trs(position, rotation, scale);
        m
    }

    /// Sets the matrix to the given matrix. (`set(Mat3D matrix)`)
    pub fn set_mat(&mut self, matrix: &Mat3D) -> &mut Self {
        self.set_values(&matrix.val)
    }

    /// Sets the matrix to the given matrix as a float array. The float array must have at least 16 elements; the first 16
    /// will be copied. (`set(float[] values)`)
    pub fn set_values(&mut self, values: &[f32]) -> &mut Self {
        self.val.copy_from_slice(&values[..16]);
        self
    }

    /// Sets the matrix to a rotation matrix representing the quaternion. (`set(Quat quat)`)
    pub fn set_quat(&mut self, quat: &Quat) -> &mut Self {
        self.set_quat_xyzw(quat.x, quat.y, quat.z, quat.w)
    }

    /// Sets the matrix to a rotation matrix representing the quaternion.
    /// (`set(float quaternionX, float quaternionY, float quaternionZ, float quaternionW)`)
    pub fn set_quat_xyzw(&mut self, quaternion_x: f32, quaternion_y: f32, quaternion_z: f32, quaternion_w: f32) -> &mut Self {
        self.set_trn_quat(0.0, 0.0, 0.0, quaternion_x, quaternion_y, quaternion_z, quaternion_w)
    }

    /// Set this matrix to the specified translation and rotation. (`set(Vec3 position, Quat orientation)`)
    /// @param orientation The rotation, must be normalized
    pub fn set_pos_quat(&mut self, position: &Vec3, orientation: &Quat) -> &mut Self {
        self.set_trn_quat(position.x, position.y, position.z, orientation.x, orientation.y, orientation.z, orientation.w)
    }

    /// Sets the matrix to a rotation matrix representing the translation and quaternion.
    /// (`set(float translationX, …, float quaternionW)`)
    #[allow(clippy::too_many_arguments)]
    pub fn set_trn_quat(
        &mut self,
        translation_x: f32,
        translation_y: f32,
        translation_z: f32,
        quaternion_x: f32,
        quaternion_y: f32,
        quaternion_z: f32,
        quaternion_w: f32,
    ) -> &mut Self {
        let xs = quaternion_x * 2.0;
        let ys = quaternion_y * 2.0;
        let zs = quaternion_z * 2.0;
        let wx = quaternion_w * xs;
        let wy = quaternion_w * ys;
        let wz = quaternion_w * zs;
        let xx = quaternion_x * xs;
        let xy = quaternion_x * ys;
        let xz = quaternion_x * zs;
        let yy = quaternion_y * ys;
        let yz = quaternion_y * zs;
        let zz = quaternion_z * zs;

        let val = &mut self.val;
        val[M00] = 1.0 - (yy + zz);
        val[M01] = xy - wz;
        val[M02] = xz + wy;
        val[M03] = translation_x;

        val[M10] = xy + wz;
        val[M11] = 1.0 - (xx + zz);
        val[M12] = yz - wx;
        val[M13] = translation_y;

        val[M20] = xz - wy;
        val[M21] = yz + wx;
        val[M22] = 1.0 - (xx + yy);
        val[M23] = translation_z;

        val[M30] = 0.0;
        val[M31] = 0.0;
        val[M32] = 0.0;
        val[M33] = 1.0;
        self
    }

    /// Set this matrix to the specified translation, rotation and scale. (`set(Vec3 position, Quat orientation, Vec3 scale)`)
    /// @param orientation The rotation, must be normalized
    pub fn set_trs(&mut self, position: &Vec3, orientation: &Quat, scale: &Vec3) -> &mut Self {
        self.set_trn_quat_scale(position.x, position.y, position.z, orientation.x, orientation.y, orientation.z, orientation.w, scale.x, scale.y, scale.z)
    }

    /// Sets the matrix to a rotation matrix representing the translation and quaternion.
    /// (`set(float translationX, …, float quaternionW, float scaleX, float scaleY, float scaleZ)`)
    #[allow(clippy::too_many_arguments)]
    pub fn set_trn_quat_scale(
        &mut self,
        translation_x: f32,
        translation_y: f32,
        translation_z: f32,
        quaternion_x: f32,
        quaternion_y: f32,
        quaternion_z: f32,
        quaternion_w: f32,
        scale_x: f32,
        scale_y: f32,
        scale_z: f32,
    ) -> &mut Self {
        let xs = quaternion_x * 2.0;
        let ys = quaternion_y * 2.0;
        let zs = quaternion_z * 2.0;
        let wx = quaternion_w * xs;
        let wy = quaternion_w * ys;
        let wz = quaternion_w * zs;
        let xx = quaternion_x * xs;
        let xy = quaternion_x * ys;
        let xz = quaternion_x * zs;
        let yy = quaternion_y * ys;
        let yz = quaternion_y * zs;
        let zz = quaternion_z * zs;

        let val = &mut self.val;
        val[M00] = scale_x * (1.0 - (yy + zz));
        val[M01] = scale_y * (xy - wz);
        val[M02] = scale_z * (xz + wy);
        val[M03] = translation_x;

        val[M10] = scale_x * (xy + wz);
        val[M11] = scale_y * (1.0 - (xx + zz));
        val[M12] = scale_z * (yz - wx);
        val[M13] = translation_y;

        val[M20] = scale_x * (xz - wy);
        val[M21] = scale_y * (yz + wx);
        val[M22] = scale_z * (1.0 - (xx + yy));
        val[M23] = translation_z;

        val[M30] = 0.0;
        val[M31] = 0.0;
        val[M32] = 0.0;
        val[M33] = 1.0;
        self
    }

    /// Sets the four columns of the matrix which correspond to the x-, y- and z-axis of the vector space this matrix
    /// creates as well as the 4th column representing the translation of any point that is multiplied by this matrix.
    /// (`set(Vec3 xAxis, Vec3 yAxis, Vec3 zAxis, Vec3 pos)`)
    pub fn set_axes(&mut self, x_axis: &Vec3, y_axis: &Vec3, z_axis: &Vec3, pos: &Vec3) -> &mut Self {
        let val = &mut self.val;
        val[M00] = x_axis.x;
        val[M01] = x_axis.y;
        val[M02] = x_axis.z;
        val[M10] = y_axis.x;
        val[M11] = y_axis.y;
        val[M12] = y_axis.z;
        val[M20] = z_axis.x;
        val[M21] = z_axis.y;
        val[M22] = z_axis.z;
        val[M03] = pos.x;
        val[M13] = pos.y;
        val[M23] = pos.z;
        val[M30] = 0.0;
        val[M31] = 0.0;
        val[M32] = 0.0;
        val[M33] = 1.0;
        self
    }

    /// @return a copy of this matrix
    pub fn cpy(&self) -> Mat3D {
        *self
    }

    /// Adds a translational component to the matrix in the 4th column. The other columns are untouched. (`trn(Vec3 vector)`)
    pub fn trn(&mut self, vector: &Vec3) -> &mut Self {
        self.val[M03] += vector.x;
        self.val[M13] += vector.y;
        self.val[M23] += vector.z;
        self
    }

    /// Adds a translational component to the matrix in the 4th column. The other columns are untouched.
    /// (`trn(float x, float y, float z)`)
    pub fn trn_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.val[M03] += x;
        self.val[M13] += y;
        self.val[M23] += z;
        self
    }

    /// @return the backing float array
    pub fn get_values(&mut self) -> &mut [f32; 16] {
        &mut self.val
    }

    /// Postmultiplies this matrix with the given matrix, storing the result in this matrix. For example:
    /// `A.mul(B) results in A := AB.`
    pub fn mul(&mut self, matrix: &Mat3D) -> &mut Self {
        Self::mul_values(&mut self.val, &matrix.val);
        self
    }

    /// Premultiplies this matrix with the given matrix, storing the result in this matrix. For example:
    /// `A.mulLeft(B) results in A := BA.`
    pub fn mul_left(&mut self, matrix: &Mat3D) -> &mut Self {
        let mut tmp_mat = *matrix;
        Self::mul_values(&mut tmp_mat.val, &self.val);
        self.set_mat(&tmp_mat)
    }

    /// Transposes the matrix.
    pub fn tra(&mut self) -> &mut Self {
        let val = &self.val;
        let mut tmp = [0.0f32; 16];
        tmp[M00] = val[M00];
        tmp[M01] = val[M10];
        tmp[M02] = val[M20];
        tmp[M03] = val[M30];
        tmp[M10] = val[M01];
        tmp[M11] = val[M11];
        tmp[M12] = val[M21];
        tmp[M13] = val[M31];
        tmp[M20] = val[M02];
        tmp[M21] = val[M12];
        tmp[M22] = val[M22];
        tmp[M23] = val[M32];
        tmp[M30] = val[M03];
        tmp[M31] = val[M13];
        tmp[M32] = val[M23];
        tmp[M33] = val[M33];
        self.set_values(&tmp)
    }

    /// Sets the matrix to an identity matrix.
    pub fn idt(&mut self) -> &mut Self {
        let val = &mut self.val;
        val[M00] = 1.0;
        val[M01] = 0.0;
        val[M02] = 0.0;
        val[M03] = 0.0;
        val[M10] = 0.0;
        val[M11] = 1.0;
        val[M12] = 0.0;
        val[M13] = 0.0;
        val[M20] = 0.0;
        val[M21] = 0.0;
        val[M22] = 1.0;
        val[M23] = 0.0;
        val[M30] = 0.0;
        val[M31] = 0.0;
        val[M32] = 0.0;
        val[M33] = 1.0;
        self
    }

    /// Inverts the matrix. Stores the result in this matrix.
    /// @throws RuntimeException if the matrix is singular (not invertible)
    pub fn inv(&mut self) -> &mut Self {
        let val = &mut self.val;
        let mut tmp = [0.0f32; 16];
        let l_det = val[M30] * val[M21] * val[M12] * val[M03] - val[M20] * val[M31] * val[M12] * val[M03] - val[M30] * val[M11] * val[M22] * val[M03] + val[M10] * val[M31] * val[M22] * val[M03] + val[M20] * val[M11] * val[M32] * val[M03] - val[M10] * val[M21] * val[M32] * val[M03] - val[M30] * val[M21] * val[M02] * val[M13] + val[M20] * val[M31] * val[M02] * val[M13] + val[M30] * val[M01] * val[M22] * val[M13] - val[M00] * val[M31] * val[M22] * val[M13] - val[M20] * val[M01] * val[M32] * val[M13] + val[M00] * val[M21] * val[M32] * val[M13] + val[M30] * val[M11] * val[M02] * val[M23] - val[M10] * val[M31] * val[M02] * val[M23] - val[M30] * val[M01] * val[M12] * val[M23] + val[M00] * val[M31] * val[M12] * val[M23] + val[M10] * val[M01] * val[M32] * val[M23] - val[M00] * val[M11] * val[M32] * val[M23] - val[M20] * val[M11] * val[M02] * val[M33] + val[M10] * val[M21] * val[M02] * val[M33] + val[M20] * val[M01] * val[M12] * val[M33] - val[M00] * val[M21] * val[M12] * val[M33] - val[M10] * val[M01] * val[M22] * val[M33] + val[M00] * val[M11] * val[M22] * val[M33];
        if l_det == 0.0 {
            panic!("RuntimeException: non-invertible matrix");
        }
        let inv_det = 1.0 / l_det;
        tmp[M00] = val[M12] * val[M23] * val[M31] - val[M13] * val[M22] * val[M31] + val[M13] * val[M21] * val[M32] - val[M11] * val[M23] * val[M32] - val[M12] * val[M21] * val[M33] + val[M11] * val[M22] * val[M33];
        tmp[M01] = val[M03] * val[M22] * val[M31] - val[M02] * val[M23] * val[M31] - val[M03] * val[M21] * val[M32] + val[M01] * val[M23] * val[M32] + val[M02] * val[M21] * val[M33] - val[M01] * val[M22] * val[M33];
        tmp[M02] = val[M02] * val[M13] * val[M31] - val[M03] * val[M12] * val[M31] + val[M03] * val[M11] * val[M32] - val[M01] * val[M13] * val[M32] - val[M02] * val[M11] * val[M33] + val[M01] * val[M12] * val[M33];
        tmp[M03] = val[M03] * val[M12] * val[M21] - val[M02] * val[M13] * val[M21] - val[M03] * val[M11] * val[M22] + val[M01] * val[M13] * val[M22] + val[M02] * val[M11] * val[M23] - val[M01] * val[M12] * val[M23];
        tmp[M10] = val[M13] * val[M22] * val[M30] - val[M12] * val[M23] * val[M30] - val[M13] * val[M20] * val[M32] + val[M10] * val[M23] * val[M32] + val[M12] * val[M20] * val[M33] - val[M10] * val[M22] * val[M33];
        tmp[M11] = val[M02] * val[M23] * val[M30] - val[M03] * val[M22] * val[M30] + val[M03] * val[M20] * val[M32] - val[M00] * val[M23] * val[M32] - val[M02] * val[M20] * val[M33] + val[M00] * val[M22] * val[M33];
        tmp[M12] = val[M03] * val[M12] * val[M30] - val[M02] * val[M13] * val[M30] - val[M03] * val[M10] * val[M32] + val[M00] * val[M13] * val[M32] + val[M02] * val[M10] * val[M33] - val[M00] * val[M12] * val[M33];
        tmp[M13] = val[M02] * val[M13] * val[M20] - val[M03] * val[M12] * val[M20] + val[M03] * val[M10] * val[M22] - val[M00] * val[M13] * val[M22] - val[M02] * val[M10] * val[M23] + val[M00] * val[M12] * val[M23];
        tmp[M20] = val[M11] * val[M23] * val[M30] - val[M13] * val[M21] * val[M30] + val[M13] * val[M20] * val[M31] - val[M10] * val[M23] * val[M31] - val[M11] * val[M20] * val[M33] + val[M10] * val[M21] * val[M33];
        tmp[M21] = val[M03] * val[M21] * val[M30] - val[M01] * val[M23] * val[M30] - val[M03] * val[M20] * val[M31] + val[M00] * val[M23] * val[M31] + val[M01] * val[M20] * val[M33] - val[M00] * val[M21] * val[M33];
        tmp[M22] = val[M01] * val[M13] * val[M30] - val[M03] * val[M11] * val[M30] + val[M03] * val[M10] * val[M31] - val[M00] * val[M13] * val[M31] - val[M01] * val[M10] * val[M33] + val[M00] * val[M11] * val[M33];
        tmp[M23] = val[M03] * val[M11] * val[M20] - val[M01] * val[M13] * val[M20] - val[M03] * val[M10] * val[M21] + val[M00] * val[M13] * val[M21] + val[M01] * val[M10] * val[M23] - val[M00] * val[M11] * val[M23];
        tmp[M30] = val[M12] * val[M21] * val[M30] - val[M11] * val[M22] * val[M30] - val[M12] * val[M20] * val[M31] + val[M10] * val[M22] * val[M31] + val[M11] * val[M20] * val[M32] - val[M10] * val[M21] * val[M32];
        tmp[M31] = val[M01] * val[M22] * val[M30] - val[M02] * val[M21] * val[M30] + val[M02] * val[M20] * val[M31] - val[M00] * val[M22] * val[M31] - val[M01] * val[M20] * val[M32] + val[M00] * val[M21] * val[M32];
        tmp[M32] = val[M02] * val[M11] * val[M30] - val[M01] * val[M12] * val[M30] - val[M02] * val[M10] * val[M31] + val[M00] * val[M12] * val[M31] + val[M01] * val[M10] * val[M32] - val[M00] * val[M11] * val[M32];
        tmp[M33] = val[M01] * val[M12] * val[M20] - val[M02] * val[M11] * val[M20] + val[M02] * val[M10] * val[M21] - val[M00] * val[M12] * val[M21] - val[M01] * val[M10] * val[M22] + val[M00] * val[M11] * val[M22];
        val[M00] = tmp[M00] * inv_det;
        val[M01] = tmp[M01] * inv_det;
        val[M02] = tmp[M02] * inv_det;
        val[M03] = tmp[M03] * inv_det;
        val[M10] = tmp[M10] * inv_det;
        val[M11] = tmp[M11] * inv_det;
        val[M12] = tmp[M12] * inv_det;
        val[M13] = tmp[M13] * inv_det;
        val[M20] = tmp[M20] * inv_det;
        val[M21] = tmp[M21] * inv_det;
        val[M22] = tmp[M22] * inv_det;
        val[M23] = tmp[M23] * inv_det;
        val[M30] = tmp[M30] * inv_det;
        val[M31] = tmp[M31] * inv_det;
        val[M32] = tmp[M32] * inv_det;
        val[M33] = tmp[M33] * inv_det;
        self
    }

    /// @return The determinant of this matrix
    pub fn det(&self) -> f32 {
        let val = &self.val;
        val[M30] * val[M21] * val[M12] * val[M03] - val[M20] * val[M31] * val[M12] * val[M03] - val[M30] * val[M11] * val[M22] * val[M03] + val[M10] * val[M31] * val[M22] * val[M03] + val[M20] * val[M11] * val[M32] * val[M03] - val[M10] * val[M21] * val[M32] * val[M03] - val[M30] * val[M21] * val[M02] * val[M13] + val[M20] * val[M31] * val[M02] * val[M13] + val[M30] * val[M01] * val[M22] * val[M13] - val[M00] * val[M31] * val[M22] * val[M13] - val[M20] * val[M01] * val[M32] * val[M13] + val[M00] * val[M21] * val[M32] * val[M13] + val[M30] * val[M11] * val[M02] * val[M23] - val[M10] * val[M31] * val[M02] * val[M23] - val[M30] * val[M01] * val[M12] * val[M23] + val[M00] * val[M31] * val[M12] * val[M23] + val[M10] * val[M01] * val[M32] * val[M23] - val[M00] * val[M11] * val[M32] * val[M23] - val[M20] * val[M11] * val[M02] * val[M33] + val[M10] * val[M21] * val[M02] * val[M33] + val[M20] * val[M01] * val[M12] * val[M33] - val[M00] * val[M21] * val[M12] * val[M33] - val[M10] * val[M01] * val[M22] * val[M33] + val[M00] * val[M11] * val[M22] * val[M33]
    }

    /// @return The determinant of the 3x3 upper left matrix
    pub fn det3x3(&self) -> f32 {
        let val = &self.val;
        val[M00] * val[M11] * val[M22] + val[M01] * val[M12] * val[M20] + val[M02] * val[M10] * val[M21] - val[M00] * val[M12] * val[M21] - val[M01] * val[M10] * val[M22] - val[M02] * val[M11] * val[M20]
    }

    /// Sets the matrix to a projection matrix with a near- and far plane, a field of view in degrees and an aspect ratio.
    /// Note that the field of view specified is the angle in degrees for the height, the field of view for the width will
    /// be calculated according to the aspect ratio.
    /// (`setToProjection(float near, float far, float fovy, float aspectRatio)`)
    pub fn set_to_projection(&mut self, near: f32, far: f32, fovy: f32, aspect_ratio: f32) -> &mut Self {
        self.idt();
        let l_fd = (1.0 / fdlibm::tan((fovy as f64 * (std::f64::consts::PI / 180.0)) / 2.0)) as f32;
        let l_a1 = (far + near) / (near - far);
        let l_a2 = (2.0 * far * near) / (near - far);
        let val = &mut self.val;
        val[M00] = l_fd / aspect_ratio;
        val[M10] = 0.0;
        val[M20] = 0.0;
        val[M30] = 0.0;
        val[M01] = 0.0;
        val[M11] = l_fd;
        val[M21] = 0.0;
        val[M31] = 0.0;
        val[M02] = 0.0;
        val[M12] = 0.0;
        val[M22] = l_a1;
        val[M32] = -1.0;
        val[M03] = 0.0;
        val[M13] = 0.0;
        val[M23] = l_a2;
        val[M33] = 0.0;

        self
    }

    /// Sets the matrix to a projection matrix with a near/far plane, and left, bottom, right and top specifying the points
    /// on the near plane that are mapped to the lower left and upper right corners of the viewport. This allows to create
    /// projection matrix with off-center vanishing point.
    /// (`setToProjection(float left, float right, float bottom, float top, float near, float far)`)
    pub fn set_to_projection_bounds(&mut self, left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> &mut Self {
        let x = 2.0 * near / (right - left);
        let y = 2.0 * near / (top - bottom);
        let a = (right + left) / (right - left);
        let b = (top + bottom) / (top - bottom);
        let l_a1 = (far + near) / (near - far);
        let l_a2 = (2.0 * far * near) / (near - far);
        let val = &mut self.val;
        val[M00] = x;
        val[M10] = 0.0;
        val[M20] = 0.0;
        val[M30] = 0.0;
        val[M01] = 0.0;
        val[M11] = y;
        val[M21] = 0.0;
        val[M31] = 0.0;
        val[M02] = a;
        val[M12] = b;
        val[M22] = l_a1;
        val[M32] = -1.0;
        val[M03] = 0.0;
        val[M13] = 0.0;
        val[M23] = l_a2;
        val[M33] = 0.0;

        self
    }

    /// Sets this matrix to an orthographic projection matrix with the origin at (x,y) extending by width and height. The
    /// near plane is set to 0, the far plane is set to 1. (`setToOrtho2D(float x, float y, float width, float height)`)
    pub fn set_to_ortho2d(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        self.set_to_ortho(x, x + width, y, y + height, 0.0, 1.0);
        self
    }

    /// Sets this matrix to an orthographic projection matrix with the origin at (x,y) extending by width and height,
    /// having a near and far plane. (`setToOrtho2D(float x, float y, float width, float height, float near, float far)`)
    pub fn set_to_ortho2d_near_far(&mut self, x: f32, y: f32, width: f32, height: f32, near: f32, far: f32) -> &mut Self {
        self.set_to_ortho(x, x + width, y, y + height, near, far);
        self
    }

    /// Sets the matrix to an orthographic projection like glOrtho (http://www.opengl.org/sdk/docs/man/xhtml/glOrtho.xml)
    /// following the OpenGL equivalent
    pub fn set_to_ortho(&mut self, left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> &mut Self {
        self.idt();
        let x_orth = 2.0 / (right - left);
        let y_orth = 2.0 / (top - bottom);
        let z_orth = -2.0 / (far - near);

        let tx = -(right + left) / (right - left);
        let ty = -(top + bottom) / (top - bottom);
        let tz = -(far + near) / (far - near);

        let val = &mut self.val;
        val[M00] = x_orth;
        val[M10] = 0.0;
        val[M20] = 0.0;
        val[M30] = 0.0;
        val[M01] = 0.0;
        val[M11] = y_orth;
        val[M21] = 0.0;
        val[M31] = 0.0;
        val[M02] = 0.0;
        val[M12] = 0.0;
        val[M22] = z_orth;
        val[M32] = 0.0;
        val[M03] = tx;
        val[M13] = ty;
        val[M23] = tz;
        val[M33] = 1.0;

        self
    }

    /// Sets the 4th column to the translation vector. (`setTranslation(Vec3 vector)`)
    pub fn set_translation(&mut self, vector: &Vec3) -> &mut Self {
        self.set_translation_xyz(vector.x, vector.y, vector.z)
    }

    /// Sets the 4th column to the translation vector. (`setTranslation(float x, float y, float z)`)
    pub fn set_translation_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.val[M03] = x;
        self.val[M13] = y;
        self.val[M23] = z;
        self
    }

    /// Sets this matrix to a translation matrix, overwriting it first by an identity matrix and then setting the 4th
    /// column to the translation vector. (`setToTranslation(Vec3 vector)`)
    pub fn set_to_translation(&mut self, vector: &Vec3) -> &mut Self {
        self.set_to_translation_xyz(vector.x, vector.y, vector.z)
    }

    /// Sets this matrix to a translation matrix, overwriting it first by an identity matrix and then setting the 4th
    /// column to the translation vector. (`setToTranslation(float x, float y, float z)`)
    pub fn set_to_translation_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.idt();
        self.val[M03] = x;
        self.val[M13] = y;
        self.val[M23] = z;
        self
    }

    /// Sets this matrix to a translation and scaling matrix by first overwriting it with an identity and then setting the
    /// translation vector in the 4th column and the scaling vector in the diagonal.
    /// (`setToTranslationAndScaling(Vec3 translation, Vec3 scaling)`)
    pub fn set_to_translation_and_scaling(&mut self, translation: &Vec3, scaling: &Vec3) -> &mut Self {
        self.set_to_translation_and_scaling_xyz(translation.x, translation.y, translation.z, scaling.x, scaling.y, scaling.z)
    }

    /// Sets this matrix to a translation and scaling matrix by first overwriting it with an identity and then setting the
    /// translation vector in the 4th column and the scaling vector in the diagonal.
    /// (`setToTranslationAndScaling(float translationX, …, float scalingZ)`)
    pub fn set_to_translation_and_scaling_xyz(
        &mut self,
        translation_x: f32,
        translation_y: f32,
        translation_z: f32,
        scaling_x: f32,
        scaling_y: f32,
        scaling_z: f32,
    ) -> &mut Self {
        self.idt();
        let val = &mut self.val;
        val[M03] = translation_x;
        val[M13] = translation_y;
        val[M23] = translation_z;
        val[M00] = scaling_x;
        val[M11] = scaling_y;
        val[M22] = scaling_z;
        self
    }

    /// Sets the matrix to a rotation matrix around the given axis. (`setToRotation(Vec3 axis, float degrees)`)
    pub fn set_to_rotation(&mut self, axis: &Vec3, degrees: f32) -> &mut Self {
        if degrees == 0.0 {
            self.idt();
            return self;
        }
        let mut quat = Quat::default();
        quat.set_axis(axis, degrees);
        self.set_quat(&quat)
    }

    /// Sets the matrix to a rotation matrix around the given axis. (`setToRotationRad(Vec3 axis, float radians)`)
    pub fn set_to_rotation_rad(&mut self, axis: &Vec3, radians: f32) -> &mut Self {
        if radians == 0.0 {
            self.idt();
            return self;
        }
        let mut quat = Quat::default();
        quat.set_from_axis_rad_vec(axis, radians);
        self.set_quat(&quat)
    }

    /// Sets the matrix to a rotation matrix around the given axis.
    /// (`setToRotation(float axisX, float axisY, float axisZ, float degrees)`)
    pub fn set_to_rotation_xyz(&mut self, axis_x: f32, axis_y: f32, axis_z: f32, degrees: f32) -> &mut Self {
        if degrees == 0.0 {
            self.idt();
            return self;
        }
        let mut quat = Quat::default();
        quat.set_from_axis(axis_x, axis_y, axis_z, degrees);
        self.set_quat(&quat)
    }

    /// Sets the matrix to a rotation matrix around the given axis.
    /// (`setToRotationRad(float axisX, float axisY, float axisZ, float radians)`)
    pub fn set_to_rotation_rad_xyz(&mut self, axis_x: f32, axis_y: f32, axis_z: f32, radians: f32) -> &mut Self {
        if radians == 0.0 {
            self.idt();
            return self;
        }
        let mut quat = Quat::default();
        quat.set_from_axis_rad(axis_x, axis_y, axis_z, radians);
        self.set_quat(&quat)
    }

    /// Set the matrix to a rotation matrix between two vectors. (`setToRotation(Vec3 v1, Vec3 v2)`)
    /// @param v1 The base vector
    /// @param v2 The target vector
    pub fn set_to_rotation_between(&mut self, v1: &Vec3, v2: &Vec3) -> &mut Self {
        let mut quat = Quat::default();
        quat.set_from_cross_vec(v1, v2);
        self.set_quat(&quat)
    }

    /// Set the matrix to a rotation matrix between two vectors.
    /// (`setToRotation(float x1, float y1, float z1, float x2, float y2, float z2)`)
    pub fn set_to_rotation_between_xyz(&mut self, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) -> &mut Self {
        let mut quat = Quat::default();
        quat.set_from_cross(x1, y1, z1, x2, y2, z2);
        self.set_quat(&quat)
    }

    /// Sets this matrix to a rotation matrix from the given euler angles.
    /// @param yaw the yaw in degrees
    /// @param pitch the pitch in degrees
    /// @param roll the roll in degrees
    pub fn set_from_euler_angles(&mut self, yaw: f32, pitch: f32, roll: f32) -> &mut Self {
        let mut quat = Quat::default();
        quat.set_euler_angles(yaw, pitch, roll);
        self.set_quat(&quat)
    }

    /// Sets this matrix to a rotation matrix from the given euler angles.
    /// @param yaw the yaw in radians
    /// @param pitch the pitch in radians
    /// @param roll the roll in radians
    pub fn set_from_euler_angles_rad(&mut self, yaw: f32, pitch: f32, roll: f32) -> &mut Self {
        let mut quat = Quat::default();
        quat.set_euler_angles_rad(yaw, pitch, roll);
        self.set_quat(&quat)
    }

    /// Sets this matrix to a scaling matrix (`setToScaling(Vec3 vector)`)
    pub fn set_to_scaling(&mut self, vector: &Vec3) -> &mut Self {
        self.set_to_scaling_xyz(vector.x, vector.y, vector.z)
    }

    /// Sets this matrix to a scaling matrix (`setToScaling(float x, float y, float z)`)
    pub fn set_to_scaling_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.idt();
        self.val[M00] = x;
        self.val[M11] = y;
        self.val[M22] = z;
        self
    }

    /// Sets the matrix to a look at matrix with a direction and an up vector. Multiply with a translation matrix to get a
    /// camera model view matrix. (`setToLookAt(Vec3 direction, Vec3 up)`)
    /// @param direction The direction vector
    /// @param up The up vector
    pub fn set_to_look_at(&mut self, direction: &Vec3, up: &Vec3) -> &mut Self {
        let mut l_vez = *direction;
        l_vez.nor();
        let mut l_vex = *direction;
        l_vex.nor();
        l_vex.crs(up).nor();
        let mut l_vey = l_vex;
        l_vey.crs(&l_vez).nor();
        self.idt();
        let val = &mut self.val;
        val[M00] = l_vex.x;
        val[M01] = l_vex.y;
        val[M02] = l_vex.z;
        val[M10] = l_vey.x;
        val[M11] = l_vey.y;
        val[M12] = l_vey.z;
        val[M20] = -l_vez.x;
        val[M21] = -l_vez.y;
        val[M22] = -l_vez.z;

        self
    }

    /// Sets this matrix to a look at matrix with the given position, target and up vector.
    /// (`setToLookAt(Vec3 position, Vec3 target, Vec3 up)`)
    /// @param position the position
    /// @param target the target
    /// @param up the up vector
    pub fn set_to_look_at_target(&mut self, position: &Vec3, target: &Vec3, up: &Vec3) -> &mut Self {
        let mut tmp_vec = *target;
        tmp_vec.sub(position);
        self.set_to_look_at(&tmp_vec, up);
        let mut tmp_mat = Mat3D::default();
        tmp_mat.set_to_translation_xyz(-position.x, -position.y, -position.z);
        self.mul(&tmp_mat);

        self
    }

    pub fn set_to_world(&mut self, position: &Vec3, forward: &Vec3, up: &Vec3) -> &mut Self {
        let mut tmp_forward = *forward;
        tmp_forward.nor();
        let mut right = tmp_forward;
        right.crs(up).nor();
        let mut tmp_up = right;
        tmp_up.crs(&tmp_forward).nor();

        tmp_forward.scl(-1.0);
        self.set_axes(&right, &tmp_up, &tmp_forward, position);
        self
    }

    /// Linearly interpolates between this matrix and the given matrix mixing by alpha
    /// @param matrix the matrix
    /// @param alpha the alpha value in the range [0,1]
    pub fn lerp(&mut self, matrix: &Mat3D, alpha: f32) -> &mut Self {
        for i in 0..16 {
            self.val[i] = self.val[i] * (1.0 - alpha) + matrix.val[i] * alpha;
        }
        self
    }

    /// Averages the given transform with this one and stores the result in this matrix. Translations and scales are
    /// lerped while rotations are slerped. (`avg(Mat3D other, float w)`)
    /// @param other The other transform
    /// @param w Weight of this transform; weight of the other transform is (1 - w)
    pub fn avg(&mut self, other: &Mat3D, w: f32) -> &mut Self {
        let mut tmp_vec = Vec3::default();
        let mut tmp_forward = Vec3::default();
        let mut tmp_up = Vec3::default();
        let mut right = Vec3::default();
        let mut quat = Quat::default();
        let mut quat2 = Quat::default();

        self.get_scale(&mut tmp_vec);
        other.get_scale(&mut tmp_forward);

        self.get_rotation(&mut quat);
        other.get_rotation(&mut quat2);

        self.get_translation(&mut tmp_up);
        other.get_translation(&mut right);

        tmp_forward.scl(1.0 - w);
        tmp_vec.scl(w).add(&tmp_forward);
        self.set_to_scaling(&tmp_vec);
        quat.slerp(&quat2, 1.0 - w);
        self.rotate_quat(&quat);
        right.scl(1.0 - w);
        tmp_up.scl(w).add(&right);
        self.set_translation(&tmp_up);

        self
    }

    /// Averages the given transforms and stores the result in this matrix. Translations and scales are lerped while
    /// rotations are slerped. Does not destroy the data contained in t. (`avg(Mat3D[] t)`)
    /// @param t List of transforms
    pub fn avg_all(&mut self, t: &[Mat3D]) -> &mut Self {
        let w = 1.0 / t.len() as f32;
        self.avg_impl(t, |_| w)
    }

    /// Averages the given transforms with the given weights and stores the result in this matrix. Translations and
    /// scales are lerped while rotations are slerped. Does not destroy the data contained in t or w; Sum of w_i must be
    /// equal to 1, or unexpected results will occur. (`avg(Mat3D[] t, float[] w)`)
    /// @param t List of transforms
    /// @param w List of weights
    pub fn avg_weighted(&mut self, t: &[Mat3D], w: &[f32]) -> &mut Self {
        self.avg_impl(t, |i| w[i])
    }

    fn avg_impl(&mut self, t: &[Mat3D], w: impl Fn(usize) -> f32) -> &mut Self {
        let mut tmp_up = Vec3::default();
        let mut quat2 = Quat::default();

        let mut tmp_vec = *t[0].get_scale(&mut tmp_up).scl(w(0));
        let mut quat = *t[0].get_rotation(&mut quat2).exp(w(0));
        let mut tmp_forward = *t[0].get_translation(&mut tmp_up).scl(w(0));

        for i in 1..t.len() {
            tmp_vec.add(t[i].get_scale(&mut tmp_up).scl(w(i)));
            quat.mul(t[i].get_rotation(&mut quat2).exp(w(i)));
            tmp_forward.add(t[i].get_translation(&mut tmp_up).scl(w(i)));
        }
        quat.nor();

        self.set_to_scaling(&tmp_vec);
        self.rotate_quat(&quat);
        self.set_translation(&tmp_forward);

        self
    }

    /// Sets this matrix to the given 3x3 matrix. The third column of this matrix is set to (0,0,1,0). (`set(Mat mat)`)
    /// @param mat the matrix
    pub fn set_mat2d(&mut self, mat: &Mat) -> &mut Self {
        let val = &mut self.val;
        val[0] = mat.val[0];
        val[1] = mat.val[1];
        val[2] = mat.val[2];
        val[3] = 0.0;
        val[4] = mat.val[3];
        val[5] = mat.val[4];
        val[6] = mat.val[5];
        val[7] = 0.0;
        val[8] = 0.0;
        val[9] = 0.0;
        val[10] = 1.0;
        val[11] = 0.0;
        val[12] = mat.val[6];
        val[13] = mat.val[7];
        val[14] = 0.0;
        val[15] = mat.val[8];
        self
    }

    /// Sets this matrix to the given affine matrix. The values are mapped as follows:
    ///
    /// ```text
    ///      [  M00  M01   0   M02  ]
    ///      [  M10  M11   0   M12  ]
    ///      [   0    0    1    0   ]
    ///      [   0    0    0    1   ]
    /// ```
    /// (`set(Affine2 affine)`)
    /// @param affine the affine matrix
    pub fn set_affine(&mut self, affine: &Affine2) -> &mut Self {
        let val = &mut self.val;
        val[M00] = affine.m00;
        val[M10] = affine.m10;
        val[M20] = 0.0;
        val[M30] = 0.0;
        val[M01] = affine.m01;
        val[M11] = affine.m11;
        val[M21] = 0.0;
        val[M31] = 0.0;
        val[M02] = 0.0;
        val[M12] = 0.0;
        val[M22] = 1.0;
        val[M32] = 0.0;
        val[M03] = affine.m02;
        val[M13] = affine.m12;
        val[M23] = 0.0;
        val[M33] = 1.0;
        self
    }

    /// Assumes that this matrix is a 2D affine transformation, copying only the relevant components. The values are
    /// mapped as follows:
    ///
    /// ```text
    ///      [  M00  M01   _   M02  ]
    ///      [  M10  M11   _   M12  ]
    ///      [   _    _    _    _   ]
    ///      [   _    _    _    _   ]
    /// ```
    /// (`setAsAffine(Affine2 affine)`)
    /// @param affine the source matrix
    pub fn set_as_affine(&mut self, affine: &Affine2) -> &mut Self {
        let val = &mut self.val;
        val[M00] = affine.m00;
        val[M10] = affine.m10;
        val[M01] = affine.m01;
        val[M11] = affine.m11;
        val[M03] = affine.m02;
        val[M13] = affine.m12;
        self
    }

    /// Assumes that both matrices are 2D affine transformations, copying only the relevant components. The copied values
    /// are:
    ///
    /// ```text
    ///      [  M00  M01   _   M03  ]
    ///      [  M10  M11   _   M13  ]
    ///      [   _    _    _    _   ]
    ///      [   _    _    _    _   ]
    /// ```
    /// (`setAsAffine(Mat3D mat)`)
    /// @param mat the source matrix
    pub fn set_as_affine_mat(&mut self, mat: &Mat3D) -> &mut Self {
        let val = &mut self.val;
        val[M00] = mat.val[M00];
        val[M10] = mat.val[M10];
        val[M01] = mat.val[M01];
        val[M11] = mat.val[M11];
        val[M03] = mat.val[M03];
        val[M13] = mat.val[M13];
        self
    }

    /// `scl(Vec3 scale)`
    pub fn scl(&mut self, scale: &Vec3) -> &mut Self {
        self.scl_xyz(scale.x, scale.y, scale.z)
    }

    /// `scl(float x, float y, float z)`
    pub fn scl_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.val[M00] *= x;
        self.val[M11] *= y;
        self.val[M22] *= z;
        self
    }

    /// `scl(float scale)`
    pub fn scl_scalar(&mut self, scale: f32) -> &mut Self {
        self.val[M00] *= scale;
        self.val[M11] *= scale;
        self.val[M22] *= scale;
        self
    }

    pub fn get_translation<'a>(&self, position: &'a mut Vec3) -> &'a mut Vec3 {
        position.x = self.val[M03];
        position.y = self.val[M13];
        position.z = self.val[M23];
        position
    }

    /// Gets the rotation of this matrix. (`getRotation(Quat rotation, boolean normalizeAxes)`)
    /// @param rotation The `Quat` to receive the rotation
    /// @param normalizeAxes True to normalize the axes, necessary when the matrix might also include scaling.
    /// @return The provided `Quat` for chaining.
    pub fn get_rotation_norm<'a>(&self, rotation: &'a mut Quat, normalize_axes: bool) -> &'a mut Quat {
        rotation.set_from_matrix_norm(normalize_axes, self)
    }

    /// Gets the rotation of this matrix. (`getRotation(Quat rotation)`)
    /// @param rotation The `Quat` to receive the rotation
    /// @return The provided `Quat` for chaining.
    pub fn get_rotation<'a>(&self, rotation: &'a mut Quat) -> &'a mut Quat {
        rotation.set_from_matrix(self)
    }

    /// @return the squared scale factor on the X axis
    pub fn get_scale_x_squared(&self) -> f32 {
        let val = &self.val;
        val[M00] * val[M00] + val[M01] * val[M01] + val[M02] * val[M02]
    }

    /// @return the squared scale factor on the Y axis
    pub fn get_scale_y_squared(&self) -> f32 {
        let val = &self.val;
        val[M10] * val[M10] + val[M11] * val[M11] + val[M12] * val[M12]
    }

    /// @return the squared scale factor on the Z axis
    pub fn get_scale_z_squared(&self) -> f32 {
        let val = &self.val;
        val[M20] * val[M20] + val[M21] * val[M21] + val[M22] * val[M22]
    }

    /// @return the scale factor on the X axis (non-negative)
    pub fn get_scale_x(&self) -> f32 {
        let val = &self.val;
        if Mathf::zero(val[M01]) && Mathf::zero(val[M02]) {
            val[M00].abs()
        } else {
            fdlibm::sqrt(self.get_scale_x_squared() as f64) as f32
        }
    }

    /// @return the scale factor on the Y axis (non-negative)
    pub fn get_scale_y(&self) -> f32 {
        let val = &self.val;
        if Mathf::zero(val[M10]) && Mathf::zero(val[M12]) {
            val[M11].abs()
        } else {
            fdlibm::sqrt(self.get_scale_y_squared() as f64) as f32
        }
    }

    /// @return the scale factor on the X axis (non-negative)
    pub fn get_scale_z(&self) -> f32 {
        let val = &self.val;
        if Mathf::zero(val[M20]) && Mathf::zero(val[M21]) {
            val[M22].abs()
        } else {
            fdlibm::sqrt(self.get_scale_z_squared() as f64) as f32
        }
    }

    /// @param scale The vector which will receive the (non-negative) scale components on each axis.
    /// @return The provided vector for chaining.
    pub fn get_scale<'a>(&self, scale: &'a mut Vec3) -> &'a mut Vec3 {
        scale.set_xyz(self.get_scale_x(), self.get_scale_y(), self.get_scale_z())
    }

    /// removes the translational part and transposes the matrix.
    pub fn to_normal_matrix(&mut self) -> &mut Self {
        self.val[M03] = 0.0;
        self.val[M13] = 0.0;
        self.val[M23] = 0.0;
        self.inv().tra()
    }

    /// Multiplies the matrix mata with matrix matb, storing the result in mata. The arrays are assumed to hold 4x4 column
    /// major matrices as you can get from `Mat3D#val`. This is the same as `Mat3D#mul(Mat3D)`.
    /// (`static mul(float[] mata, float[] matb)`)
    /// @param mata the first matrix.
    /// @param matb the second matrix.
    pub fn mul_values(mata: &mut [f32], matb: &[f32]) {
        let mut tmp = [0.0f32; 16];
        tmp[M00] = mata[M00] * matb[M00] + mata[M01] * matb[M10] + mata[M02] * matb[M20] + mata[M03] * matb[M30];
        tmp[M01] = mata[M00] * matb[M01] + mata[M01] * matb[M11] + mata[M02] * matb[M21] + mata[M03] * matb[M31];
        tmp[M02] = mata[M00] * matb[M02] + mata[M01] * matb[M12] + mata[M02] * matb[M22] + mata[M03] * matb[M32];
        tmp[M03] = mata[M00] * matb[M03] + mata[M01] * matb[M13] + mata[M02] * matb[M23] + mata[M03] * matb[M33];
        tmp[M10] = mata[M10] * matb[M00] + mata[M11] * matb[M10] + mata[M12] * matb[M20] + mata[M13] * matb[M30];
        tmp[M11] = mata[M10] * matb[M01] + mata[M11] * matb[M11] + mata[M12] * matb[M21] + mata[M13] * matb[M31];
        tmp[M12] = mata[M10] * matb[M02] + mata[M11] * matb[M12] + mata[M12] * matb[M22] + mata[M13] * matb[M32];
        tmp[M13] = mata[M10] * matb[M03] + mata[M11] * matb[M13] + mata[M12] * matb[M23] + mata[M13] * matb[M33];
        tmp[M20] = mata[M20] * matb[M00] + mata[M21] * matb[M10] + mata[M22] * matb[M20] + mata[M23] * matb[M30];
        tmp[M21] = mata[M20] * matb[M01] + mata[M21] * matb[M11] + mata[M22] * matb[M21] + mata[M23] * matb[M31];
        tmp[M22] = mata[M20] * matb[M02] + mata[M21] * matb[M12] + mata[M22] * matb[M22] + mata[M23] * matb[M32];
        tmp[M23] = mata[M20] * matb[M03] + mata[M21] * matb[M13] + mata[M22] * matb[M23] + mata[M23] * matb[M33];
        tmp[M30] = mata[M30] * matb[M00] + mata[M31] * matb[M10] + mata[M32] * matb[M20] + mata[M33] * matb[M30];
        tmp[M31] = mata[M30] * matb[M01] + mata[M31] * matb[M11] + mata[M32] * matb[M21] + mata[M33] * matb[M31];
        tmp[M32] = mata[M30] * matb[M02] + mata[M31] * matb[M12] + mata[M32] * matb[M22] + mata[M33] * matb[M32];
        tmp[M33] = mata[M30] * matb[M03] + mata[M31] * matb[M13] + mata[M32] * matb[M23] + mata[M33] * matb[M33];
        mata[..16].copy_from_slice(&tmp);
    }

    /// Multiplies the vector with the given matrix. The matrix array is assumed to hold a 4x4 column major matrix as you
    /// can get from `Mat3D#val`. The vector array is assumed to hold a 3-component vector, with x being the first element,
    /// y being the second and z being the last component. The result is stored in the vector array. This is the same as
    /// `Vec3#mul(Mat3D)`. (`static mulVec(float[] mat, float[] vec)`)
    /// @param mat the matrix
    /// @param vec the vector.
    pub fn mul_vec(mat: &[f32], vec: &mut [f32]) {
        let x = vec[0] * mat[M00] + vec[1] * mat[M01] + vec[2] * mat[M02] + mat[M03];
        let y = vec[0] * mat[M10] + vec[1] * mat[M11] + vec[2] * mat[M12] + mat[M13];
        let z = vec[0] * mat[M20] + vec[1] * mat[M21] + vec[2] * mat[M22] + mat[M23];
        vec[0] = x;
        vec[1] = y;
        vec[2] = z;
    }

    /// Multiplies the vector with the given matrix, performing a division by w. The matrix array is assumed to hold a
    /// 4x4 column major matrix as you can get from `Mat3D#val`. The vector array is assumed to hold a 3-component vector,
    /// with x being the first element, y being the second and z being the last component. The result is stored in the
    /// vector array. This is the same as `Vec3#prj(Mat3D)`. (`static prj(float[] mat, float[] vec)`)
    /// @param mat the matrix
    /// @param vec the vector.
    pub fn prj_values(mat: &[f32], vec: &mut [f32]) {
        let invw = 1.0 / (vec[0] * mat[M30] + vec[1] * mat[M31] + vec[2] * mat[M32] + mat[M33]);
        let x = (vec[0] * mat[M00] + vec[1] * mat[M01] + vec[2] * mat[M02] + mat[M03]) * invw;
        let y = (vec[0] * mat[M10] + vec[1] * mat[M11] + vec[2] * mat[M12] + mat[M13]) * invw;
        let z = (vec[0] * mat[M20] + vec[1] * mat[M21] + vec[2] * mat[M22] + mat[M23]) * invw;
        vec[0] = x;
        vec[1] = y;
        vec[2] = z;
    }

    /// Multiplies the vectors with the given matrix, , performing a division by w. The matrix array is assumed to hold a
    /// 4x4 column major matrix as you can get from `Mat3D#val`. The vectors array is assumed to hold 3-component
    /// vectors. Offset specifies the offset into the array where the x-component of the first vector is located. The
    /// numVecs parameter specifies the number of vectors stored in the vectors array. The stride parameter specifies the
    /// number of floats between subsequent vectors and must be >= 3. This is the same as `Vec3#prj(Mat3D)` applied to
    /// multiple vectors. (`static prj(float[] mat, float[] vecs, int offset, int numVecs, int stride)`)
    /// @param mat the matrix
    /// @param vecs the vectors
    /// @param offset the offset into the vectors array
    /// @param numVecs the number of vectors
    /// @param stride the stride between vectors in floats
    pub fn prj_values_stride(mat: &[f32], vecs: &mut [f32], offset: i32, num_vecs: i32, stride: i32) {
        let mut cur_offset = offset as usize;
        for _ in 0..num_vecs {
                let inv_w = 1.0 / (vecs[cur_offset] * mat[M30] + vecs[cur_offset + 1] * mat[M31] + vecs[cur_offset + 2] * mat[M32] + mat[M33]);
                let x = (vecs[cur_offset] * mat[M00] + vecs[cur_offset + 1] * mat[M01] + vecs[cur_offset + 2] * mat[M02] + mat[M03]) * inv_w;
                let y = (vecs[cur_offset] * mat[M10] + vecs[cur_offset + 1] * mat[M11] + vecs[cur_offset + 2] * mat[M12] + mat[M13]) * inv_w;
                let z = (vecs[cur_offset] * mat[M20] + vecs[cur_offset + 1] * mat[M21] + vecs[cur_offset + 2] * mat[M22] + mat[M23]) * inv_w;
                vecs[cur_offset] = x;
                vecs[cur_offset + 1] = y;
                vecs[cur_offset + 2] = z;
            cur_offset += stride as usize;
        }
    }

    /// Multiplies the vector with the top most 3x3 sub-matrix of the given matrix. The matrix array is assumed to hold a
    /// 4x4 column major matrix as you can get from `Mat3D#val`. The vector array is assumed to hold a 3-component vector,
    /// with x being the first element, y being the second and z being the last component. The result is stored in the
    /// vector array. This is the same as `Vec3#rot(Mat3D)`. (`static rot(float[] mat, float[] vec)`)
    /// @param mat the matrix
    /// @param vec the vector.
    pub fn rot_values(mat: &[f32], vec: &mut [f32]) {
        let x = vec[0] * mat[M00] + vec[1] * mat[M01] + vec[2] * mat[M02];
        let y = vec[0] * mat[M10] + vec[1] * mat[M11] + vec[2] * mat[M12];
        let z = vec[0] * mat[M20] + vec[1] * mat[M21] + vec[2] * mat[M22];
        vec[0] = x;
        vec[1] = y;
        vec[2] = z;
    }

    /// Computes the inverse of the given matrix. The matrix array is assumed to hold a 4x4 column major matrix as you can
    /// get from `Mat3D#val`. (`static inv(float[] values)`)
    /// @param val the matrix values.
    /// @return false in case the inverse could not be calculated, true otherwise.
    pub fn inv_values(val: &mut [f32]) -> bool {
        let ldet = Self::det_values(val);
        if ldet == 0.0 {
            return false;
        }
        let mut tmp = [0.0f32; 16];
        tmp[M00] = val[M12] * val[M23] * val[M31] - val[M13] * val[M22] * val[M31] + val[M13] * val[M21] * val[M32] - val[M11] * val[M23] * val[M32] - val[M12] * val[M21] * val[M33] + val[M11] * val[M22] * val[M33];
        tmp[M01] = val[M03] * val[M22] * val[M31] - val[M02] * val[M23] * val[M31] - val[M03] * val[M21] * val[M32] + val[M01] * val[M23] * val[M32] + val[M02] * val[M21] * val[M33] - val[M01] * val[M22] * val[M33];
        tmp[M02] = val[M02] * val[M13] * val[M31] - val[M03] * val[M12] * val[M31] + val[M03] * val[M11] * val[M32] - val[M01] * val[M13] * val[M32] - val[M02] * val[M11] * val[M33] + val[M01] * val[M12] * val[M33];
        tmp[M03] = val[M03] * val[M12] * val[M21] - val[M02] * val[M13] * val[M21] - val[M03] * val[M11] * val[M22] + val[M01] * val[M13] * val[M22] + val[M02] * val[M11] * val[M23] - val[M01] * val[M12] * val[M23];
        tmp[M10] = val[M13] * val[M22] * val[M30] - val[M12] * val[M23] * val[M30] - val[M13] * val[M20] * val[M32] + val[M10] * val[M23] * val[M32] + val[M12] * val[M20] * val[M33] - val[M10] * val[M22] * val[M33];
        tmp[M11] = val[M02] * val[M23] * val[M30] - val[M03] * val[M22] * val[M30] + val[M03] * val[M20] * val[M32] - val[M00] * val[M23] * val[M32] - val[M02] * val[M20] * val[M33] + val[M00] * val[M22] * val[M33];
        tmp[M12] = val[M03] * val[M12] * val[M30] - val[M02] * val[M13] * val[M30] - val[M03] * val[M10] * val[M32] + val[M00] * val[M13] * val[M32] + val[M02] * val[M10] * val[M33] - val[M00] * val[M12] * val[M33];
        tmp[M13] = val[M02] * val[M13] * val[M20] - val[M03] * val[M12] * val[M20] + val[M03] * val[M10] * val[M22] - val[M00] * val[M13] * val[M22] - val[M02] * val[M10] * val[M23] + val[M00] * val[M12] * val[M23];
        tmp[M20] = val[M11] * val[M23] * val[M30] - val[M13] * val[M21] * val[M30] + val[M13] * val[M20] * val[M31] - val[M10] * val[M23] * val[M31] - val[M11] * val[M20] * val[M33] + val[M10] * val[M21] * val[M33];
        tmp[M21] = val[M03] * val[M21] * val[M30] - val[M01] * val[M23] * val[M30] - val[M03] * val[M20] * val[M31] + val[M00] * val[M23] * val[M31] + val[M01] * val[M20] * val[M33] - val[M00] * val[M21] * val[M33];
        tmp[M22] = val[M01] * val[M13] * val[M30] - val[M03] * val[M11] * val[M30] + val[M03] * val[M10] * val[M31] - val[M00] * val[M13] * val[M31] - val[M01] * val[M10] * val[M33] + val[M00] * val[M11] * val[M33];
        tmp[M23] = val[M03] * val[M11] * val[M20] - val[M01] * val[M13] * val[M20] - val[M03] * val[M10] * val[M21] + val[M00] * val[M13] * val[M21] + val[M01] * val[M10] * val[M23] - val[M00] * val[M11] * val[M23];
        tmp[M30] = val[M12] * val[M21] * val[M30] - val[M11] * val[M22] * val[M30] - val[M12] * val[M20] * val[M31] + val[M10] * val[M22] * val[M31] + val[M11] * val[M20] * val[M32] - val[M10] * val[M21] * val[M32];
        tmp[M31] = val[M01] * val[M22] * val[M30] - val[M02] * val[M21] * val[M30] + val[M02] * val[M20] * val[M31] - val[M00] * val[M22] * val[M31] - val[M01] * val[M20] * val[M32] + val[M00] * val[M21] * val[M32];
        tmp[M32] = val[M02] * val[M11] * val[M30] - val[M01] * val[M12] * val[M30] - val[M02] * val[M10] * val[M31] + val[M00] * val[M12] * val[M31] + val[M01] * val[M10] * val[M32] - val[M00] * val[M11] * val[M32];
        tmp[M33] = val[M01] * val[M12] * val[M20] - val[M02] * val[M11] * val[M20] + val[M02] * val[M10] * val[M21] - val[M00] * val[M12] * val[M21] - val[M01] * val[M10] * val[M22] + val[M00] * val[M11] * val[M22];
        let inv_det = 1.0 / ldet;
        val[M00] = tmp[M00] * inv_det;
        val[M01] = tmp[M01] * inv_det;
        val[M02] = tmp[M02] * inv_det;
        val[M03] = tmp[M03] * inv_det;
        val[M10] = tmp[M10] * inv_det;
        val[M11] = tmp[M11] * inv_det;
        val[M12] = tmp[M12] * inv_det;
        val[M13] = tmp[M13] * inv_det;
        val[M20] = tmp[M20] * inv_det;
        val[M21] = tmp[M21] * inv_det;
        val[M22] = tmp[M22] * inv_det;
        val[M23] = tmp[M23] * inv_det;
        val[M30] = tmp[M30] * inv_det;
        val[M31] = tmp[M31] * inv_det;
        val[M32] = tmp[M32] * inv_det;
        val[M33] = tmp[M33] * inv_det;
        true
    }

    /// Computes the determinante of the given matrix. The matrix array is assumed to hold a 4x4 column major matrix as you
    /// can get from `Mat3D#val`. (`static det(float[] values)`)
    /// @param val the matrix values.
    /// @return the determinante.
    pub fn det_values(val: &[f32]) -> f32 {
        val[M30] * val[M21] * val[M12] * val[M03] - val[M20] * val[M31] * val[M12] * val[M03] - val[M30] * val[M11] * val[M22] * val[M03] + val[M10] * val[M31] * val[M22] * val[M03] + val[M20] * val[M11] * val[M32] * val[M03] - val[M10] * val[M21] * val[M32] * val[M03] - val[M30] * val[M21] * val[M02] * val[M13] + val[M20] * val[M31] * val[M02] * val[M13] + val[M30] * val[M01] * val[M22] * val[M13] - val[M00] * val[M31] * val[M22] * val[M13] - val[M20] * val[M01] * val[M32] * val[M13] + val[M00] * val[M21] * val[M32] * val[M13] + val[M30] * val[M11] * val[M02] * val[M23] - val[M10] * val[M31] * val[M02] * val[M23] - val[M30] * val[M01] * val[M12] * val[M23] + val[M00] * val[M31] * val[M12] * val[M23] + val[M10] * val[M01] * val[M32] * val[M23] - val[M00] * val[M11] * val[M32] * val[M23] - val[M20] * val[M11] * val[M02] * val[M33] + val[M10] * val[M21] * val[M02] * val[M33] + val[M20] * val[M01] * val[M12] * val[M33] - val[M00] * val[M21] * val[M12] * val[M33] - val[M10] * val[M01] * val[M22] * val[M33] + val[M00] * val[M11] * val[M22] * val[M33]
    }

    /// Postmultiplies this matrix by a translation matrix. Postmultiplication is also used by OpenGL ES'
    /// glTranslate/glRotate/glScale (`translate(Vec3 translation)`)
    /// @param translation
    pub fn translate(&mut self, translation: &Vec3) -> &mut Self {
        self.translate_xyz(translation.x, translation.y, translation.z)
    }

    /// Postmultiplies this matrix by a translation matrix. Postmultiplication is also used by OpenGL ES' 1.x
    /// glTranslate/glRotate/glScale. (`translate(float x, float y, float z)`)
    /// @param x Translation in the x-axis.
    /// @param y Translation in the y-axis.
    /// @param z Translation in the z-axis.
    pub fn translate_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        let mut tmp2 = [0.0f32; 16];
        tmp2[M00] = 1.0;
        tmp2[M01] = 0.0;
        tmp2[M02] = 0.0;
        tmp2[M03] = x;
        tmp2[M10] = 0.0;
        tmp2[M11] = 1.0;
        tmp2[M12] = 0.0;
        tmp2[M13] = y;
        tmp2[M20] = 0.0;
        tmp2[M21] = 0.0;
        tmp2[M22] = 1.0;
        tmp2[M23] = z;
        tmp2[M30] = 0.0;
        tmp2[M31] = 0.0;
        tmp2[M32] = 0.0;
        tmp2[M33] = 1.0;

        Self::mul_values(&mut self.val, &tmp2);
        self
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix. Postmultiplication is also used by OpenGL ES'
    /// 1.x glTranslate/glRotate/glScale. (`rotate(Vec3 axis, float degrees)`)
    /// @param axis The vector axis to rotate around.
    /// @param degrees The angle in degrees.
    pub fn rotate(&mut self, axis: &Vec3, degrees: f32) -> &mut Self {
        if degrees == 0.0 {
            return self;
        }
        let mut quat = Quat::default();
        quat.set_axis(axis, degrees);
        self.rotate_quat(&quat)
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix. Postmultiplication is also used by OpenGL ES'
    /// 1.x glTranslate/glRotate/glScale. (`rotateRad(Vec3 axis, float radians)`)
    /// @param axis The vector axis to rotate around.
    /// @param radians The angle in radians.
    pub fn rotate_rad(&mut self, axis: &Vec3, radians: f32) -> &mut Self {
        if radians == 0.0 {
            return self;
        }
        let mut quat = Quat::default();
        quat.set_from_axis_rad_vec(axis, radians);
        self.rotate_quat(&quat)
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix. Postmultiplication is also used by OpenGL ES'
    /// 1.x glTranslate/glRotate/glScale (`rotate(float axisX, float axisY, float axisZ, float degrees)`)
    /// @param axisX The x-axis component of the vector to rotate around.
    /// @param axisY The y-axis component of the vector to rotate around.
    /// @param axisZ The z-axis component of the vector to rotate around.
    /// @param degrees The angle in degrees
    pub fn rotate_xyz(&mut self, axis_x: f32, axis_y: f32, axis_z: f32, degrees: f32) -> &mut Self {
        if degrees == 0.0 {
            return self;
        }
        let mut quat = Quat::default();
        quat.set_from_axis(axis_x, axis_y, axis_z, degrees);
        self.rotate_quat(&quat)
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix. Postmultiplication is also used by OpenGL ES'
    /// 1.x glTranslate/glRotate/glScale (`rotateRad(float axisX, float axisY, float axisZ, float radians)`)
    /// @param axisX The x-axis component of the vector to rotate around.
    /// @param axisY The y-axis component of the vector to rotate around.
    /// @param axisZ The z-axis component of the vector to rotate around.
    /// @param radians The angle in radians
    pub fn rotate_rad_xyz(&mut self, axis_x: f32, axis_y: f32, axis_z: f32, radians: f32) -> &mut Self {
        if radians == 0.0 {
            return self;
        }
        let mut quat = Quat::default();
        quat.set_from_axis_rad(axis_x, axis_y, axis_z, radians);
        self.rotate_quat(&quat)
    }

    /// Postmultiplies this matrix with a (counter-clockwise) rotation matrix. Postmultiplication is also used by OpenGL ES'
    /// 1.x glTranslate/glRotate/glScale. (`rotate(Quat rotation)`)
    /// @param rotation
    pub fn rotate_quat(&mut self, rotation: &Quat) -> &mut Self {
        let mut tmp2 = [0.0f32; 16];
        rotation.to_matrix(&mut tmp2);
        Self::mul_values(&mut self.val, &tmp2);
        self
    }

    /// Postmultiplies this matrix by the rotation between two vectors. (`rotate(Vec3 v1, Vec3 v2)`)
    /// @param v1 The base vector
    /// @param v2 The target vector
    pub fn rotate_between(&mut self, v1: &Vec3, v2: &Vec3) -> &mut Self {
        let mut quat = Quat::default();
        quat.set_from_cross_vec(v1, v2);
        self.rotate_quat(&quat)
    }

    /// Postmultiplies this matrix with a scale matrix. Postmultiplication is also used by OpenGL ES' 1.x
    /// glTranslate/glRotate/glScale. (`scale(Vec3 vec)`)
    pub fn scale(&mut self, vec: &Vec3) -> &mut Self {
        self.scale_xyz(vec.x, vec.y, vec.z)
    }

    /// Postmultiplies this matrix with a scale matrix. Postmultiplication is also used by OpenGL ES' 1.x
    /// glTranslate/glRotate/glScale. (`scale(float scaleX, float scaleY, float scaleZ)`)
    /// @param scaleX The scale in the x-axis.
    /// @param scaleY The scale in the y-axis.
    /// @param scaleZ The scale in the z-axis.
    pub fn scale_xyz(&mut self, scale_x: f32, scale_y: f32, scale_z: f32) -> &mut Self {
        let mut tmp2 = [0.0f32; 16];
        tmp2[M00] = scale_x;
        tmp2[M01] = 0.0;
        tmp2[M02] = 0.0;
        tmp2[M03] = 0.0;
        tmp2[M10] = 0.0;
        tmp2[M11] = scale_y;
        tmp2[M12] = 0.0;
        tmp2[M13] = 0.0;
        tmp2[M20] = 0.0;
        tmp2[M21] = 0.0;
        tmp2[M22] = scale_z;
        tmp2[M23] = 0.0;
        tmp2[M30] = 0.0;
        tmp2[M31] = 0.0;
        tmp2[M32] = 0.0;
        tmp2[M33] = 1.0;

        Self::mul_values(&mut self.val, &tmp2);
        self
    }

    /// Copies the 4x3 upper-left sub-matrix into float array. The destination array is supposed to be a column major
    /// matrix.
    /// @param dst the destination matrix
    pub fn extract4x3_matrix(&self, dst: &mut [f32]) {
        let val = &self.val;
        dst[0] = val[M00];
        dst[1] = val[M10];
        dst[2] = val[M20];
        dst[3] = val[M01];
        dst[4] = val[M11];
        dst[5] = val[M21];
        dst[6] = val[M02];
        dst[7] = val[M12];
        dst[8] = val[M22];
        dst[9] = val[M03];
        dst[10] = val[M13];
        dst[11] = val[M23];
    }

    /// @return True if this matrix has any rotation or scaling, false otherwise
    pub fn has_rotation_or_scaling(&self) -> bool {
        let val = &self.val;
        !(Mathf::equal(val[M00], 1.0)
            && Mathf::equal(val[M11], 1.0)
            && Mathf::equal(val[M22], 1.0)
            && Mathf::zero(val[M01])
            && Mathf::zero(val[M02])
            && Mathf::zero(val[M10])
            && Mathf::zero(val[M12])
            && Mathf::zero(val[M20])
            && Mathf::zero(val[M21]))
    }

    /// Multiplies this vector by the given matrix dividing by w, assuming the fourth (w) component of the vector is 1.
    /// This is mostly used to project/unproject vectors via a perspective projection matrix. (`static prj(Vec3 v, Mat3D matrix)`)
    /// @param matrix The matrix.
    /// @return This vector for chaining
    pub fn prj<'a>(v: &'a mut Vec3, matrix: &Mat3D) -> &'a mut Vec3 {
        let lmat = &matrix.val;
        let lw = 1.0 / (v.x * lmat[M30] + v.y * lmat[M31] + v.z * lmat[M32] + lmat[M33]);
        v.set_xyz((v.x * lmat[M00] + v.y * lmat[M01] + v.z * lmat[M02] + lmat[M03]) * lw, (v.x * lmat[M10] + v.y * lmat[M11] + v.z * lmat[M12] + lmat[M13]) * lw, (v.x * lmat[M20] + v.y * lmat[M21] + v.z * lmat[M22] + lmat[M23]) * lw)
    }

    /// Multiplies this vector by the first three columns of the matrix, essentially only applying rotation and scaling.
    /// (`static rot(Vec3 v, Mat3D matrix)`)
    /// @param matrix The matrix
    /// @return This vector for chaining
    pub fn rot<'a>(v: &'a mut Vec3, matrix: &Mat3D) -> &'a mut Vec3 {
        let lmat = &matrix.val;
        v.set_xyz(v.x * lmat[M00] + v.y * lmat[M01] + v.z * lmat[M02], v.x * lmat[M10] + v.y * lmat[M11] + v.z * lmat[M12], v.x * lmat[M20] + v.y * lmat[M21] + v.z * lmat[M22])
    }

    /// Multiplies this vector by the transpose of the first three columns of the matrix. Note: only works for
    /// translation and rotation, does not work for scaling. For those, use `#rot(Mat3D)` with `Mat3D#inv()`.
    /// @param matrix The transformation matrix
    /// @return The vector for chaining
    pub fn unrotate<'a>(v: &'a mut Vec3, matrix: &Mat3D) -> &'a mut Vec3 {
        let lmat = &matrix.val;
        v.set_xyz(v.x * lmat[M00] + v.y * lmat[M10] + v.z * lmat[M20], v.x * lmat[M01] + v.y * lmat[M11] + v.z * lmat[M21], v.x * lmat[M02] + v.y * lmat[M12] + v.z * lmat[M22])
    }

    /// Translates this vector in the direction opposite to the translation of the matrix and the multiplies this vector
    /// by the transpose of the first three columns of the matrix. Note: only works for translation and rotation, does not
    /// work for scaling. For those, use `#mul(Mat3D)` with `Mat3D#inv()`. (Java subtracts `M03` from all three
    /// components; kept.)
    /// @param matrix The transformation matrix
    /// @return The vector for chaining
    pub fn untransform<'a>(v: &'a mut Vec3, matrix: &Mat3D) -> &'a mut Vec3 {
        let lmat = &matrix.val;
        v.x -= lmat[M03];
        v.y -= lmat[M03];
        v.z -= lmat[M03];
        v.set_xyz(v.x * lmat[M00] + v.y * lmat[M10] + v.z * lmat[M20], v.x * lmat[M01] + v.y * lmat[M11] + v.z * lmat[M21], v.x * lmat[M02] + v.y * lmat[M12] + v.z * lmat[M22])
    }
}

impl fmt::Display for Mat3D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = |i: usize| float_to_string(self.val[i]);
        write!(
            f,
            "[{}|{}|{}|{}]\n[{}|{}|{}|{}]\n[{}|{}|{}|{}]\n[{}|{}|{}|{}]\n",
            v(M00),
            v(M01),
            v(M02),
            v(M03),
            v(M10),
            v(M11),
            v(M12),
            v(M13),
            v(M20),
            v(M21),
            v(M22),
            v(M23),
            v(M30),
            v(M31),
            v(M32),
            v(M33)
        )
    }
}
