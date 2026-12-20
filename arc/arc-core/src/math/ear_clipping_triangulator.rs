// port of: Arc-160.8/arc-core/src/arc/math/EarClippingTriangulator.java

//! A simple implementation of the ear cutting algorithm to triangulate simple polygons without
//! holes. Polygons with holes, crossing edges or 3 consecutive colinear points are not supported.
//! The output (triangle index order) is identical to the Java version.

use crate::struct_::float_seq::FloatSeq;
use crate::struct_::int_seq::IntSeq;
use crate::struct_::short_seq::ShortSeq;

const CONCAVE: i32 = -1;
const CONVEX: i32 = 1;

pub struct EarClippingTriangulator {
    indices_array: ShortSeq,
    vertex_types: IntSeq,
    triangles: ShortSeq,
    vertex_count: i32,
}

impl Default for EarClippingTriangulator {
    fn default() -> Self {
        Self::new()
    }
}

fn are_vertices_clockwise(vertices: &[f32], offset: i32, count: i32) -> bool {
    if count <= 2 {
        return false;
    }
    let mut area = 0.0f32;
    let mut i = offset as usize;
    let n = (offset + count - 3) as usize;
    while i < n {
        let (p1x, p1y, p2x, p2y) = (vertices[i], vertices[i + 1], vertices[i + 2], vertices[i + 3]);
        area += p1x * p2y - p2x * p1y;
        i += 2;
    }
    let p1x = vertices[(offset + count - 2) as usize];
    let p1y = vertices[(offset + count - 1) as usize];
    let p2x = vertices[offset as usize];
    let p2y = vertices[offset as usize + 1];
    area + p1x * p2y - p2x * p1y < 0.0
}

/// `(int)Math.signum(area)`
fn compute_spanned_area_sign(p1x: f32, p1y: f32, p2x: f32, p2y: f32, p3x: f32, p3y: f32) -> i32 {
    let mut area = p1x * (p3y - p2y);
    area += p2x * (p1y - p3y);
    area += p3x * (p2y - p1y);
    if area > 0.0 {
        1
    } else if area < 0.0 {
        -1
    } else {
        0
    }
}

impl EarClippingTriangulator {
    pub fn new() -> Self {
        EarClippingTriangulator { indices_array: ShortSeq::new(), vertex_types: IntSeq::new(), triangles: ShortSeq::new(), vertex_count: 0 }
    }

    /// `computeTriangles(FloatSeq vertices)`
    pub fn compute_triangles_seq(&mut self, vertices: &FloatSeq) -> &ShortSeq {
        self.compute_triangles(&vertices.items, 0, vertices.size)
    }

    /// `computeTriangles(float[] vertices)`
    pub fn compute_triangles_array(&mut self, vertices: &[f32]) -> &ShortSeq {
        self.compute_triangles(vertices, 0, vertices.len() as i32)
    }

    /// Triangulates the given (convex or concave) simple polygon to a list of triangle vertices.
    /// Returns triples of triangle indices in clockwise order; the list is reused by the next call.
    pub fn compute_triangles(&mut self, vertices: &[f32], offset: i32, count: i32) -> &ShortSeq {
        let vertex_count = count / 2;
        self.vertex_count = vertex_count;
        let vertex_offset = offset / 2;
        self.indices_array.clear();
        self.indices_array.ensure_capacity(vertex_count);
        self.indices_array.size = vertex_count;
        {
            let indices = &mut self.indices_array.items;
            if are_vertices_clockwise(vertices, offset, count) {
                for i in 0..vertex_count {
                    indices[i as usize] = (vertex_offset + i) as i16;
                }
            } else {
                let n = vertex_count - 1;
                for i in 0..vertex_count {
                    indices[i as usize] = (vertex_offset + n - i) as i16; // Reversed.
                }
            }
        }
        self.vertex_types.clear();
        self.vertex_types.ensure_capacity(vertex_count);
        for i in 0..vertex_count {
            let t = self.classify_vertex(vertices, i);
            self.vertex_types.add(t);
        }
        self.triangles.clear();
        self.triangles.ensure_capacity((vertex_count - 2).max(0) * 3);
        self.triangulate(vertices);
        &self.triangles
    }

    fn triangulate(&mut self, vertices: &[f32]) {
        while self.vertex_count > 3 {
            let ear_tip_index = self.find_ear_tip(vertices);
            self.cut_ear_tip(ear_tip_index);
            // The type of the two vertices adjacent to the clipped vertex may have changed.
            let previous_index = self.previous_index(ear_tip_index);
            let next_index = if ear_tip_index == self.vertex_count { 0 } else { ear_tip_index };
            let pt = self.classify_vertex(vertices, previous_index);
            self.vertex_types.items[previous_index as usize] = pt;
            let nt = self.classify_vertex(vertices, next_index);
            self.vertex_types.items[next_index as usize] = nt;
        }
        if self.vertex_count == 3 {
            let indices = &self.indices_array.items;
            let (a, b, c) = (indices[0], indices[1], indices[2]);
            self.triangles.add(a);
            self.triangles.add(b);
            self.triangles.add(c);
        }
    }

    /// CONCAVE or CONVEX (or 0 if the vertex is colinear with its neighbors).
    fn classify_vertex(&self, vertices: &[f32], index: i32) -> i32 {
        let indices = &self.indices_array.items;
        let previous = indices[self.previous_index(index) as usize] as i32 as usize * 2;
        let current = indices[index as usize] as i32 as usize * 2;
        let next = indices[self.next_index(index) as usize] as i32 as usize * 2;
        compute_spanned_area_sign(
            vertices[previous],
            vertices[previous + 1],
            vertices[current],
            vertices[current + 1],
            vertices[next],
            vertices[next + 1],
        )
    }

    fn find_ear_tip(&self, vertices: &[f32]) -> i32 {
        let vertex_count = self.vertex_count;
        for i in 0..vertex_count {
            if self.is_ear_tip(vertices, i) {
                return i;
            }
        }
        // Desperate mode: if no vertex is an ear tip, we are dealing with a degenerate polygon
        // (e.g. nearly collinear). Note that the input was not necessarily degenerate, but we
        // could have made it so by clipping some valid ears.
        let vertex_types = &self.vertex_types.items;
        for i in 0..vertex_count {
            if vertex_types[i as usize] != CONCAVE {
                return i;
            }
        }
        0 // If all vertices are concave, just return the first one.
    }

    fn is_ear_tip(&self, vertices: &[f32], ear_tip_index: i32) -> bool {
        let vertex_types = &self.vertex_types.items;
        if vertex_types[ear_tip_index as usize] == CONCAVE {
            return false;
        }
        let previous_index = self.previous_index(ear_tip_index);
        let next_index = self.next_index(ear_tip_index);
        let indices = &self.indices_array.items;
        let p1 = indices[previous_index as usize] as i32 as usize * 2;
        let p2 = indices[ear_tip_index as usize] as i32 as usize * 2;
        let p3 = indices[next_index as usize] as i32 as usize * 2;
        let (p1x, p1y) = (vertices[p1], vertices[p1 + 1]);
        let (p2x, p2y) = (vertices[p2], vertices[p2 + 1]);
        let (p3x, p3y) = (vertices[p3], vertices[p3 + 1]);
        // Check if any point is inside the triangle formed by previous, current and next vertices.
        // Only consider vertices that are not part of this triangle, or else we'll always find one inside.
        let mut i = self.next_index(next_index);
        while i != previous_index {
            // Concave vertices can obviously be inside the candidate ear, but so can tangential
            // vertices if they coincide with one of the triangle's vertices.
            if vertex_types[i as usize] != CONVEX {
                let v = indices[i as usize] as i32 as usize * 2;
                let vx = vertices[v];
                let vy = vertices[v + 1];
                // Because the polygon has clockwise winding order, the area sign will be positive if
                // the point is strictly inside. It will be 0 on the edge, which we want to include as well.
                if compute_spanned_area_sign(p3x, p3y, p1x, p1y, vx, vy) >= 0
                    && compute_spanned_area_sign(p1x, p1y, p2x, p2y, vx, vy) >= 0
                    && compute_spanned_area_sign(p2x, p2y, p3x, p3y, vx, vy) >= 0
                {
                    return false;
                }
            }
            i = self.next_index(i);
        }
        true
    }

    fn cut_ear_tip(&mut self, ear_tip_index: i32) {
        let indices = &self.indices_array.items;
        let a = indices[self.previous_index(ear_tip_index) as usize];
        let b = indices[ear_tip_index as usize];
        let c = indices[self.next_index(ear_tip_index) as usize];
        self.triangles.add(a);
        self.triangles.add(b);
        self.triangles.add(c);
        self.indices_array.remove_index(ear_tip_index);
        self.vertex_types.remove_index(ear_tip_index);
        self.vertex_count -= 1;
    }

    fn previous_index(&self, index: i32) -> i32 {
        (if index == 0 { self.vertex_count } else { index }) - 1
    }

    fn next_index(&self, index: i32) -> i32 {
        (index + 1) % self.vertex_count
    }
}
