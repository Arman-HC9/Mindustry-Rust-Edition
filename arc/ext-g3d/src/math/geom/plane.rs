// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Plane.java

//! A plane defined via a unit length normal and the distance from the origin, as you learned in your math class.
//! @author badlogicgames@gmail.com

use std::fmt;

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::rt::java::float_to_string;

arc_core::java_enum! {
    /// Enum specifying on which side a point lies respective to the plane and it's normal. `PlaneSide#front` is the side
    /// to which the normal points.
    /// @author mzechner
    pub enum PlaneSide {
        onPlane,
        back,
        front,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Plane {
    pub normal: Vec3,
    pub d: f32,
}

impl Plane {
    /// Constructs a new plane with all values set to 0
    pub fn new() -> Self {
        Self::default()
    }

    /// Constructs a new plane based on the normal and distance to the origin. (`Plane(Vec3 normal, float d)`)
    /// @param normal The plane normal
    /// @param d The distance to the origin
    pub fn from_normal_d(normal: &Vec3, d: f32) -> Self {
        let mut p = Plane { normal: *normal, d };
        p.normal.nor();
        p
    }

    /// Constructs a new plane based on the normal and a point on the plane. (`Plane(Vec3 normal, Vec3 point)`)
    /// @param normal The normal
    /// @param point The point on the plane
    pub fn from_normal_point(normal: &Vec3, point: &Vec3) -> Self {
        let mut p = Plane { normal: *normal, d: 0.0 };
        p.normal.nor();
        p.d = -p.normal.dot(point);
        p
    }

    /// Constructs a new plane out of the three given points that are considered to be on the plane. The normal is
    /// calculated via a cross product between (point1-point2)x(point2-point3) (`Plane(Vec3 point1, Vec3 point2, Vec3 point3)`)
    pub fn from_points(point1: &Vec3, point2: &Vec3, point3: &Vec3) -> Self {
        let mut p = Plane::default();
        p.set_points(point1, point2, point3);
        p
    }

    /// Sets the plane normal and distance to the origin based on the three given points which are considered to be on
    /// the plane. The normal is calculated via a cross product between (point1-point2)x(point2-point3)
    /// (`set(Vec3 point1, Vec3 point2, Vec3 point3)`)
    pub fn set_points(&mut self, point1: &Vec3, point2: &Vec3, point3: &Vec3) {
        self.normal.set(point1).sub(point2).crs_xyz(point2.x - point3.x, point2.y - point3.y, point2.z - point3.z).nor();
        self.d = -point1.dot(&self.normal);
    }

    /// Sets the plane normal and distance (`set(float nx, float ny, float nz, float d)`)
    pub fn set_normal_d(&mut self, nx: f32, ny: f32, nz: f32, d: f32) {
        self.normal.set_xyz(nx, ny, nz);
        self.d = d;
    }

    /// Projects the supplied vector onto this plane.
    /// @param v The vector to project
    /// @return The projected vector
    pub fn project<'a>(&self, v: &'a mut Vec3) -> &'a mut Vec3 {
        let npd = self.normal.dot(v) + self.d;
        v.sub_xyz(npd * self.normal.x, npd * self.normal.y, npd * self.normal.z)
    }

    /// Calculates the shortest signed distance between the plane and the given point.
    pub fn distance(&self, point: &Vec3) -> f32 {
        self.normal.dot(point) + self.d
    }

    /// Returns on which side the given point lies relative to the plane and its normal. PlaneSide.Front refers to the
    /// side the plane normal points to. (`testPoint(Vec3 point)`)
    pub fn test_point(&self, point: &Vec3) -> PlaneSide {
        let dist = self.normal.dot(point) + self.d;

        if dist == 0.0 {
            PlaneSide::onPlane
        } else if dist < 0.0 {
            PlaneSide::back
        } else {
            PlaneSide::front
        }
    }

    /// Returns on which side the given point lies relative to the plane and its normal. PlaneSide.Front refers to the
    /// side the plane normal points to. (`testPoint(float x, float y, float z)`)
    pub fn test_point_xyz(&self, x: f32, y: f32, z: f32) -> PlaneSide {
        let dist = self.normal.dot_xyz(x, y, z) + self.d;

        if dist == 0.0 {
            PlaneSide::onPlane
        } else if dist < 0.0 {
            PlaneSide::back
        } else {
            PlaneSide::front
        }
    }

    /// Returns whether the plane is facing the direction vector. Think of the direction vector as the direction a camera
    /// looks in. This method will return true if the front side of the plane determined by its normal faces the camera.
    pub fn is_front_facing(&self, direction: &Vec3) -> bool {
        let dot = self.normal.dot(direction);
        dot <= 0.0
    }

    /// @return The normal
    pub fn get_normal(&self) -> &Vec3 {
        &self.normal
    }

    /// @return The distance to the origin
    pub fn get_d(&self) -> f32 {
        self.d
    }

    /// Sets the plane to the given point and normal. (`set(Vec3 point, Vec3 normal)`)
    pub fn set_point_normal(&mut self, point: &Vec3, normal: &Vec3) {
        self.normal = *normal;
        self.d = -point.dot(normal);
    }

    /// `set(float pointX, float pointY, float pointZ, float norX, float norY, float norZ)`
    pub fn set_point_normal_xyz(&mut self, point_x: f32, point_y: f32, point_z: f32, nor_x: f32, nor_y: f32, nor_z: f32) {
        self.normal.set_xyz(nor_x, nor_y, nor_z);
        self.d = -(point_x * nor_x + point_y * nor_y + point_z * nor_z);
    }

    /// Sets this plane from the given plane (`set(Plane plane)`)
    pub fn set_plane(&mut self, plane: &Plane) {
        self.normal = plane.normal;
        self.d = plane.d;
    }
}

impl fmt::Display for Plane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.normal, float_to_string(self.d))
    }
}
