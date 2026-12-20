// port of: Arc-160.8/arc-core/src/arc/math/geom/Point3.java

//! A point in a 3D grid, with integer x, y and z coordinates.

use std::fmt;

use crate::rt::java::JavaHash;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point3 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Point3 {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Point3 { x, y, z }
    }

    /// `set(Point3 point)`
    pub fn set_point(&mut self, point: &Point3) -> &mut Self {
        *self = *point;
        self
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32) -> &mut Self {
        self.x = x;
        self.y = y;
        self.z = z;
        self
    }

    fn sq(xd: i32, yd: i32, zd: i32) -> i32 {
        xd.wrapping_mul(xd).wrapping_add(yd.wrapping_mul(yd)).wrapping_add(zd.wrapping_mul(zd))
    }

    pub fn dst2(&self, other: &Point3) -> f32 {
        self.dst2_xyz(other.x, other.y, other.z)
    }

    pub fn dst2_xyz(&self, x: i32, y: i32, z: i32) -> f32 {
        Self::sq(x.wrapping_sub(self.x), y.wrapping_sub(self.y), z.wrapping_sub(self.z)) as f32
    }

    pub fn dst(&self, other: &Point3) -> f32 {
        self.dst_xyz(other.x, other.y, other.z)
    }

    pub fn dst_xyz(&self, x: i32, y: i32, z: i32) -> f32 {
        (Self::sq(x.wrapping_sub(self.x), y.wrapping_sub(self.y), z.wrapping_sub(self.z)) as f64).sqrt() as f32
    }

    pub fn add(&mut self, other: &Point3) -> &mut Self {
        self.add_xyz(other.x, other.y, other.z)
    }

    pub fn add_xyz(&mut self, x: i32, y: i32, z: i32) -> &mut Self {
        self.x = self.x.wrapping_add(x);
        self.y = self.y.wrapping_add(y);
        self.z = self.z.wrapping_add(z);
        self
    }

    pub fn sub(&mut self, other: &Point3) -> &mut Self {
        self.sub_xyz(other.x, other.y, other.z)
    }

    pub fn sub_xyz(&mut self, x: i32, y: i32, z: i32) -> &mut Self {
        self.x = self.x.wrapping_sub(x);
        self.y = self.y.wrapping_sub(y);
        self.z = self.z.wrapping_sub(z);
        self
    }

    pub fn cpy(&self) -> Point3 {
        *self
    }
}

impl JavaHash for Point3 {
    fn java_hash(&self) -> i32 {
        let prime = 17i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(self.x);
        result = prime.wrapping_mul(result).wrapping_add(self.y);
        result = prime.wrapping_mul(result).wrapping_add(self.z);
        result
    }
}

impl fmt::Display for Point3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}
