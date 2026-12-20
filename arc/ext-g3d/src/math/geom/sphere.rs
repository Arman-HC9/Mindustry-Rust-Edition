// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Sphere.java

//! Encapsulates a 3D sphere with a center and a radius
//! @author badlogicgames@gmail.com

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf;
use arc_core::rt::java::{float_to_raw_int_bits, JavaHash};

/// `PI * 4f / 3f`
const PI_4_3: f32 = mathf::PI * 4.0 / 3.0;

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    /// the center of the sphere
    pub center: Vec3,
    /// the radius of the sphere
    pub radius: f32,
}

impl Sphere {
    /// Constructs a sphere with the given center and radius
    pub fn new(center: &Vec3, radius: f32) -> Self {
        Sphere { center: *center, radius }
    }

    /// @param sphere the other sphere
    /// @return whether this and the other sphere overlap
    pub fn overlaps(&self, sphere: &Sphere) -> bool {
        self.center.dst2(&sphere.center) < (self.radius + sphere.radius) * (self.radius + sphere.radius)
    }

    /// `hashCode()`
    pub fn java_hash_code(&self) -> i32 {
        let prime = 71i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(self.center.java_hash());
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.radius));
        result
    }

    pub fn volume(&self) -> f32 {
        PI_4_3 * self.radius * self.radius * self.radius
    }

    pub fn surface_area(&self) -> f32 {
        4.0 * mathf::PI * self.radius * self.radius
    }
}

impl PartialEq for Sphere {
    /// `equals(Object o)`
    fn eq(&self, s: &Self) -> bool {
        self.radius == s.radius && self.center == s.center
    }
}
