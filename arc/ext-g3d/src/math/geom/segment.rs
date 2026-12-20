// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Segment.java

//! A Segment is a line in 3-space having a staring and an ending position.
//! @author mzechner

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::rt::java::JavaHash;

#[derive(Clone, Copy, Debug, Default)]
pub struct Segment {
    /// the starting position
    pub a: Vec3,
    /// the ending position
    pub b: Vec3,
}

impl Segment {
    /// Constructs a new Segment from the two points given.
    pub fn new(a: &Vec3, b: &Vec3) -> Self {
        Segment { a: *a, b: *b }
    }

    /// Constructs a new Segment from the two points given.
    /// (`Segment(float aX, float aY, float aZ, float bX, float bY, float bZ)`)
    pub fn from_xyz(a_x: f32, a_y: f32, a_z: f32, b_x: f32, b_y: f32, b_z: f32) -> Self {
        Segment { a: Vec3::new(a_x, a_y, a_z), b: Vec3::new(b_x, b_y, b_z) }
    }

    pub fn len(&self) -> f32 {
        self.a.dst(&self.b)
    }

    pub fn len2(&self) -> f32 {
        self.a.dst2(&self.b)
    }

    /// `hashCode()`
    pub fn java_hash_code(&self) -> i32 {
        let prime = 71i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(self.a.java_hash());
        result = prime.wrapping_mul(result).wrapping_add(self.b.java_hash());
        result
    }
}

impl PartialEq for Segment {
    /// `equals(Object o)`
    fn eq(&self, s: &Self) -> bool {
        self.a == s.a && self.b == s.b
    }
}
