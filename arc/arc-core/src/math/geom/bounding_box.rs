// port of: Arc-160.8/arc-core/src/arc/math/geom/BoundingBox.java

//! An axis aligned bounding box, defined by a minimum and a maximum vector, with its center and
//! dimensions cached.

use std::fmt;

use super::vec3::Vec3;
use super::vector::Vector;
use crate::math::mathf;
use crate::struct_::seq::Seq;

#[derive(Clone, Copy, Debug)]
pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3,
    cnt: Vec3,
    dim: Vec3,
}

impl Default for BoundingBox {
    fn default() -> Self {
        Self::new()
    }
}

/// `BoundingBox.min(a, b)` (package-private helper).
fn fmin(a: f32, b: f32) -> f32 {
    if a > b { b } else { a }
}

/// `BoundingBox.max(a, b)` (package-private helper).
fn fmax(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

impl BoundingBox {
    /// A box with min = max = (0,0,0).
    pub fn new() -> Self {
        let mut b = BoundingBox { min: Vec3::default(), max: Vec3::default(), cnt: Vec3::default(), dim: Vec3::default() };
        b.clr();
        b
    }

    /// `BoundingBox(Vec3 minimum, Vec3 maximum)`
    pub fn from_min_max(minimum: &Vec3, maximum: &Vec3) -> Self {
        let mut b = BoundingBox { min: Vec3::default(), max: Vec3::default(), cnt: Vec3::default(), dim: Vec3::default() };
        b.set(minimum, maximum);
        b
    }

    pub fn get_center<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set(&self.cnt)
    }

    pub fn get_center_x(&self) -> f32 {
        self.cnt.x
    }

    pub fn get_center_y(&self) -> f32 {
        self.cnt.y
    }

    pub fn get_center_z(&self) -> f32 {
        self.cnt.z
    }

    pub fn get_corner000<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.min.x, self.min.y, self.min.z)
    }

    pub fn get_corner001<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.min.x, self.min.y, self.max.z)
    }

    pub fn get_corner010<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.min.x, self.max.y, self.min.z)
    }

    pub fn get_corner011<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.min.x, self.max.y, self.max.z)
    }

    pub fn get_corner100<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.max.x, self.min.y, self.min.z)
    }

    pub fn get_corner101<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.max.x, self.min.y, self.max.z)
    }

    pub fn get_corner110<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.max.x, self.max.y, self.min.z)
    }

    pub fn get_corner111<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set_xyz(self.max.x, self.max.y, self.max.z)
    }

    pub fn get_dimensions<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set(&self.dim)
    }

    pub fn get_width(&self) -> f32 {
        self.dim.x
    }

    pub fn get_height(&self) -> f32 {
        self.dim.y
    }

    pub fn get_depth(&self) -> f32 {
        self.dim.z
    }

    pub fn get_min<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set(&self.min)
    }

    pub fn get_max<'a>(&self, out: &'a mut Vec3) -> &'a mut Vec3 {
        out.set(&self.max)
    }

    /// `set(BoundingBox bounds)`
    pub fn set_box(&mut self, bounds: &BoundingBox) -> &mut Self {
        let (mn, mx) = (bounds.min, bounds.max);
        self.set(&mn, &mx)
    }

    /// Sets the box from two corners (each component sorted).
    pub fn set(&mut self, minimum: &Vec3, maximum: &Vec3) -> &mut Self {
        self.min.set_xyz(
            if minimum.x < maximum.x { minimum.x } else { maximum.x },
            if minimum.y < maximum.y { minimum.y } else { maximum.y },
            if minimum.z < maximum.z { minimum.z } else { maximum.z },
        );
        self.max.set_xyz(
            if minimum.x > maximum.x { minimum.x } else { maximum.x },
            if minimum.y > maximum.y { minimum.y } else { maximum.y },
            if minimum.z > maximum.z { minimum.z } else { maximum.z },
        );
        self.update();
        self
    }

    /// `set(this.min, this.max)` as Java calls it from `ext`/`clr`: the arguments alias the fields,
    /// so `max` is computed from the already-updated `min`.
    fn set_self(&mut self) -> &mut Self {
        let (mn, mx) = (self.min, self.max);
        self.min.set_xyz(
            if mn.x < mx.x { mn.x } else { mx.x },
            if mn.y < mx.y { mn.y } else { mx.y },
            if mn.z < mx.z { mn.z } else { mx.z },
        );
        let mn = self.min;
        self.max.set_xyz(
            if mn.x > mx.x { mn.x } else { mx.x },
            if mn.y > mx.y { mn.y } else { mx.y },
            if mn.z > mx.z { mn.z } else { mx.z },
        );
        self.update();
        self
    }

    fn update(&mut self) {
        let max = self.max;
        let min = self.min;
        self.cnt.set(&min).add(&max).scl(0.5);
        self.dim.set(&max).sub(&min);
    }

    /// `set(Vec3[] points)`: the box containing all the points.
    pub fn set_points(&mut self, points: &[Vec3]) -> &mut Self {
        self.inf();
        for p in points {
            self.ext(p);
        }
        self
    }

    /// `set(Seq<Vec3> points)`
    pub fn set_seq(&mut self, points: &Seq<Vec3>) -> &mut Self {
        self.inf();
        for p in points.iter() {
            self.ext(p);
        }
        self
    }

    /// Sets the minimum to +infinity and the maximum to -infinity (an empty, invalid box).
    pub fn inf(&mut self) -> &mut Self {
        self.min.set_xyz(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        self.max.set_xyz(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        self.cnt.set_xyz(0.0, 0.0, 0.0);
        self.dim.set_xyz(0.0, 0.0, 0.0);
        self
    }

    /// Extends the box to contain the point.
    pub fn ext(&mut self, point: &Vec3) -> &mut Self {
        let (mn, mx) = (self.min, self.max);
        self.min.set_xyz(fmin(mn.x, point.x), fmin(mn.y, point.y), fmin(mn.z, point.z));
        self.max.set_xyz(mathf::java_fmax(mx.x, point.x), mathf::java_fmax(mx.y, point.y), mathf::java_fmax(mx.z, point.z));
        self.set_self()
    }

    /// Sets min and max to (0,0,0).
    pub fn clr(&mut self) -> &mut Self {
        self.min.set_xyz(0.0, 0.0, 0.0);
        self.max.set_xyz(0.0, 0.0, 0.0);
        self.set_self()
    }

    /// Whether min <= max on every axis.
    pub fn is_valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y && self.min.z <= self.max.z
    }

    /// `ext(BoundingBox a_bounds)`
    pub fn ext_box(&mut self, a_bounds: &BoundingBox) -> &mut Self {
        let (mn, mx) = (self.min, self.max);
        self.min.set_xyz(fmin(mn.x, a_bounds.min.x), fmin(mn.y, a_bounds.min.y), fmin(mn.z, a_bounds.min.z));
        self.max.set_xyz(fmax(mx.x, a_bounds.max.x), fmax(mx.y, a_bounds.max.y), fmax(mx.z, a_bounds.max.z));
        self.set_self()
    }

    /// `ext(Vec3 center, float radius)`: extends to contain the sphere's bounding cube.
    pub fn ext_sphere(&mut self, center: &Vec3, radius: f32) -> &mut Self {
        let (mn, mx) = (self.min, self.max);
        self.min.set_xyz(fmin(mn.x, center.x - radius), fmin(mn.y, center.y - radius), fmin(mn.z, center.z - radius));
        self.max.set_xyz(fmax(mx.x, center.x + radius), fmax(mx.y, center.y + radius), fmax(mx.z, center.z + radius));
        self.set_self()
    }

    /// `contains(BoundingBox b)`: true if this box is invalid or contains `b`.
    pub fn contains_box(&self, b: &BoundingBox) -> bool {
        !self.is_valid()
            || (self.min.x <= b.min.x
                && self.min.y <= b.min.y
                && self.min.z <= b.min.z
                && self.max.x >= b.max.x
                && self.max.y >= b.max.y
                && self.max.z >= b.max.z)
    }

    pub fn intersects(&self, b: &BoundingBox) -> bool {
        if !self.is_valid() {
            return false;
        }
        let lx = (self.cnt.x - b.cnt.x).abs();
        let sumx = (self.dim.x / 2.0) + (b.dim.x / 2.0);
        let ly = (self.cnt.y - b.cnt.y).abs();
        let sumy = (self.dim.y / 2.0) + (b.dim.y / 2.0);
        let lz = (self.cnt.z - b.cnt.z).abs();
        let sumz = (self.dim.z / 2.0) + (b.dim.z / 2.0);
        lx <= sumx && ly <= sumy && lz <= sumz
    }

    /// `contains(Vec3 v)`
    pub fn contains(&self, v: &Vec3) -> bool {
        self.min.x <= v.x && self.max.x >= v.x && self.min.y <= v.y && self.max.y >= v.y && self.min.z <= v.z && self.max.z >= v.z
    }

    /// `ext(float x, float y, float z)`
    pub fn ext_xyz(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        let (mn, mx) = (self.min, self.max);
        self.min.set_xyz(fmin(mn.x, x), fmin(mn.y, y), fmin(mn.z, z));
        self.max.set_xyz(fmax(mx.x, x), fmax(mx.y, y), fmax(mx.z, z));
        self.set_self()
    }
}

impl fmt::Display for BoundingBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}|{}]", self.min, self.max)
    }
}
