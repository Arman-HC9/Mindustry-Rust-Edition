// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Quat.java

//! A simple quaternion class.
//! @see <a href="http://en.wikipedia.org/wiki/Quaternion">http://en.wikipedia.org/wiki/Quaternion</a>
//! @author badlogicgames@gmail.com
//! @author vesuvio
//! @author xoppa
//!
//! Port notes: `Math.*` goes through `rt::fdlibm` (StrictMath); the float/double mixing of the Java expressions is kept
//! (`Math.sqrt(1.0 + xx …)` is computed in double…). The static temporaries are locals.

use std::fmt;

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mat::{self, Mat};
use arc_core::math::mathf::{self, Mathf};
use arc_core::rt::fdlibm;
use arc_core::rt::java::{float_to_raw_int_bits, float_to_string};

use crate::math::geom::mat3_d::{self as m3, Mat3D};

#[derive(Clone, Copy, Debug)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    /// `Quat()`: the identity.
    fn default() -> Self {
        Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }
    }
}

fn sin(x: f32) -> f32 {
    fdlibm::sin(x as f64) as f32
}

fn cos(x: f32) -> f32 {
    fdlibm::cos(x as f64) as f32
}

impl Quat {
    /// Constructor, sets the four components of the quaternion.
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Quat { x, y, z, w }
    }

    /// Constructor, sets the quaternion from the given axis vector and the angle around that axis in degrees.
    /// (`Quat(Vec3 axis, float angle)`)
    pub fn from_axis(axis: &Vec3, angle: f32) -> Self {
        let mut q = Self::default();
        q.set_axis(axis, angle);
        q
    }

    /// @return the euclidean length of the specified quaternion (`len(float x, float y, float z, float w)`)
    pub fn len_of(x: f32, y: f32, z: f32, w: f32) -> f32 {
        fdlibm::sqrt((x * x + y * y + z * z + w * w) as f64) as f32
    }

    /// `len2(float x, float y, float z, float w)`
    pub fn len2_of(x: f32, y: f32, z: f32, w: f32) -> f32 {
        x * x + y * y + z * z + w * w
    }

    /// Get the dot product between the two quaternions (commutative).
    /// (`dot(float x1, float y1, float z1, float w1, float x2, float y2, float z2, float w2)`)
    #[allow(clippy::too_many_arguments)]
    pub fn dot_of(x1: f32, y1: f32, z1: f32, w1: f32, x2: f32, y2: f32, z2: f32, w2: f32) -> f32 {
        x1 * x2 + y1 * y2 + z1 * z2 + w1 * w2
    }

    /// Sets the components of the quaternion
    pub fn set(&mut self, x: f32, y: f32, z: f32, w: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self.z = z;
        self.w = w;
        self
    }

    /// `set(Quat quat)`
    pub fn set_quat(&mut self, quat: &Quat) -> &mut Self {
        self.set(quat.x, quat.y, quat.z, quat.w)
    }

    /// Sets the quaternion components from the given axis and angle around that axis. (`set(Vec3 axis, float angle)`)
    /// @param angle The angle in degrees
    pub fn set_axis(&mut self, axis: &Vec3, angle: f32) -> &mut Self {
        self.set_from_axis(axis.x, axis.y, axis.z, angle)
    }

    /// @return a copy of this quaternion
    pub fn cpy(&self) -> Quat {
        *self
    }

    /// @return the euclidean length of this quaternion
    pub fn len(&self) -> f32 {
        fdlibm::sqrt((self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w) as f64) as f32
    }

    /// Sets the quaternion to the given euler angles in degrees.
    /// @param yaw the rotation around the y axis in degrees
    /// @param pitch the rotation around the x axis in degrees
    /// @param roll the rotation around the z axis degrees
    pub fn set_euler_angles(&mut self, yaw: f32, pitch: f32, roll: f32) -> &mut Self {
        self.set_euler_angles_rad(yaw * mathf::degreesToRadians, pitch * mathf::degreesToRadians, roll * mathf::degreesToRadians)
    }

    /// Sets the quaternion to the given euler angles in radians.
    /// @param yaw the rotation around the y axis in radians
    /// @param pitch the rotation around the x axis in radians
    /// @param roll the rotation around the z axis in radians
    pub fn set_euler_angles_rad(&mut self, yaw: f32, pitch: f32, roll: f32) -> &mut Self {
        let hr = roll * 0.5;
        let shr = sin(hr);
        let chr = cos(hr);
        let hp = pitch * 0.5;
        let shp = sin(hp);
        let chp = cos(hp);
        let hy = yaw * 0.5;
        let shy = sin(hy);
        let chy = cos(hy);
        let chy_shp = chy * shp;
        let shy_chp = shy * chp;
        let chy_chp = chy * chp;
        let shy_shp = shy * shp;

        self.x = (chy_shp * chr) + (shy_chp * shr); // cos(yaw/2) * sin(pitch/2) * cos(roll/2) + sin(yaw/2) * cos(pitch/2) * sin(roll/2)
        self.y = (shy_chp * chr) - (chy_shp * shr); // sin(yaw/2) * cos(pitch/2) * cos(roll/2) - cos(yaw/2) * sin(pitch/2) * sin(roll/2)
        self.z = (chy_chp * shr) - (shy_shp * chr); // cos(yaw/2) * cos(pitch/2) * sin(roll/2) - sin(yaw/2) * sin(pitch/2) * cos(roll/2)
        self.w = (chy_chp * chr) + (shy_shp * shr); // cos(yaw/2) * cos(pitch/2) * cos(roll/2) + sin(yaw/2) * sin(pitch/2) * sin(roll/2)
        self
    }

    /// Get the pole of the gimbal lock, if any.
    /// @return positive (+1) for north pole, negative (-1) for south pole, zero (0) when no gimbal lock
    pub fn get_gimbal_pole(&self) -> i32 {
        let t = self.y * self.x + self.z * self.w;
        if t > 0.499 {
            1
        } else if t < -0.499 {
            -1
        } else {
            0
        }
    }

    /// Get the roll euler angle in radians, which is the rotation around the z axis. Requires that this quaternion is
    /// normalized.
    pub fn get_roll_rad(&self) -> f32 {
        let pole = self.get_gimbal_pole();
        if pole == 0 {
            Mathf::atan2(1.0 - 2.0 * (self.x * self.x + self.z * self.z), 2.0 * (self.w * self.z + self.y * self.x))
        } else {
            pole as f32 * 2.0 * Mathf::atan2(self.w, self.y)
        }
    }

    /// Get the roll euler angle in degrees, which is the rotation around the z axis. Requires that this quaternion is
    /// normalized.
    pub fn get_roll(&self) -> f32 {
        self.get_roll_rad() * mathf::radiansToDegrees
    }

    /// Get the pitch euler angle in radians, which is the rotation around the x axis. Requires that this quaternion is
    /// normalized.
    pub fn get_pitch_rad(&self) -> f32 {
        let pole = self.get_gimbal_pole();
        if pole == 0 {
            fdlibm::asin(Mathf::clamp(2.0 * (self.w * self.x - self.z * self.y), -1.0, 1.0) as f64) as f32
        } else {
            pole as f32 * mathf::PI * 0.5
        }
    }

    /// Get the pitch euler angle in degrees, which is the rotation around the x axis. Requires that this quaternion is
    /// normalized.
    pub fn get_pitch(&self) -> f32 {
        self.get_pitch_rad() * mathf::radiansToDegrees
    }

    /// Get the yaw euler angle in radians, which is the rotation around the y axis. Requires that this quaternion is
    /// normalized.
    pub fn get_yaw_rad(&self) -> f32 {
        if self.get_gimbal_pole() == 0 {
            Mathf::atan2(1.0 - 2.0 * (self.y * self.y + self.x * self.x), 2.0 * (self.y * self.w + self.x * self.z))
        } else {
            0.0
        }
    }

    /// Get the yaw euler angle in degrees, which is the rotation around the y axis. Requires that this quaternion is
    /// normalized.
    pub fn get_yaw(&self) -> f32 {
        self.get_yaw_rad() * mathf::radiansToDegrees
    }

    /// @return the length of this quaternion without square root
    pub fn len2(&self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
    }

    /// Normalizes this quaternion to unit length
    pub fn nor(&mut self) -> &mut Self {
        let mut len = self.len2();
        if len != 0.0 && !Mathf::equal(len, 1.0) {
            len = fdlibm::sqrt(len as f64) as f32;
            self.w /= len;
            self.x /= len;
            self.y /= len;
            self.z /= len;
        }
        self
    }

    /// Conjugate the quaternion.
    // TODO : this would better fit into the Vec3 class
    pub fn conjugate(&mut self) -> &mut Self {
        self.x = -self.x;
        self.y = -self.y;
        self.z = -self.z;
        self
    }

    /// Transforms the given vector using this quaternion
    pub fn transform<'a>(&self, v: &'a mut Vec3) -> &'a mut Vec3 {
        let mut tmp2 = *self;
        tmp2.conjugate();
        let tmp1 = Quat::new(v.x, v.y, v.z, 0.0);
        tmp2.mul_left(&tmp1).mul_left(self);

        v.x = tmp2.x;
        v.y = tmp2.y;
        v.z = tmp2.z;
        v
    }

    /// Multiplies this quaternion with another one in the form of this = this * other
    /// (`mul(Quat other)`)
    pub fn mul(&mut self, other: &Quat) -> &mut Self {
        let new_x = self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y;
        let new_y = self.w * other.y + self.y * other.w + self.z * other.x - self.x * other.z;
        let new_z = self.w * other.z + self.z * other.w + self.x * other.y - self.y * other.x;
        let new_w = self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z;
        self.x = new_x;
        self.y = new_y;
        self.z = new_z;
        self.w = new_w;
        self
    }

    /// Multiplies this quaternion with another one in the form of this = this * other
    /// (`mul(float x, float y, float z, float w)`)
    pub fn mul_xyzw(&mut self, x: f32, y: f32, z: f32, w: f32) -> &mut Self {
        self.mul(&Quat::new(x, y, z, w))
    }

    /// Multiplies this quaternion with another one in the form of this = other * this
    /// (`mulLeft(Quat other)`)
    pub fn mul_left(&mut self, other: &Quat) -> &mut Self {
        let new_x = other.w * self.x + other.x * self.w + other.y * self.z - other.z * self.y;
        let new_y = other.w * self.y + other.y * self.w + other.z * self.x - other.x * self.z;
        let new_z = other.w * self.z + other.z * self.w + other.x * self.y - other.y * self.x;
        let new_w = other.w * self.w - other.x * self.x - other.y * self.y - other.z * self.z;
        self.x = new_x;
        self.y = new_y;
        self.z = new_z;
        self.w = new_w;
        self
    }

    /// Multiplies this quaternion with another one in the form of this = other * this
    /// (`mulLeft(float x, float y, float z, float w)`)
    pub fn mul_left_xyzw(&mut self, x: f32, y: f32, z: f32, w: f32) -> &mut Self {
        self.mul_left(&Quat::new(x, y, z, w))
    }

    /// Add the x,y,z,w components of the passed in quaternion to the ones of this quaternion (`add(Quat quat)`)
    pub fn add(&mut self, quat: &Quat) -> &mut Self {
        self.x += quat.x;
        self.y += quat.y;
        self.z += quat.z;
        self.w += quat.w;
        self
    }

    /// Adds to this quaternion the given components (`add(float qx, float qy, float qz, float qw)`)
    pub fn add_xyzw(&mut self, qx: f32, qy: f32, qz: f32, qw: f32) -> &mut Self {
        self.x += qx;
        self.y += qy;
        self.z += qz;
        self.w += qw;
        self
    }

    /// Fills a 4x4 matrix with the rotation matrix represented by this quaternion.
    /// @param matrix Matrix to fill
    pub fn to_matrix(&self, matrix: &mut [f32]) {
        let (x, y, z, w) = (self.x, self.y, self.z, self.w);
        let xx = x * x;
        let xy = x * y;
        let xz = x * z;
        let xw = x * w;
        let yy = y * y;
        let yz = y * z;
        let yw = y * w;
        let zz = z * z;
        let zw = z * w;
        // Set matrix from quaternion
        matrix[m3::M00] = 1.0 - 2.0 * (yy + zz);
        matrix[m3::M01] = 2.0 * (xy - zw);
        matrix[m3::M02] = 2.0 * (xz + yw);
        matrix[m3::M03] = 0.0;
        matrix[m3::M10] = 2.0 * (xy + zw);
        matrix[m3::M11] = 1.0 - 2.0 * (xx + zz);
        matrix[m3::M12] = 2.0 * (yz - xw);
        matrix[m3::M13] = 0.0;
        matrix[m3::M20] = 2.0 * (xz - yw);
        matrix[m3::M21] = 2.0 * (yz + xw);
        matrix[m3::M22] = 1.0 - 2.0 * (xx + yy);
        matrix[m3::M23] = 0.0;
        matrix[m3::M30] = 0.0;
        matrix[m3::M31] = 0.0;
        matrix[m3::M32] = 0.0;
        matrix[m3::M33] = 1.0;
    }

    /// Sets the quaternion to an identity Quaternion
    pub fn idt(&mut self) -> &mut Self {
        self.set(0.0, 0.0, 0.0, 1.0)
    }

    /// @return If this quaternion is an identity Quaternion
    pub fn is_identity(&self) -> bool {
        Mathf::zero(self.x) && Mathf::zero(self.y) && Mathf::zero(self.z) && Mathf::equal(self.w, 1.0)
    }

    /// @return If this quaternion is an identity Quaternion (`isIdentity(float tolerance)`)
    pub fn is_identity_tol(&self, tolerance: f32) -> bool {
        Mathf::zero_tol(self.x, tolerance)
            && Mathf::zero_tol(self.y, tolerance)
            && Mathf::zero_tol(self.z, tolerance)
            && Mathf::equal_tol(self.w, 1.0, tolerance)
    }

    // todo : the setFromAxis(v3,float) method should replace the set(v3,float) method

    /// Sets the quaternion components from the given axis and angle around that axis.
    /// (`setFromAxis(Vec3 axis, float degrees)`)
    pub fn set_from_axis_vec(&mut self, axis: &Vec3, degrees: f32) -> &mut Self {
        self.set_from_axis(axis.x, axis.y, axis.z, degrees)
    }

    /// Sets the quaternion components from the given axis and angle around that axis.
    /// (`setFromAxisRad(Vec3 axis, float radians)`)
    pub fn set_from_axis_rad_vec(&mut self, axis: &Vec3, radians: f32) -> &mut Self {
        self.set_from_axis_rad(axis.x, axis.y, axis.z, radians)
    }

    /// Sets the quaternion components from the given axis and angle around that axis.
    /// (`setFromAxis(float x, float y, float z, float degrees)`)
    pub fn set_from_axis(&mut self, x: f32, y: f32, z: f32, degrees: f32) -> &mut Self {
        self.set_from_axis_rad(x, y, z, degrees * mathf::degreesToRadians)
    }

    /// Sets the quaternion components from the given axis and angle around that axis.
    /// (`setFromAxisRad(float x, float y, float z, float radians)`)
    pub fn set_from_axis_rad(&mut self, x: f32, y: f32, z: f32, radians: f32) -> &mut Self {
        let mut d = Vec3::len_of(x, y, z);
        if d == 0.0 {
            return self.idt();
        }
        d = 1.0 / d;
        let l_ang = if radians < 0.0 { mathf::PI2 - (-radians % mathf::PI2) } else { radians % mathf::PI2 };
        let l_sin = sin(l_ang / 2.0);
        let l_cos = cos(l_ang / 2.0);
        self.set(d * x * l_sin, d * y * l_sin, d * z * l_sin, l_cos).nor()
    }

    /// Sets the Quaternion from the given matrix, optionally removing any scaling.
    /// (`setFromMatrix(boolean normalizeAxes, Mat3D matrix)`)
    pub fn set_from_matrix_norm(&mut self, normalize_axes: bool, matrix: &Mat3D) -> &mut Self {
        let v = &matrix.val;
        self.set_from_axes_norm(normalize_axes, v[m3::M00], v[m3::M01], v[m3::M02], v[m3::M10], v[m3::M11], v[m3::M12], v[m3::M20], v[m3::M21], v[m3::M22])
    }

    /// Sets the Quaternion from the given rotation matrix, which must not contain scaling. (`setFromMatrix(Mat3D matrix)`)
    pub fn set_from_matrix(&mut self, matrix: &Mat3D) -> &mut Self {
        self.set_from_matrix_norm(false, matrix)
    }

    /// Sets the Quaternion from the given matrix, optionally removing any scaling.
    /// (`setFromMatrix(boolean normalizeAxes, Mat matrix)`)
    pub fn set_from_mat_norm(&mut self, normalize_axes: bool, matrix: &Mat) -> &mut Self {
        let v = &matrix.val;
        self.set_from_axes_norm(normalize_axes, v[mat::M00], v[mat::M01], v[mat::M02], v[mat::M10], v[mat::M11], v[mat::M12], v[mat::M20], v[mat::M21], v[mat::M22])
    }

    /// Sets the Quaternion from the given rotation matrix, which must not contain scaling. (`setFromMatrix(Mat matrix)`)
    pub fn set_from_mat(&mut self, matrix: &Mat) -> &mut Self {
        self.set_from_mat_norm(false, matrix)
    }

    /// Sets the Quaternion from the given x-, y- and z-axis which have to be orthonormal.
    ///
    /// Taken from Bones framework for JPCT, see http://www.aptalkarga.com/bones/ which in turn took it from Graphics Gem
    /// code at ftp://ftp.cis.upenn.edu/pub/graphics/shoemake/quatut.ps.Z.
    #[allow(clippy::too_many_arguments)]
    pub fn set_from_axes(&mut self, xx: f32, xy: f32, xz: f32, yx: f32, yy: f32, yz: f32, zx: f32, zy: f32, zz: f32) -> &mut Self {
        self.set_from_axes_norm(false, xx, xy, xz, yx, yy, yz, zx, zy, zz)
    }

    /// Sets the Quaternion from the given x-, y- and z-axis.
    ///
    /// Taken from Bones framework for JPCT, see http://www.aptalkarga.com/bones/ which in turn took it from Graphics Gem
    /// code at ftp://ftp.cis.upenn.edu/pub/graphics/shoemake/quatut.ps.Z.
    /// (`setFromAxes(boolean normalizeAxes, …)`)
    #[allow(clippy::too_many_arguments)]
    pub fn set_from_axes_norm(
        &mut self,
        normalize_axes: bool,
        mut xx: f32,
        mut xy: f32,
        mut xz: f32,
        mut yx: f32,
        mut yy: f32,
        mut yz: f32,
        mut zx: f32,
        mut zy: f32,
        mut zz: f32,
    ) -> &mut Self {
        if normalize_axes {
            let lx = 1.0 / Vec3::len_of(xx, xy, xz);
            let ly = 1.0 / Vec3::len_of(yx, yy, yz);
            let lz = 1.0 / Vec3::len_of(zx, zy, zz);
            xx *= lx;
            xy *= lx;
            xz *= lx;
            yx *= ly;
            yy *= ly;
            yz *= ly;
            zx *= lz;
            zy *= lz;
            zz *= lz;
        }
        // the trace is the sum of the diagonal elements; see
        // http://mathworld.wolfram.com/MatrixTrace.html
        let t = xx + yy + zz;

        // we protect the division by s by ensuring that s>=1
        if t >= 0.0 {
            // |w| >= .5
            let mut s = fdlibm::sqrt((t + 1.0) as f64) as f32; // |s|>=1 ...
            self.w = 0.5 * s;
            s = 0.5 / s; // so this division isn't bad
            self.x = (zy - yz) * s;
            self.y = (xz - zx) * s;
            self.z = (yx - xy) * s;
        } else if (xx > yy) && (xx > zz) {
            let mut s = fdlibm::sqrt(1.0 + xx as f64 - yy as f64 - zz as f64) as f32; // |s|>=1
            self.x = s * 0.5; // |x| >= .5
            s = 0.5 / s;
            self.y = (yx + xy) * s;
            self.z = (xz + zx) * s;
            self.w = (zy - yz) * s;
        } else if yy > zz {
            let mut s = fdlibm::sqrt(1.0 + yy as f64 - xx as f64 - zz as f64) as f32; // |s|>=1
            self.y = s * 0.5; // |y| >= .5
            s = 0.5 / s;
            self.x = (yx + xy) * s;
            self.z = (zy + yz) * s;
            self.w = (xz - zx) * s;
        } else {
            let mut s = fdlibm::sqrt(1.0 + zz as f64 - xx as f64 - yy as f64) as f32; // |s|>=1
            self.z = s * 0.5; // |z| >= .5
            s = 0.5 / s;
            self.x = (xz + zx) * s;
            self.y = (zy + yz) * s;
            self.w = (yx - xy) * s;
        }

        self
    }

    /// Set this quaternion to the rotation between two vectors.
    /// @param v1 The base vector, which should be normalized.
    /// @param v2 The target vector, which should be normalized.
    /// (`setFromCross(Vec3 v1, Vec3 v2)`)
    pub fn set_from_cross_vec(&mut self, v1: &Vec3, v2: &Vec3) -> &mut Self {
        let dot = Mathf::clamp(v1.dot(v2), -1.0, 1.0);
        let angle = fdlibm::acos(dot as f64) as f32;
        self.set_from_axis_rad(v1.y * v2.z - v1.z * v2.y, v1.z * v2.x - v1.x * v2.z, v1.x * v2.y - v1.y * v2.x, angle)
    }

    /// Set this quaternion to the rotation between two vectors.
    /// (`setFromCross(float x1, float y1, float z1, float x2, float y2, float z2)`)
    pub fn set_from_cross(&mut self, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) -> &mut Self {
        let dot = Mathf::clamp(Vec3::dot_of(x1, y1, z1, x2, y2, z2), -1.0, 1.0);
        let angle = fdlibm::acos(dot as f64) as f32;
        self.set_from_axis_rad(y1 * z2 - z1 * y2, z1 * x2 - x1 * z2, x1 * y2 - y1 * x2, angle)
    }

    /// Spherical linear interpolation between this quaternion and the other quaternion, based on the alpha value in the
    /// range [0,1]. Taken from Bones framework for JPCT, see http://www.aptalkarga.com/bones/
    /// @param end the end quaternion
    /// @param alpha alpha in the range [0,1]
    pub fn slerp(&mut self, end: &Quat, alpha: f32) -> &mut Self {
        let d = self.x * end.x + self.y * end.y + self.z * end.z + self.w * end.w;
        let abs_dot = if d < 0.0 { -d } else { d };

        // Set the first and second scale for the interpolation
        let mut scale0 = 1.0 - alpha;
        let mut scale1 = alpha;

        // Check if the angle between the 2 quaternions was big enough to
        // warrant such calculations
        if ((1.0 - abs_dot) as f64) > 0.1 {
            // Get the angle between the 2 quaternions,
            // and then store the sin() of that angle
            let angle = fdlibm::acos(abs_dot as f64) as f32;
            let inv_sin_theta = 1.0 / sin(angle);

            // Calculate the scale for q1 and q2, according to the angle and
            // it's sine value
            scale0 = sin((1.0 - alpha) * angle) * inv_sin_theta;
            scale1 = sin(alpha * angle) * inv_sin_theta;
        }

        if d < 0.0 {
            scale1 = -scale1;
        }

        // Calculate the x, y, z and w values for the quaternion by using a
        // special form of Linear interpolation for quaternions.
        self.x = (scale0 * self.x) + (scale1 * end.x);
        self.y = (scale0 * self.y) + (scale1 * end.y);
        self.z = (scale0 * self.z) + (scale1 * end.z);
        self.w = (scale0 * self.w) + (scale1 * end.w);

        // Return the interpolated quaternion
        self
    }

    /// Spherical linearly interpolates multiple quaternions and stores the result in this Quaternion. Will not destroy the
    /// data previously inside the elements of q. result = (q_1^w_1)*(q_2^w_2)* ... *(q_n^w_n) where w_i=1/n.
    /// (`slerp(Quat[] q)`)
    pub fn slerp_all(&mut self, q: &[Quat]) -> &mut Self {
        // Calculate exponents and multiply everything from left to right
        let w = 1.0 / q.len() as f32;
        self.set_quat(&q[0]).exp(w);
        for qi in &q[1..] {
            let mut tmp1 = *qi;
            tmp1.exp(w);
            self.mul(&tmp1);
        }
        self.nor();
        self
    }

    /// Spherical linearly interpolates multiple quaternions by the given weights and stores the result in this
    /// Quaternion. Will not destroy the data previously inside the elements of q or w. result =
    /// (q_1^w_1)*(q_2^w_2)* ... *(q_n^w_n) where the sum of w_i is 1. Lists must be equal in length.
    /// (`slerp(Quat[] q, float[] w)`)
    pub fn slerp_weighted(&mut self, q: &[Quat], w: &[f32]) -> &mut Self {
        // Calculate exponents and multiply everything from left to right
        self.set_quat(&q[0]).exp(w[0]);
        for i in 1..q.len() {
            let mut tmp1 = q[i];
            tmp1.exp(w[i]);
            self.mul(&tmp1);
        }
        self.nor();
        self
    }

    /// Calculates (this quaternion)^alpha where alpha is a real number and stores the result in this quaternion. See
    /// http://en.wikipedia.org/wiki/Quaternion#Exponential.2C_logarithm.2C_and_power
    /// @param alpha Exponent
    pub fn exp(&mut self, alpha: f32) -> &mut Self {
        // Calculate |q|^alpha
        let norm = self.len();
        let norm_exp = fdlibm::pow(norm as f64, alpha as f64) as f32;

        // Calculate theta
        let theta = fdlibm::acos((self.w / norm) as f64) as f32;

        // Calculate coefficient of basis elements
        let coeff = if (theta.abs() as f64) < 0.001 {
            // If theta is small enough, use the limit of sin(alpha*theta) / sin(theta) instead of actual value
            norm_exp * alpha / norm
        } else {
            (norm_exp as f64 * fdlibm::sin((alpha * theta) as f64) / (norm as f64 * fdlibm::sin(theta as f64))) as f32
        };

        // Write results
        self.w = (norm_exp as f64 * fdlibm::cos((alpha * theta) as f64)) as f32;
        self.x *= coeff;
        self.y *= coeff;
        self.z *= coeff;

        // Fix any possible discrepancies
        self.nor();

        self
    }

    /// `hashCode()`
    pub fn java_hash_code(&self) -> i32 {
        let prime = 31i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.w));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.x));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.y));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.z));
        result
    }

    /// Get the dot product between this and the other quaternion (commutative). (`dot(Quat other)`)
    pub fn dot(&self, other: &Quat) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// Get the dot product between this and the other quaternion (commutative).
    /// (`dot(float x, float y, float z, float w)`)
    pub fn dot_xyzw(&self, x: f32, y: f32, z: f32, w: f32) -> f32 {
        self.x * x + self.y * y + self.z * z + self.w * w
    }

    /// Multiplies the components of this quaternion with the given scalar. (`mul(float scalar)`)
    pub fn mul_scalar(&mut self, scalar: f32) -> &mut Self {
        self.x *= scalar;
        self.y *= scalar;
        self.z *= scalar;
        self.w *= scalar;
        self
    }

    /// Get the axis angle representation of the rotation in degrees. The supplied vector will receive the axis (x, y and z
    /// values) of the rotation and the value returned is the angle in degrees around that axis. Note that this method will
    /// alter the supplied vector, the existing value of the vector is ignored. This will normalize this quaternion if
    /// needed. The received axis is a unit vector. However, if this is an identity quaternion (no rotation), then the
    /// length of the axis may be zero.
    /// @param axis vector which will receive the axis
    /// @return the angle in degrees
    /// @see <a href="http://en.wikipedia.org/wiki/Axis%E2%80%93angle_representation">wikipedia</a>
    /// @see <a href="http://www.euclideanspace.com/maths/geometry/rotations/conversions/quaternionToAngle">calculation</a>
    pub fn get_axis_angle(&mut self, axis: &mut Vec3) -> f32 {
        self.get_axis_angle_rad(axis) * mathf::radiansToDegrees
    }

    /// Get the axis-angle representation of the rotation in radians. (see `getAxisAngle`)
    pub fn get_axis_angle_rad(&mut self, axis: &mut Vec3) -> f32 {
        if self.w > 1.0 {
            self.nor(); // if w>1 acos and sqrt will produce errors, this cant happen if quaternion is normalised
        }
        let angle = (2.0 * fdlibm::acos(self.w as f64)) as f32;
        let s = fdlibm::sqrt((1.0 - self.w * self.w) as f64); // assuming quaternion normalised then w is less than 1, so term always positive.
        if s < mathf::FLOAT_ROUNDING_ERROR as f64 {
            // test to avoid divide by zero, s is always positive due to sqrt
            // if s close to zero then direction of axis not important
            axis.x = self.x; // if it is important that axis is normalised then replace with x=1; y=z=0;
            axis.y = self.y;
            axis.z = self.z;
        } else {
            axis.x = (self.x as f64 / s) as f32; // normalise axis
            axis.y = (self.y as f64 / s) as f32;
            axis.z = (self.z as f64 / s) as f32;
        }

        angle
    }

    /// Get the angle in radians of the rotation this quaternion represents. Does not normalize the quaternion. Use
    /// `getAxisAngleRad(Vec3)` to get both the axis and the angle of this rotation. Use
    /// `getAngleAroundRad(Vec3)` to get the angle around a specific axis.
    /// @return the angle in radians of the rotation
    pub fn get_angle_rad(&self) -> f32 {
        (2.0 * fdlibm::acos((if self.w > 1.0 { self.w / self.len() } else { self.w }) as f64)) as f32
    }

    /// Get the angle in degrees of the rotation this quaternion represents. Use `getAxisAngle(Vec3)` to get both the axis
    /// and the angle of this rotation. Use `getAngleAround(Vec3)` to get the angle around a specific axis.
    /// @return the angle in degrees of the rotation
    pub fn get_angle(&self) -> f32 {
        self.get_angle_rad() * mathf::radiansToDegrees
    }

    /// Get the swing rotation and twist rotation for the specified axis. The twist rotation represents the rotation around
    /// the specified axis. The swing rotation represents the rotation of the specified axis itself, which is the rotation
    /// around an axis perpendicular to the specified axis. The swing and twist rotation can be used to reconstruct the
    /// original quaternion: this = swing * twist
    /// @param axisX the X component of the normalized axis for which to get the swing and twist rotation
    /// @param axisY the Y component of the normalized axis for which to get the swing and twist rotation
    /// @param axisZ the Z component of the normalized axis for which to get the swing and twist rotation
    /// @param swing will receive the swing rotation: the rotation around an axis perpendicular to the specified axis
    /// @param twist will receive the twist rotation: the rotation around the specified axis
    /// @see <a href="http://www.euclideanspace.com/maths/geometry/rotations/for/decomposition">calculation</a>
    pub fn get_swing_twist(&self, axis_x: f32, axis_y: f32, axis_z: f32, swing: &mut Quat, twist: &mut Quat) {
        let d = Vec3::dot_of(self.x, self.y, self.z, axis_x, axis_y, axis_z);
        twist.set(axis_x * d, axis_y * d, axis_z * d, self.w).nor();
        if d < 0.0 {
            twist.mul_scalar(-1.0);
        }
        swing.set_quat(twist).conjugate().mul_left(self);
    }

    /// `getSwingTwist(Vec3 axis, Quat swing, Quat twist)`
    pub fn get_swing_twist_vec(&self, axis: &Vec3, swing: &mut Quat, twist: &mut Quat) {
        self.get_swing_twist(axis.x, axis.y, axis.z, swing, twist);
    }

    /// Get the angle in radians of the rotation around the specified axis. The axis must be normalized.
    /// @param axisX the x component of the normalized axis for which to get the angle
    /// @param axisY the y component of the normalized axis for which to get the angle
    /// @param axisZ the z component of the normalized axis for which to get the angle
    /// @return the angle in radians of the rotation around the specified axis
    pub fn get_angle_around_rad(&self, axis_x: f32, axis_y: f32, axis_z: f32) -> f32 {
        let d = Vec3::dot_of(self.x, self.y, self.z, axis_x, axis_y, axis_z);
        let l2 = Quat::len2_of(axis_x * d, axis_y * d, axis_z * d, self.w);
        if Mathf::zero(l2) {
            0.0
        } else {
            (2.0 * fdlibm::acos(Mathf::clamp(((if d < 0.0 { -self.w } else { self.w }) as f64 / fdlibm::sqrt(l2 as f64)) as f32, -1.0, 1.0) as f64)) as f32
        }
    }

    /// `getAngleAroundRad(Vec3 axis)`
    pub fn get_angle_around_rad_vec(&self, axis: &Vec3) -> f32 {
        self.get_angle_around_rad(axis.x, axis.y, axis.z)
    }

    /// Get the angle in degrees of the rotation around the specified axis. The axis must be normalized.
    pub fn get_angle_around(&self, axis_x: f32, axis_y: f32, axis_z: f32) -> f32 {
        self.get_angle_around_rad(axis_x, axis_y, axis_z) * mathf::radiansToDegrees
    }

    /// `getAngleAround(Vec3 axis)`
    pub fn get_angle_around_vec(&self, axis: &Vec3) -> f32 {
        self.get_angle_around(axis.x, axis.y, axis.z)
    }
}

impl PartialEq for Quat {
    /// `equals(Object obj)`: same raw bits.
    fn eq(&self, other: &Self) -> bool {
        float_to_raw_int_bits(self.w) == float_to_raw_int_bits(other.w)
            && float_to_raw_int_bits(self.x) == float_to_raw_int_bits(other.x)
            && float_to_raw_int_bits(self.y) == float_to_raw_int_bits(other.y)
            && float_to_raw_int_bits(self.z) == float_to_raw_int_bits(other.z)
    }
}

impl fmt::Display for Quat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}|{}|{}|{}]", float_to_string(self.x), float_to_string(self.y), float_to_string(self.z), float_to_string(self.w))
    }
}
