// port of: Arc-160.8/extensions/g3d/src/arc/math/geom/Intersector3D.java

//! Class offering various static methods for intersection testing between different geometric objects in 3D.
//!
//! Port notes: nullable `intersection` parameters are `Option<&mut Vec3>`; the static temporaries are locals (none of
//! them is observable between calls). Overloads are suffixed, signature in each doc comment.

use std::fmt;

use arc_core::math::geom::bounding_box::BoundingBox;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{self, Mathf};
use arc_core::rt::fdlibm;
use arc_core::rt::java::float_to_string;

use crate::math::geom::plane::{Plane, PlaneSide};
use crate::math::geom::ray::Ray;

pub struct Intersector3D;

impl Intersector3D {
    /// Intersects a `Ray` and a `Plane`. The intersection point is stored in intersection in case an intersection is
    /// present.
    /// @param intersection The vector the intersection point is written to (optional)
    /// @return Whether an intersection is present.
    pub fn intersect_ray_plane(ray: &Ray, plane: &Plane, intersection: Option<&mut Vec3>) -> bool {
        let denom = ray.direction.dot(&plane.normal);
        if denom != 0.0 {
            let t = -(ray.origin.dot(&plane.normal) + plane.d) / denom;
            if t < 0.0 {
                return false;
            }

            if let Some(intersection) = intersection {
                let mut v0 = ray.direction;
                v0.scl(t);
                intersection.set(&ray.origin).add(&v0);
            }
            true
        } else if plane.test_point(&ray.origin) == PlaneSide::onPlane {
            if let Some(intersection) = intersection {
                intersection.set(&ray.origin);
            }
            true
        } else {
            false
        }
    }

    /// Intersects a line and a plane. The intersection is returned as the distance from the first point to the plane. In
    /// case an intersection happened, the return value is in the range [0,1]. The intersection point can be recovered by
    /// point1 + t * (point2 - point1) where t is the return value of this method.
    #[allow(clippy::too_many_arguments)]
    pub fn intersect_line_plane(x: f32, y: f32, z: f32, x2: f32, y2: f32, z2: f32, plane: &Plane, intersection: Option<&mut Vec3>) -> f32 {
        let mut direction = Vec3::new(x2, y2, z2);
        direction.sub_xyz(x, y, z);
        let origin = Vec3::new(x, y, z);
        let denom = direction.dot(&plane.normal);
        if denom != 0.0 {
            let t = -(origin.dot(&plane.normal) + plane.d) / denom;
            if let Some(intersection) = intersection {
                intersection.set(&origin).add(direction.scl(t));
            }
            t
        } else if plane.test_point(&origin) == PlaneSide::onPlane {
            if let Some(intersection) = intersection {
                intersection.set(&origin);
            }
            0.0
        } else {
            -1.0
        }
    }

    /// Intersect a `Ray` and a triangle, returning the intersection point in intersection.
    /// @param t1 The first vertex of the triangle
    /// @param t2 The second vertex of the triangle
    /// @param t3 The third vertex of the triangle
    /// @param intersection The intersection point (optional)
    /// @return True in case an intersection is present.
    pub fn intersect_ray_triangle(ray: &Ray, t1: &Vec3, t2: &Vec3, t3: &Vec3, intersection: Option<&mut Vec3>) -> bool {
        let mut edge1 = *t2;
        edge1.sub(t1);
        let mut edge2 = *t3;
        edge2.sub(t1);

        let mut pvec = ray.direction;
        pvec.crs(&edge2);
        let mut det = edge1.dot(&pvec);
        if Mathf::zero(det) {
            let mut p = Plane::new();
            p.set_points(t1, t2, t3);
            if p.test_point(&ray.origin) == PlaneSide::onPlane && Intersector::is_in_triangle_3d(&ray.origin, t1, t2, t3) {
                if let Some(intersection) = intersection {
                    intersection.set(&ray.origin);
                }
                return true;
            }
            return false;
        }

        det = 1.0 / det;

        let mut tvec = ray.origin;
        tvec.sub(t1);
        let u = tvec.dot(&pvec) * det;
        if u < 0.0 || u > 1.0 {
            return false;
        }

        let qvec = *tvec.crs(&edge1);
        let v = ray.direction.dot(&qvec) * det;
        if v < 0.0 || u + v > 1.0 {
            return false;
        }

        let t = edge2.dot(&qvec) * det;
        if t < 0.0 {
            return false;
        }

        if let Some(intersection) = intersection {
            if t <= mathf::FLOAT_ROUNDING_ERROR {
                intersection.set(&ray.origin);
            } else {
                ray.get_end_point(intersection, t);
            }
        }

        true
    }

    /// Intersects a `Ray` and a sphere, returning the intersection point in intersection.
    /// @param ray The ray, the direction component must be normalized before calling this method
    /// @param center The center of the sphere
    /// @param radius The radius of the sphere
    /// @param intersection The intersection point (optional, can be null)
    /// @return Whether an intersection is present.
    pub fn intersect_ray_sphere(ray: &Ray, center: &Vec3, radius: f32, intersection: Option<&mut Vec3>) -> bool {
        let len = ray.direction.dot_xyz(center.x - ray.origin.x, center.y - ray.origin.y, center.z - ray.origin.z);
        if len < 0.0 {
            // behind the ray
            return false;
        }
        let dst2 = center.dst2_xyz(ray.origin.x + ray.direction.x * len, ray.origin.y + ray.direction.y * len, ray.origin.z + ray.direction.z * len);
        let r2 = radius * radius;
        if dst2 > r2 {
            return false;
        }
        if let Some(intersection) = intersection {
            intersection.set(&ray.direction).scl(len - fdlibm::sqrt((r2 - dst2) as f64) as f32).add(&ray.origin);
        }
        true
    }

    /// Intersects a `Ray` and a `BoundingBox`, returning the intersection point in intersection. This intersection is
    /// defined as the point on the ray closest to the origin which is within the specified bounds.
    ///
    /// The returned intersection (if any) is guaranteed to be within the bounds of the bounding box, but it can be
    /// located at any side of the box. If the ray origin is inside the box, the intersection point is the ray origin.
    pub fn intersect_ray_bounds(ray: &Ray, b: &BoundingBox, intersection: Option<&mut Vec3>) -> bool {
        if b.contains(&ray.origin) {
            if let Some(intersection) = intersection {
                intersection.set(&ray.origin);
            }
            return true;
        }
        let mut lowest = 0.0f32;
        let mut hit = false;
        let (o, d) = (&ray.origin, &ray.direction);
        let at = |t: f32| {
            let mut v2 = *d;
            v2.scl(t).add(o);
            v2
        };

        // min x
        if o.x <= b.min.x && d.x > 0.0 {
            let t = (b.min.x - o.x) / d.x;
            if t >= 0.0 {
                let v2 = at(t);
                if v2.y >= b.min.y && v2.y <= b.max.y && v2.z >= b.min.z && v2.z <= b.max.z && (!hit || t < lowest) {
                    hit = true;
                    lowest = t;
                }
            }
        }
        // max x
        if o.x >= b.max.x && d.x < 0.0 {
            let t = (b.max.x - o.x) / d.x;
            if t >= 0.0 {
                let v2 = at(t);
                if v2.y >= b.min.y && v2.y <= b.max.y && v2.z >= b.min.z && v2.z <= b.max.z && (!hit || t < lowest) {
                    hit = true;
                    lowest = t;
                }
            }
        }
        // min y
        if o.y <= b.min.y && d.y > 0.0 {
            let t = (b.min.y - o.y) / d.y;
            if t >= 0.0 {
                let v2 = at(t);
                if v2.x >= b.min.x && v2.x <= b.max.x && v2.z >= b.min.z && v2.z <= b.max.z && (!hit || t < lowest) {
                    hit = true;
                    lowest = t;
                }
            }
        }
        // max y
        if o.y >= b.max.y && d.y < 0.0 {
            let t = (b.max.y - o.y) / d.y;
            if t >= 0.0 {
                let v2 = at(t);
                if v2.x >= b.min.x && v2.x <= b.max.x && v2.z >= b.min.z && v2.z <= b.max.z && (!hit || t < lowest) {
                    hit = true;
                    lowest = t;
                }
            }
        }
        // min z
        if o.z <= b.min.z && d.z > 0.0 {
            let t = (b.min.z - o.z) / d.z;
            if t >= 0.0 {
                let v2 = at(t);
                if v2.x >= b.min.x && v2.x <= b.max.x && v2.y >= b.min.y && v2.y <= b.max.y && (!hit || t < lowest) {
                    hit = true;
                    lowest = t;
                }
            }
        }
        // max y
        if o.z >= b.max.z && d.z < 0.0 {
            let t = (b.max.z - o.z) / d.z;
            if t >= 0.0 {
                let v2 = at(t);
                if v2.x >= b.min.x && v2.x <= b.max.x && v2.y >= b.min.y && v2.y <= b.max.y && (!hit || t < lowest) {
                    hit = true;
                    lowest = t;
                }
            }
        }
        if hit {
            if let Some(intersection) = intersection {
                intersection.set(d).scl(lowest).add(o);
                if intersection.x < b.min.x {
                    intersection.x = b.min.x;
                } else if intersection.x > b.max.x {
                    intersection.x = b.max.x;
                }
                if intersection.y < b.min.y {
                    intersection.y = b.min.y;
                } else if intersection.y > b.max.y {
                    intersection.y = b.max.y;
                }
                if intersection.z < b.min.z {
                    intersection.z = b.min.z;
                } else if intersection.z > b.max.z {
                    intersection.z = b.max.z;
                }
            }
        }
        hit
    }

    /// Quick check whether the given `Ray` and `BoundingBox` intersect. (`intersectRayBoundsFast(Ray ray, BoundingBox box)`)
    /// @return Whether the ray and the bounding box intersect.
    pub fn intersect_ray_bounds_fast(ray: &Ray, b: &BoundingBox) -> bool {
        let mut center = Vec3::default();
        let mut dimensions = Vec3::default();
        b.get_center(&mut center);
        b.get_dimensions(&mut dimensions);
        Self::intersect_ray_bounds_fast_center(ray, &center, &dimensions)
    }

    /// Quick check whether the given `Ray` and `BoundingBox` intersect.
    /// (`intersectRayBoundsFast(Ray ray, Vec3 center, Vec3 dimensions)`)
    /// @param center The center of the bounding box
    /// @param dimensions The dimensions (width, height and depth) of the bounding box
    /// @return Whether the ray and the bounding box intersect.
    pub fn intersect_ray_bounds_fast_center(ray: &Ray, center: &Vec3, dimensions: &Vec3) -> bool {
        let div_x = 1.0 / ray.direction.x;
        let div_y = 1.0 / ray.direction.y;
        let div_z = 1.0 / ray.direction.z;

        let mut minx = ((center.x - dimensions.x * 0.5) - ray.origin.x) * div_x;
        let mut maxx = ((center.x + dimensions.x * 0.5) - ray.origin.x) * div_x;
        if minx > maxx {
            std::mem::swap(&mut minx, &mut maxx);
        }

        let mut miny = ((center.y - dimensions.y * 0.5) - ray.origin.y) * div_y;
        let mut maxy = ((center.y + dimensions.y * 0.5) - ray.origin.y) * div_y;
        if miny > maxy {
            std::mem::swap(&mut miny, &mut maxy);
        }

        let mut minz = ((center.z - dimensions.z * 0.5) - ray.origin.z) * div_z;
        let mut maxz = ((center.z + dimensions.z * 0.5) - ray.origin.z) * div_z;
        if minz > maxz {
            std::mem::swap(&mut minz, &mut maxz);
        }

        let min = java_max(java_max(minx, miny), minz);
        let max = java_min(java_min(maxx, maxy), maxz);

        max >= 0.0 && max >= min
    }

    /// Intersects a line segment and a plane. (`intersectSegmentPlane(Vec3 start, Vec3 end, Plane plane, Vec3 intersection)`)
    pub fn intersect_segment_plane(start: &Vec3, end: &Vec3, plane: &Plane, intersection: &mut Vec3) -> bool {
        let mut dir = *end;
        dir.sub(start);
        let denom = dir.dot(&plane.normal);
        if denom == 0.0 {
            return false;
        }
        let t = -(start.dot(&plane.normal) + plane.d) / denom;
        if t < 0.0 || t > 1.0 {
            return false;
        }

        intersection.set(start).add(dir.scl(t));
        true
    }

    /// Intersects the given ray with list of triangles. Returns the nearest intersection point in intersection
    /// (`intersectRayTriangles(Ray ray, float[] triangles, Vec3 intersection)`)
    /// @param triangles The triangles, each successive 3 elements from a vertex
    /// @param intersection The nearest intersection point (optional)
    /// @return Whether the ray and the triangles intersect.
    pub fn intersect_ray_triangles(ray: &Ray, triangles: &[f32], intersection: Option<&mut Vec3>) -> bool {
        let mut min_dist = f32::MAX;
        let mut hit = false;
        let mut best = Vec3::default();
        let mut tmp = Vec3::default();

        if !(triangles.len() / 3).is_multiple_of(3) {
            panic!("RuntimeException: triangle list size is not a multiple of 3");
        }

        let mut i = 0usize;
        while (i as i64) < triangles.len() as i64 - 6 {
            let t1 = Vec3::new(triangles[i], triangles[i + 1], triangles[i + 2]);
            let t2 = Vec3::new(triangles[i + 3], triangles[i + 4], triangles[i + 5]);
            let t3 = Vec3::new(triangles[i + 6], triangles[i + 7], triangles[i + 8]);
            let result = Self::intersect_ray_triangle(ray, &t1, &t2, &t3, Some(&mut tmp));

            if result {
                let dist = ray.origin.dst2(&tmp);
                if dist < min_dist {
                    min_dist = dist;
                    best = tmp;
                    hit = true;
                }
            }
            i += 9;
        }

        if !hit {
            false
        } else {
            if let Some(intersection) = intersection {
                intersection.set(&best);
            }
            true
        }
    }

    /// Intersects the given ray with list of triangles. Returns the nearest intersection point in intersection
    /// (`intersectRayTriangles(Ray ray, float[] vertices, short[] indices, int vertexSize, Vec3 intersection)`)
    /// @param vertices the vertices
    /// @param indices the indices, each successive 3 shorts index the 3 vertices of a triangle
    /// @param vertexSize the size of a vertex in floats
    /// @param intersection The nearest intersection point (optional)
    /// @return Whether the ray and the triangles intersect.
    pub fn intersect_ray_triangles_indexed(ray: &Ray, vertices: &[f32], indices: &[i16], vertex_size: i32, intersection: Option<&mut Vec3>) -> bool {
        let mut min_dist = f32::MAX;
        let mut hit = false;
        let mut best = Vec3::default();
        let mut tmp = Vec3::default();

        if !indices.len().is_multiple_of(3) {
            panic!("RuntimeException: triangle list size is not a multiple of 3");
        }

        for tri in indices.chunks(3) {
            let i1 = (tri[0] as i32 * vertex_size) as usize;
            let i2 = (tri[1] as i32 * vertex_size) as usize;
            let i3 = (tri[2] as i32 * vertex_size) as usize;

            let t1 = Vec3::new(vertices[i1], vertices[i1 + 1], vertices[i1 + 2]);
            let t2 = Vec3::new(vertices[i2], vertices[i2 + 1], vertices[i2 + 2]);
            let t3 = Vec3::new(vertices[i3], vertices[i3 + 1], vertices[i3 + 2]);
            let result = Self::intersect_ray_triangle(ray, &t1, &t2, &t3, Some(&mut tmp));

            if result {
                let dist = ray.origin.dst2(&tmp);
                if dist < min_dist {
                    min_dist = dist;
                    best = tmp;
                    hit = true;
                }
            }
        }

        if !hit {
            false
        } else {
            if let Some(intersection) = intersection {
                intersection.set(&best);
            }
            true
        }
    }

    /// Intersects the given ray with list of triangles. Returns the nearest intersection point in intersection
    /// (`intersectRayTriangles(Ray ray, Seq<Vec3> triangles, Vec3 intersection)`)
    /// @param triangles The triangles, each successive 3 elements from a vertex
    /// @param intersection The nearest intersection point (optional)
    /// @return Whether the ray and the triangles intersect.
    pub fn intersect_ray_triangles_vec(ray: &Ray, triangles: &[Vec3], intersection: Option<&mut Vec3>) -> bool {
        let mut min_dist = f32::MAX;
        let mut hit = false;
        let mut best = Vec3::default();
        let mut tmp = Vec3::default();

        if !triangles.len().is_multiple_of(3) {
            panic!("RuntimeException: triangle list size is not a multiple of 3");
        }

        let mut i = 0usize;
        while (i as i64) < triangles.len() as i64 - 2 {
            let result = Self::intersect_ray_triangle(ray, &triangles[i], &triangles[i + 1], &triangles[i + 2], Some(&mut tmp));

            if result {
                let dist = ray.origin.dst2(&tmp);
                if dist < min_dist {
                    min_dist = dist;
                    best = tmp;
                    hit = true;
                }
            }
            i += 3;
        }

        if !hit {
            false
        } else {
            if let Some(intersection) = intersection {
                intersection.set(&best);
            }
            true
        }
    }

    /// Splits the triangle by the plane. The result is stored in the SplitTriangle instance. Depending on where the
    /// triangle is relative to the plane, the result can be:
    ///
    /// - Triangle is fully in front/behind: `SplitTriangle#front` or `SplitTriangle#back` will contain the original
    ///   triangle, `SplitTriangle#total` will be one.
    /// - Triangle has two vertices in front, one behind: `SplitTriangle#front` contains 2 triangles,
    ///   `SplitTriangle#back` contains 1 triangles, `SplitTriangle#total` will be 3.
    /// - Triangle has one vertex in front, two behind: `SplitTriangle#front` contains 1 triangle,
    ///   `SplitTriangle#back` contains 2 triangles, `SplitTriangle#total` will be 3.
    ///
    /// The input triangle should have the form: x, y, z, x2, y2, z2, x3, y3, z3. One can add additional attributes per
    /// vertex which will be interpolated if split, such as texture coordinates or normals. Note that these additional
    /// attributes won't be normalized, as might be necessary in case of normals.
    /// @param triangle The triangle
    /// @param plane The plane
    /// @param split Output SplitTriangle
    pub fn split_triangle(triangle: &[f32], plane: &Plane, split: &mut SplitTriangle) {
        let stride = triangle.len() / 3;
        let r1 = plane.test_point_xyz(triangle[0], triangle[1], triangle[2]) == PlaneSide::back;
        let r2 = plane.test_point_xyz(triangle[stride], triangle[1 + stride], triangle[2 + stride]) == PlaneSide::back;
        let r3 = plane.test_point_xyz(triangle[stride * 2], triangle[1 + stride * 2], triangle[2 + stride * 2]) == PlaneSide::back;

        split.reset();

        // easy case, triangle is on one side (point on plane means front).
        if r1 == r2 && r2 == r3 {
            split.total = 1;
            if r1 {
                split.num_back = 1;
                split.back[..triangle.len()].copy_from_slice(triangle);
            } else {
                split.num_front = 1;
                split.front[..triangle.len()].copy_from_slice(triangle);
            }
            return;
        }

        // set number of triangles
        split.total = 3;
        split.num_front = (if r1 { 0 } else { 1 }) + (if r2 { 0 } else { 1 }) + (if r3 { 0 } else { 1 });
        split.num_back = split.total - split.num_front;

        // hard case, split the three edges on the plane
        // determine which array to fill first, front or back, flip if we
        // cross the plane
        split.set_side(!r1);

        // split first edge, split second edge, split third edge
        for (first, second, ra, rb) in [(0, stride, r1, r2), (stride, stride + stride, r2, r3), (stride + stride, 0, r3, r1)] {
            if ra != rb {
                // split the edge
                let mut edge_split = std::mem::take(&mut split.edge_split);
                split_edge(triangle, first, second, stride, plane, &mut edge_split, 0);

                // add first edge vertex and new vertex to current side
                split.add(triangle, first, stride);
                split.add(&edge_split, 0, stride);

                // flip side and add new vertex and second edge vertex to current side
                split.set_side(!split.get_side());
                split.add(&edge_split, 0, stride);
                split.edge_split = edge_split;
            } else {
                // add both vertices
                split.add(triangle, first, stride);
            }
        }

        // triangulate the side with 2 triangles
        if split.num_front == 2 {
            split.front.copy_within(stride * 2..stride * 4, stride * 3);
            split.front.copy_within(0..stride, stride * 5);
        } else {
            split.back.copy_within(stride * 2..stride * 4, stride * 3);
            split.back.copy_within(0..stride, stride * 5);
        }
    }
}

fn split_edge(vertices: &[f32], s: usize, e: usize, stride: usize, plane: &Plane, split: &mut [f32], offset: usize) {
    let mut intersection = Vec3::default();
    let t = Intersector3D::intersect_line_plane(
        vertices[s],
        vertices[s + 1],
        vertices[s + 2],
        vertices[e],
        vertices[e + 1],
        vertices[e + 2],
        plane,
        Some(&mut intersection),
    );
    split[offset] = intersection.x;
    split[offset + 1] = intersection.y;
    split[offset + 2] = intersection.z;
    for i in 3..stride {
        let a = vertices[s + i];
        let b = vertices[e + i];
        split[offset + i] = a + t * (b - a);
    }
}

/// `Math.max(float, float)` (NaN and signed zeros as in Java)
fn java_max(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && a.is_sign_negative() && !b.is_sign_negative() {
        return b;
    }
    if a >= b {
        a
    } else if b.is_nan() || b > a {
        b
    } else {
        a
    }
}

/// `Math.min(float, float)` (NaN and signed zeros as in Java)
fn java_min(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && b.is_sign_negative() && !a.is_sign_negative() {
        return b;
    }
    if a <= b {
        a
    } else if b.is_nan() || b < a {
        b
    } else {
        a
    }
}

#[derive(Clone, Debug)]
pub struct SplitTriangle {
    pub front: Vec<f32>,
    pub back: Vec<f32>,
    pub num_front: i32,
    pub num_back: i32,
    pub total: i32,
    pub(crate) edge_split: Vec<f32>,
    front_current: bool,
    front_offset: usize,
    back_offset: usize,
}

impl SplitTriangle {
    /// Creates a new instance, assuming numAttributes attributes per triangle vertex.
    /// @param numAttributes must be >= 3
    pub fn new(num_attributes: i32) -> Self {
        let n = num_attributes as usize;
        SplitTriangle {
            front: vec![0.0; n * 3 * 2],
            back: vec![0.0; n * 3 * 2],
            num_front: 0,
            num_back: 0,
            total: 0,
            edge_split: vec![0.0; n],
            front_current: false,
            front_offset: 0,
            back_offset: 0,
        }
    }

    fn get_side(&self) -> bool {
        self.front_current
    }

    fn set_side(&mut self, front: bool) {
        self.front_current = front;
    }

    fn add(&mut self, vertex: &[f32], offset: usize, stride: usize) {
        if self.front_current {
            self.front[self.front_offset..self.front_offset + stride].copy_from_slice(&vertex[offset..offset + stride]);
            self.front_offset += stride;
        } else {
            self.back[self.back_offset..self.back_offset + stride].copy_from_slice(&vertex[offset..offset + stride]);
            self.back_offset += stride;
        }
    }

    fn reset(&mut self) {
        self.front_current = false;
        self.front_offset = 0;
        self.back_offset = 0;
        self.num_front = 0;
        self.num_back = 0;
        self.total = 0;
    }
}

impl fmt::Display for SplitTriangle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let arr = |a: &[f32]| format!("[{}]", a.iter().map(|x| float_to_string(*x)).collect::<Vec<_>>().join(", "));
        write!(
            f,
            "SplitTriangle [front={}, back={}, numFront={}, numBack={}, total={}]",
            arr(&self.front),
            arr(&self.back),
            self.num_front,
            self.num_back,
            self.total
        )
    }
}
