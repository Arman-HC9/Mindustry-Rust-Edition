// port of: Arc-160.8/arc-core/src/arc/math/DelaunayTriangulator.java

//! Delaunay triangulation (Bowyer-Watson). Adapted from Paul Bourke's triangulate; produces the
//! same triangles, in the same order, as the Java version (same quicksort and unordered removals).

use super::geom::geometry::Geometry;
use super::geom::intersector::Intersector;
use super::geom::vec2::Vec2;
use crate::struct_::bool_seq::BoolSeq;
use crate::struct_::float_seq::FloatSeq;
use crate::struct_::int_seq::IntSeq;
use crate::struct_::short_seq::ShortSeq;

const EPSILON: f32 = 0.000001;
const INSIDE: i32 = 0;
const COMPLETE: i32 = 1;
const INCOMPLETE: i32 = 2;

pub struct DelaunayTriangulator {
    quicksort_stack: IntSeq,
    triangles: ShortSeq,
    original_indices: ShortSeq,
    edges: IntSeq,
    complete: BoolSeq,
    super_triangle: [f32; 6],
    centroid: Vec2,
    sorted_points: Vec<f32>,
}

impl Default for DelaunayTriangulator {
    fn default() -> Self {
        Self::new()
    }
}

impl DelaunayTriangulator {
    pub fn new() -> Self {
        DelaunayTriangulator {
            quicksort_stack: IntSeq::new(),
            triangles: ShortSeq::with_ordered_capacity(false, 16),
            original_indices: ShortSeq::with_ordered_capacity(false, 0),
            edges: IntSeq::new(),
            complete: BoolSeq::with_ordered_capacity(false, 16),
            super_triangle: [0.0; 6],
            centroid: Vec2::default(),
            sorted_points: Vec::new(),
        }
    }

    /// `computeTriangles(FloatSeq points, boolean sorted)`
    pub fn compute_triangles_seq(&mut self, points: &FloatSeq, sorted: bool) -> &ShortSeq {
        self.compute_triangles(&points.items, 0, points.size, sorted)
    }

    /// `computeTriangles(float[] polygon, boolean sorted)`
    pub fn compute_triangles_array(&mut self, polygon: &[f32], sorted: bool) -> &ShortSeq {
        self.compute_triangles(polygon, 0, polygon.len() as i32, sorted)
    }

    /// Triangulates the given point cloud to a list of triangle indices that make up the Delaunay
    /// triangulation. `sorted`: whether the points are already sorted by x then y.
    /// Returns triples of indices into the points (point index, not float index); reused by the next call.
    pub fn compute_triangles(&mut self, points: &[f32], offset: i32, count: i32, sorted: bool) -> &ShortSeq {
        self.triangles.clear();
        if count < 6 {
            return &self.triangles;
        }
        self.triangles.ensure_capacity(count);

        let mut sorted_buf = std::mem::take(&mut self.sorted_points);
        let (points, offset): (&[f32], i32) = if !sorted {
            if sorted_buf.len() < count as usize {
                sorted_buf = vec![0.0; count as usize];
            }
            sorted_buf[..count as usize].copy_from_slice(&points[offset as usize..(offset + count) as usize]);
            self.sort(&mut sorted_buf, count);
            (&sorted_buf, 0)
        } else {
            (points, offset)
        };

        let end = offset + count;

        // Determine bounds for super triangle.
        let mut xmin = points[0];
        let mut ymin = points[1];
        let mut xmax = xmin;
        let mut ymax = ymin;
        let mut i = offset + 2;
        while i < end {
            let mut value = points[i as usize];
            if value < xmin {
                xmin = value;
            }
            if value > xmax {
                xmax = value;
            }
            i += 1;
            value = points[i as usize];
            if value < ymin {
                ymin = value;
            }
            if value > ymax {
                ymax = value;
            }
            i += 1;
        }
        let dx = xmax - xmin;
        let dy = ymax - ymin;
        let dmax = (if dx > dy { dx } else { dy }) * 20.0;
        let xmid = (xmax + xmin) / 2.0;
        let ymid = (ymax + ymin) / 2.0;

        // Setup the super triangle, which contains all points.
        let st = &mut self.super_triangle;
        st[0] = xmid - dmax;
        st[1] = ymid - dmax;
        st[2] = xmid;
        st[3] = ymid + dmax;
        st[4] = xmid + dmax;
        st[5] = ymid - dmax;
        let super_triangle = *st;

        self.edges.ensure_capacity(count / 2);
        self.complete.clear();
        self.complete.ensure_capacity(count);

        // Add super triangle.
        self.triangles.add(end as i16);
        self.triangles.add((end + 2) as i16);
        self.triangles.add((end + 4) as i16);
        self.complete.add(false);

        // Include each point one at a time into the existing mesh.
        let mut point_index = offset;
        while point_index < end {
            let x = points[point_index as usize];
            let y = points[(point_index + 1) as usize];

            // If x,y lies inside the circumcircle of a triangle, the edges are stored and the triangle removed.
            let mut triangle_index = self.triangles.size - 1;
            while triangle_index >= 0 {
                let complete_index = triangle_index / 3;
                if self.complete.items[complete_index as usize] {
                    triangle_index -= 3;
                    continue;
                }
                let ta = &self.triangles.items;
                let p1 = ta[(triangle_index - 2) as usize] as i32;
                let p2 = ta[(triangle_index - 1) as usize] as i32;
                let p3 = ta[triangle_index as usize] as i32;
                let coord = |p: i32| -> (f32, f32) {
                    if p >= end {
                        let i = (p - end) as usize;
                        (super_triangle[i], super_triangle[i + 1])
                    } else {
                        (points[p as usize], points[(p + 1) as usize])
                    }
                };
                let (x1, y1) = coord(p1);
                let (x2, y2) = coord(p2);
                let (x3, y3) = coord(p3);
                match Self::circum_circle(x, y, x1, y1, x2, y2, x3, y3) {
                    COMPLETE => self.complete.items[complete_index as usize] = true,
                    INSIDE => {
                        self.edges.add(p1);
                        self.edges.add(p2);
                        self.edges.add(p2);
                        self.edges.add(p3);
                        self.edges.add(p3);
                        self.edges.add(p1);

                        self.triangles.remove_index(triangle_index);
                        self.triangles.remove_index(triangle_index - 1);
                        self.triangles.remove_index(triangle_index - 2);
                        self.complete.remove_index(complete_index);
                    }
                    _ => {}
                }
                triangle_index -= 3;
            }

            let n = self.edges.size;
            let mut i = 0;
            while i < n {
                // Skip multiple edges. If all triangles are anticlockwise, all interior edges are opposite pairs.
                let p1 = self.edges.items[i as usize];
                if p1 == -1 {
                    i += 2;
                    continue;
                }
                let p2 = self.edges.items[(i + 1) as usize];
                let mut skip = false;
                let mut ii = i + 2;
                while ii < n {
                    if p1 == self.edges.items[(ii + 1) as usize] && p2 == self.edges.items[ii as usize] {
                        skip = true;
                        self.edges.items[ii as usize] = -1;
                    }
                    ii += 2;
                }
                if !skip {
                    // Form new triangles for the current point. Edges are arranged in clockwise order.
                    self.triangles.add(p1 as i16);
                    self.triangles.add(self.edges.items[(i + 1) as usize] as i16);
                    self.triangles.add(point_index as i16);
                    self.complete.add(false);
                }
                i += 2;
            }
            self.edges.clear();
            point_index += 2;
        }

        // Remove triangles with super triangle vertices.
        let mut i = self.triangles.size - 1;
        while i >= 0 {
            let ta = &self.triangles.items;
            if ta[i as usize] as i32 >= end || ta[(i - 1) as usize] as i32 >= end || ta[(i - 2) as usize] as i32 >= end {
                self.triangles.remove_index(i);
                self.triangles.remove_index(i - 1);
                self.triangles.remove_index(i - 2);
            }
            i -= 3;
        }

        // Convert sorted to unsorted indices.
        if !sorted {
            let oi = &self.original_indices.items;
            for i in 0..self.triangles.size as usize {
                let t = self.triangles.items[i] as i32;
                self.triangles.items[i] = (oi[(t / 2) as usize] as i32 * 2) as i16;
            }
        }

        // Adjust triangles to start from zero and count by 1, not by vertex x,y coordinate pairs.
        if offset == 0 {
            for i in 0..self.triangles.size as usize {
                self.triangles.items[i] = (self.triangles.items[i] as i32 / 2) as i16;
            }
        } else {
            for i in 0..self.triangles.size as usize {
                self.triangles.items[i] = ((self.triangles.items[i] as i32 - offset) / 2) as i16;
            }
        }

        self.sorted_points = sorted_buf;
        &self.triangles
    }

    /// Returns INSIDE if point xp,yp is inside the circumcircle made up of the points x1,y1, x2,y2,
    /// x3,y3. Returns COMPLETE if xp is to the right of the entire circumcircle. Otherwise INCOMPLETE.
    /// Note: a point on the circumcircle edge is considered inside.
    fn circum_circle(xp: f32, yp: f32, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> i32 {
        let xc;
        let yc;
        let y1y2 = (y1 - y2).abs();
        let y2y3 = (y2 - y3).abs();
        if y1y2 < EPSILON {
            if y2y3 < EPSILON {
                return INCOMPLETE;
            }
            let m2 = -(x3 - x2) / (y3 - y2);
            let mx2 = (x2 + x3) / 2.0;
            let my2 = (y2 + y3) / 2.0;
            xc = (x2 + x1) / 2.0;
            yc = m2 * (xc - mx2) + my2;
        } else {
            let m1 = -(x2 - x1) / (y2 - y1);
            let mx1 = (x1 + x2) / 2.0;
            let my1 = (y1 + y2) / 2.0;
            if y2y3 < EPSILON {
                xc = (x3 + x2) / 2.0;
                yc = m1 * (xc - mx1) + my1;
            } else {
                let m2 = -(x3 - x2) / (y3 - y2);
                let mx2 = (x2 + x3) / 2.0;
                let my2 = (y2 + y3) / 2.0;
                xc = (m1 * mx1 - m2 * mx2 + my2 - my1) / (m1 - m2);
                yc = m1 * (xc - mx1) + my1;
            }
        }

        let mut dx = x2 - xc;
        let mut dy = y2 - yc;
        let rsqr = dx * dx + dy * dy;

        dx = xp - xc;
        dx *= dx;
        dy = yp - yc;
        if dx + dy * dy - rsqr <= EPSILON {
            return INSIDE;
        }
        if xp > xc && dx > rsqr { COMPLETE } else { INCOMPLETE }
    }

    /// Sorts x,y pairs of values by the x value.
    fn sort(&mut self, values: &mut [f32], count: i32) {
        let point_count = count / 2;
        self.original_indices.clear();
        self.original_indices.ensure_capacity(point_count);
        for i in 0..point_count {
            self.original_indices.items[i as usize] = i as i16;
        }

        let lower = 0;
        let upper = count - 1;
        let stack = &mut self.quicksort_stack;
        stack.add(lower);
        stack.add(upper - 1);
        while stack.size > 0 {
            let upper = stack.pop();
            let lower = stack.pop();
            if upper <= lower {
                continue;
            }
            let i = Self::quicksort_partition(values, lower, upper, &mut self.original_indices.items);
            if i - lower > upper - i {
                stack.add(lower);
                stack.add(i - 2);
            }
            stack.add(i + 2);
            stack.add(upper);
            if upper - i >= i - lower {
                stack.add(lower);
                stack.add(i - 2);
            }
        }
    }

    fn quicksort_partition(values: &mut [f32], lower: i32, upper: i32, original_indices: &mut [i16]) -> i32 {
        let value = values[lower as usize];
        let mut up = upper;
        let mut down = lower + 2;
        while down < up {
            while down < up && values[down as usize] <= value {
                down += 2;
            }
            while values[up as usize] > value {
                up -= 2;
            }
            if down < up {
                values.swap(down as usize, up as usize);
                values.swap((down + 1) as usize, (up + 1) as usize);
                original_indices.swap((down / 2) as usize, (up / 2) as usize);
            }
        }
        values[lower as usize] = values[up as usize];
        values[up as usize] = value;
        values.swap((lower + 1) as usize, (up + 1) as usize);
        original_indices.swap((lower / 2) as usize, (up / 2) as usize);
        up
    }

    /// Removes all triangles with a centroid outside the specified hull, which may be concave.
    /// Note some triangulations may have triangles whose centroid is inside the hull but a portion is outside.
    pub fn trim(&mut self, triangles: &mut ShortSeq, points: &[f32], hull: &[f32], offset: i32, count: i32) {
        let mut i = triangles.size - 1;
        while i >= 0 {
            let ta = &triangles.items;
            let p1 = ta[(i - 2) as usize] as i32 as usize * 2;
            let p2 = ta[(i - 1) as usize] as i32 as usize * 2;
            let p3 = ta[i as usize] as i32 as usize * 2;
            Geometry::triangle_centroid(
                points[p1],
                points[p1 + 1],
                points[p2],
                points[p2 + 1],
                points[p3],
                points[p3 + 1],
                &mut self.centroid,
            );
            if !Intersector::is_in_polygon(hull, offset, count, self.centroid.x, self.centroid.y) {
                triangles.remove_index(i);
                triangles.remove_index(i - 1);
                triangles.remove_index(i - 2);
            }
            i -= 3;
        }
    }
}
