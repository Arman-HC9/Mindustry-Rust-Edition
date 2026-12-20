// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Ray.java

//! Encapsulates a ray having a starting position and a unit length direction.
//! @author badlogicgames@gmail.com

use std::fmt;

use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::rt::java::JavaHash;

#[derive(Clone, Copy, Debug, Default)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new() -> Self {
        Self::default()
    }

    /// Constructor, sets the starting position of the ray and the direction. (`Ray(Vec3 origin, Vec3 direction)`)
    /// @param origin The starting position
    /// @param direction The direction
    pub fn from(origin: &Vec3, direction: &Vec3) -> Self {
        let mut r = Ray { origin: *origin, direction: *direction };
        r.direction.nor();
        r
    }

    /// @return a copy of this ray.
    pub fn cpy(&self) -> Ray {
        Ray::from(&self.origin, &self.direction)
    }

    /// Returns the endpoint given the distance. This is calculated as startpoint + distance * direction.
    /// @param out The vector to set to the result
    /// @param distance The distance from the end point to the start point.
    /// @return The out param
    pub fn get_end_point<'a>(&self, out: &'a mut Vec3, distance: f32) -> &'a mut Vec3 {
        out.set(&self.direction).scl(distance).add(&self.origin)
    }

    /// Sets the starting position and the direction of this ray. (`set(Vec3 origin, Vec3 direction)`)
    pub fn set(&mut self, origin: &Vec3, direction: &Vec3) -> &mut Self {
        self.origin = *origin;
        self.direction = *direction;
        self
    }

    /// Sets this ray from the given starting position and direction.
    /// (`set(float x, float y, float z, float dx, float dy, float dz)`)
    pub fn set_xyz(&mut self, x: f32, y: f32, z: f32, dx: f32, dy: f32, dz: f32) -> &mut Self {
        self.origin.set_xyz(x, y, z);
        self.direction.set_xyz(dx, dy, dz);
        self
    }

    /// Sets the starting position and direction from the given ray (`set(Ray ray)`)
    pub fn set_ray(&mut self, ray: &Ray) -> &mut Self {
        self.origin = ray.origin;
        self.direction = ray.direction;
        self
    }

    /// `hashCode()`
    pub fn java_hash_code(&self) -> i32 {
        let prime = 73i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(self.direction.java_hash());
        result = prime.wrapping_mul(result).wrapping_add(self.origin.java_hash());
        result
    }
}

impl PartialEq for Ray {
    /// `equals(Object o)`
    fn eq(&self, r: &Self) -> bool {
        self.direction == r.direction && self.origin == r.origin
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ray [{}:{}]", self.origin, self.direction)
    }
}
