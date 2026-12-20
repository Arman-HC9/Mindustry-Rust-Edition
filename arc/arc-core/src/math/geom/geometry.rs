// port of: Arc-160.8/arc-core/src/arc/math/geom/Geometry.java

//! Geometry helpers: grid directions, circles, raycasts, triangles and polygons.
//! The Java static direction arrays are module constants (`d4`, `d8`...); `Geometry::d4(i)`
//! indexes them modulo their length.

use super::point2::Point2;
use super::position::Position;
use super::rect::Rect;
use super::vec2::Vec2;
use super::vector::Vector;
use crate::math::angles::Angles;
use crate::math::mathf::{self, Mathf};
use crate::struct_::float_seq::FloatSeq;
use crate::struct_::int_seq::IntSeq;
use crate::struct_::seq::Seq;

pub const d4: [Point2; 4] = [Point2::new(1, 0), Point2::new(0, 1), Point2::new(-1, 0), Point2::new(0, -1)];
pub const d4c: [Point2; 5] = [Point2::new(1, 0), Point2::new(0, 1), Point2::new(-1, 0), Point2::new(0, -1), Point2::new(0, 0)];
pub const d4x: [i32; 4] = [1, 0, -1, 0];
pub const d4y: [i32; 4] = [0, 1, 0, -1];
pub const d8: [Point2; 8] = [
    Point2::new(1, 0),
    Point2::new(1, 1),
    Point2::new(0, 1),
    Point2::new(-1, 1),
    Point2::new(-1, 0),
    Point2::new(-1, -1),
    Point2::new(0, -1),
    Point2::new(1, -1),
];
pub const d8edge: [Point2; 4] = [Point2::new(1, 1), Point2::new(-1, 1), Point2::new(-1, -1), Point2::new(1, -1)];

crate::thread_temp!(fn tmp1() -> Vec2 = Vec2::new(0.0, 0.0));
crate::thread_temp!(fn tmp2() -> Vec2 = Vec2::new(0.0, 0.0));
crate::thread_temp!(fn tmp3() -> Vec2 = Vec2::new(0.0, 0.0));

pub struct Geometry;

impl Geometry {
    pub fn d4(i: i32) -> Point2 {
        d4[Mathf::mod_int(i, 4) as usize]
    }

    pub fn d4x(i: i32) -> i32 {
        d4x[Mathf::mod_int(i, 4) as usize]
    }

    pub fn d4y(i: i32) -> i32 {
        d4y[Mathf::mod_int(i, 4) as usize]
    }

    pub fn d8(i: i32) -> Point2 {
        d8[Mathf::mod_int(i, 8) as usize]
    }

    pub fn d8edge(i: i32) -> Point2 {
        d8edge[Mathf::mod_int(i, 4) as usize]
    }

    /// Calls `cons` for each grid point within `radius` of (x, y).
    pub fn circle(x: i32, y: i32, radius: i32, mut cons: impl FnMut(i32, i32)) {
        for dx in -radius..=radius {
            for dy in -radius..=radius {
                if Mathf::within_origin(dx as f32, dy as f32, radius as f32) {
                    cons(dx + x, dy + y);
                }
            }
        }
    }

    /// `circle(int x, int y, int width, int height, int radius, Intc2 cons)`: clipped to [0,width)x[0,height).
    pub fn circle_bounded(x: i32, y: i32, width: i32, height: i32, radius: i32, mut cons: impl FnMut(i32, i32)) {
        for dx in (x - radius).max(0)..=(x + radius).min(width - 1) {
            for dy in (y - radius).max(0)..=(y + radius).min(height - 1) {
                if Mathf::within(dx as f32, dy as f32, x as f32, y as f32, radius as f32) {
                    cons(dx, dy);
                }
            }
        }
    }

    pub fn vectors_to_floats(result: &Seq<Vec2>) -> FloatSeq {
        let mut out = FloatSeq::with_capacity(result.size() * 2);
        for v in result.iter() {
            out.add2(v.x, v.y);
        }
        out
    }

    /// The element closest to (x, y) (the first one on ties).
    pub fn find_closest<'a, T: Position + ?Sized + 'a>(x: f32, y: f32, list: impl IntoIterator<Item = &'a T>) -> Option<&'a T> {
        Self::find_closest_filter(x, y, list, |_| true)
    }

    /// `findClosest(float x, float y, Iterable<T> list, Boolf<T> predicate)`
    pub fn find_closest_filter<'a, T: Position + ?Sized + 'a>(
        x: f32,
        y: f32,
        list: impl IntoIterator<Item = &'a T>,
        mut predicate: impl FnMut(&T) -> bool,
    ) -> Option<&'a T> {
        let mut closest: Option<&T> = None;
        let mut cdist = 0.0f32;
        for t in list {
            if !predicate(t) {
                continue;
            }
            let dst = t.dst2_xy(x, y);
            if closest.is_none() || dst < cdist {
                closest = Some(t);
                cdist = dst;
            }
        }
        closest
    }

    pub fn find_furthest<'a, T: Position + ?Sized + 'a>(x: f32, y: f32, list: impl IntoIterator<Item = &'a T>) -> Option<&'a T> {
        Self::find_furthest_filter(x, y, list, |_| true)
    }

    pub fn find_furthest_filter<'a, T: Position + ?Sized + 'a>(
        x: f32,
        y: f32,
        list: impl IntoIterator<Item = &'a T>,
        mut predicate: impl FnMut(&T) -> bool,
    ) -> Option<&'a T> {
        let mut furthest: Option<&T> = None;
        let mut fdist = 0.0f32;
        for t in list {
            if !predicate(t) {
                continue;
            }
            let dst = t.dst2_xy(x, y);
            if furthest.is_none() || dst > fdist {
                furthest = Some(t);
                fdist = dst;
            }
        }
        furthest
    }

    /// Outline of a pixelated circle of the given size.
    pub fn pixel_circle(tindex: f32) -> Vec<Vec2> {
        Self::pixel_circle_with(tindex, |index, x, y| Mathf::dst(x as f32, y as f32, index, index) < index - 0.5)
    }

    /// `pixelCircle(float index, SolidChecker checker)`
    pub fn pixel_circle_with(index: f32, checker: impl Fn(f32, i32, i32) -> bool) -> Vec<Vec2> {
        let size = (index * 2.0) as i32;
        let mut ints = IntSeq::new();
        for x in -1..size + 1 {
            for y in -1..size + 1 {
                let s = (checker(index, x, y), checker(index, x - 1, y), checker(index, x, y - 1), checker(index, x - 1, y - 1));
                if (s.0 || s.1 || s.2 || s.3) && !(s.0 && s.1 && s.2 && s.3) {
                    ints.add(x + y * (size + 1));
                }
            }
        }
        let mut path: Seq<Vec2> = Seq::new();
        if size == 3 {
            let mut boxed: Seq<i32> = Seq::new();
            for i in 0..ints.size {
                boxed.add(ints.get(i));
            }
            boxed.sort_float(|i| Angles::angle((i % (size + 1)) as f32, (i / (size + 1)) as f32, index, index));
            ints.clear();
            for i in boxed.iter() {
                ints.add(*i);
            }
        }
        let mut cindex = 0;
        while ints.size > 0 {
            let x = ints.get(cindex) % (size + 1);
            let y = ints.get(cindex) / (size + 1);
            path.add(Vec2::new((x - size / 2) as f32, (y - size / 2) as f32));
            ints.remove_index(cindex);
            for i in 0..ints.size {
                let x2 = ints.get(i) % (size + 1);
                let y2 = ints.get(i) / (size + 1);
                if (x2 - x).abs() <= 1 && (y2 - y).abs() <= 1 && !((x2 - x).abs() == 1 && (y2 - y).abs() == 1) {
                    cindex = i;
                    break;
                }
            }
        }
        path.to_array()
    }

    /// Vertices of a regular polygon (first vertex at the top).
    pub fn reg_poly(amount: i32, size: f32) -> Vec<f32> {
        let mut v = vec![0.0f32; (amount * 2) as usize];
        let mut vec = Vec2::new(1.0, 1.0);
        vec.set_length(size);
        for i in 0..amount {
            vec.set_angle((360.0 / amount as f32) * i as f32 + 90.0);
            v[(i * 2) as usize] = vec.x;
            v[(i * 2 + 1) as usize] = vec.y;
        }
        v
    }

    /// Calls `pos` at regular steps along the line; returns the leftover offset.
    pub fn iterate_line(_start: f32, x1: f32, y1: f32, x2: f32, y2: f32, segment: f32, mut pos: impl FnMut(f32, f32)) -> f32 {
        let len = Mathf::dst(x1, y1, x2, y2);
        let steps = (len / segment) as i32;
        let step = 1.0 / steps as f32;
        let mut offset = len;
        tmp2().set_xy(x2, y2);
        for i in 0..steps {
            let s = step * i as f32;
            let t2 = *tmp2();
            let t1 = tmp1();
            t1.set_xy(x1, y1);
            t1.lerp(&t2, s);
            let (px, py) = (t1.x, t1.y);
            pos(px, py);
            offset -= step;
        }
        offset
    }

    /// Calls `it(x, y, x2, y2)` for each edge of the polygon, closing it.
    pub fn iterate_poly_segments(vertices: &[f32], mut it: impl FnMut(f32, f32, f32, f32)) {
        let mut i = 0;
        while i < vertices.len() {
            let x = vertices[i];
            let y = vertices[i + 1];
            let (x2, y2) = if i == vertices.len() - 2 { (vertices[0], vertices[1]) } else { (vertices[i + 2], vertices[i + 3]) };
            it(x, y, x2, y2);
            i += 2;
        }
    }

    pub fn iterate_polygon(mut path: impl FnMut(f32, f32), vertices: &[f32]) {
        let mut i = 0;
        while i < vertices.len() {
            path(vertices[i], vertices[i + 1]);
            i += 2;
        }
    }

    pub fn get_d4_points() -> &'static [Point2; 4] {
        &d4
    }

    pub fn get_d8_points() -> &'static [Point2; 8] {
        &d8
    }

    pub fn get_d8_edge_points() -> &'static [Point2; 4] {
        &d8edge
    }

    /// Bresenham line from (x0f, y0f) to (x1, y1); stops and returns true when `cons` accepts a point.
    pub fn raycast(x0f: i32, y0f: i32, x1: i32, y1: i32, mut cons: impl FnMut(i32, i32) -> bool) -> bool {
        let mut x0 = x0f;
        let mut y0 = y0f;
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;
        loop {
            if cons(x0, y0) {
                return true;
            }
            if x0 == x1 && y0 == y1 {
                return false;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x0 += sx;
            }
            if e2 < dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// `raycastRect(float startx, float starty, float endx, float endy, Rect rect)`
    pub fn raycast_rect(startx: f32, starty: f32, endx: f32, endy: f32, rect: &Rect) -> Option<Vec2> {
        Self::raycast_rect_xy(
            startx,
            starty,
            endx,
            endy,
            rect.x + rect.width / 2.0,
            rect.y + rect.height / 2.0,
            rect.width / 2.0,
            rect.height / 2.0,
        )
    }

    /// The hit point of the segment on the box centered at (x, y) with half extents, or None.
    pub fn raycast_rect_xy(startx: f32, starty: f32, endx: f32, endy: f32, x: f32, y: f32, halfx: f32, halfy: f32) -> Option<Vec2> {
        let deltax = endx - startx;
        let deltay = endy - starty;
        let scale_x = 1.0 / deltax;
        let scale_y = 1.0 / deltay;
        let sign_x = Mathf::sign(scale_x) as f32;
        let sign_y = Mathf::sign(scale_y) as f32;
        let near_time_x = (x - sign_x * halfx - startx) * scale_x;
        let near_time_y = (y - sign_y * halfy - starty) * scale_y;
        let far_time_x = (x + sign_x * halfx - startx) * scale_x;
        let far_time_y = (y + sign_y * halfy - starty) * scale_y;
        if near_time_x > far_time_y || near_time_y > far_time_x {
            return None;
        }
        let near_time = mathf::java_fmax(near_time_x, near_time_y);
        let far_time = mathf::java_fmin(far_time_x, far_time_y);
        if near_time >= 1.0 || far_time <= 0.0 {
            return None;
        }
        let htime = Mathf::clamp01(near_time);
        let hit = tmp1();
        hit.x = startx + htime * deltax;
        hit.y = starty + htime * deltay;
        Some(*hit)
    }

    /// Minimum translation vector to separate rectangle `a` from `b` (uses the shared temporary, as Java).
    pub fn overlap(a: &Rect, b: &Rect, _x: bool) -> Vec2 {
        let t = tmp1();
        let mut penetration = 0.0f32;
        let ax = a.x + a.width / 2.0;
        let bx = b.x + b.width / 2.0;
        let ay = a.y + a.height / 2.0;
        let by = b.y + b.height / 2.0;
        let nx = ax - bx;
        let ny = ay - by;
        let aex = a.width / 2.0;
        let bex = b.width / 2.0;
        let xoverlap = aex + bex - nx.abs();
        if xoverlap.abs() > 0.0 {
            let aey = a.height / 2.0;
            let bey = b.height / 2.0;
            let yoverlap = aey + bey - ny.abs();
            if yoverlap.abs() > 0.0 {
                if xoverlap.abs() < yoverlap.abs() {
                    t.x = if nx < 0.0 { 1.0 } else { -1.0 };
                    t.y = 0.0;
                    penetration = xoverlap;
                } else {
                    t.x = 0.0;
                    t.y = if ny < 0.0 { 1.0 } else { -1.0 };
                    penetration = yoverlap;
                }
            }
        }
        let m = mathf::java_fmax(penetration, 0.0);
        let cx = m * t.x;
        let cy = m * t.y;
        t.x = -cx;
        t.y = -cy;
        *t
    }

    /// Computes the barycentric coordinates v,w for the specified point in the triangle.
    pub fn to_barycoord<'a>(p: &Vec2, a: &Vec2, b: &Vec2, c: &Vec2, barycentric_out: &'a mut Vec2) -> &'a mut Vec2 {
        let v0 = *tmp1().set(b).sub(a);
        let v1 = *tmp2().set(c).sub(a);
        let v2 = *tmp3().set(p).sub(a);
        let d00 = v0.dot(&v0);
        let d01 = v0.dot(&v1);
        let d11 = v1.dot(&v1);
        let d20 = v2.dot(&v0);
        let d21 = v2.dot(&v1);
        let denom = d00 * d11 - d01 * d01;
        barycentric_out.x = (d11 * d20 - d01 * d21) / denom;
        barycentric_out.y = (d00 * d21 - d01 * d20) / denom;
        barycentric_out
    }

    /// True if the barycentric coordinates are inside the triangle.
    pub fn barycoord_inside_triangle(barycentric: &Vec2) -> bool {
        barycentric.x >= 0.0 && barycentric.y >= 0.0 && barycentric.x + barycentric.y <= 1.0
    }

    /// Interpolates a point inside the triangle from barycentric coordinates.
    pub fn from_barycoord<'a>(barycentric: &Vec2, a: &Vec2, b: &Vec2, c: &Vec2, interpolated_out: &'a mut Vec2) -> &'a mut Vec2 {
        let u = 1.0 - barycentric.x - barycentric.y;
        interpolated_out.x = u * a.x + barycentric.x * b.x + barycentric.y * c.x;
        interpolated_out.y = u * a.y + barycentric.x * b.y + barycentric.y * c.y;
        interpolated_out
    }

    /// `fromBarycoord(Vec2 barycentric, float a, float b, float c)`
    pub fn from_barycoord_f(barycentric: &Vec2, a: f32, b: f32, c: f32) -> f32 {
        let u = 1.0 - barycentric.x - barycentric.y;
        u * a + barycentric.x * b + barycentric.y * c
    }

    /// Lowest positive root of the quadratic `ax² + bx + c`, or NaN.
    pub fn lowest_positive_root(a: f32, b: f32, c: f32) -> f32 {
        let det = b * b - 4.0 * a * c;
        if det < 0.0 {
            return f32::NAN;
        }
        let sqrt_d = (det as f64).sqrt() as f32;
        let inv_a = 1.0 / (2.0 * a);
        let mut r1 = (-b - sqrt_d) * inv_a;
        let mut r2 = (-b + sqrt_d) * inv_a;
        if r1 > r2 {
            std::mem::swap(&mut r1, &mut r2);
        }
        if r1 > 0.0 {
            return r1;
        }
        if r2 > 0.0 {
            return r2;
        }
        f32::NAN
    }

    pub fn colinear(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> bool {
        let dx21 = x2 - x1;
        let dy21 = y2 - y1;
        let dx32 = x3 - x2;
        let dy32 = y3 - y2;
        let det = dx32 * dy21 - dx21 * dy32;
        det.abs() < mathf::FLOAT_ROUNDING_ERROR
    }

    pub fn triangle_centroid(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, centroid: &mut Vec2) -> &mut Vec2 {
        centroid.x = (x1 + x2 + x3) / 3.0;
        centroid.y = (y1 + y2 + y3) / 3.0;
        centroid
    }

    /// Panics if the points are colinear.
    pub fn triangle_circumcenter(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, circumcenter: &mut Vec2) -> &mut Vec2 {
        let dx21 = x2 - x1;
        let dy21 = y2 - y1;
        let dx32 = x3 - x2;
        let dy32 = y3 - y2;
        let dx13 = x1 - x3;
        let dy13 = y1 - y3;
        let mut det = dx32 * dy21 - dx21 * dy32;
        if det.abs() < mathf::FLOAT_ROUNDING_ERROR {
            panic!("IllegalArgumentException: Triangle points must not be colinear.");
        }
        det *= 2.0;
        let sqr1 = x1 * x1 + y1 * y1;
        let sqr2 = x2 * x2 + y2 * y2;
        let sqr3 = x3 * x3 + y3 * y3;
        circumcenter.set_xy((sqr1 * dy32 + sqr2 * dy13 + sqr3 * dy21) / det, -(sqr1 * dx32 + sqr2 * dx13 + sqr3 * dx21) / det)
    }

    pub fn triangle_circumradius(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> f32 {
        let (x, y);
        if (y2 - y1).abs() < mathf::FLOAT_ROUNDING_ERROR {
            let m2 = -(x3 - x2) / (y3 - y2);
            let mx2 = (x2 + x3) / 2.0;
            let my2 = (y2 + y3) / 2.0;
            x = (x2 + x1) / 2.0;
            y = m2 * (x - mx2) + my2;
        } else if (y3 - y2).abs() < mathf::FLOAT_ROUNDING_ERROR {
            let m1 = -(x2 - x1) / (y2 - y1);
            let mx1 = (x1 + x2) / 2.0;
            let my1 = (y1 + y2) / 2.0;
            x = (x3 + x2) / 2.0;
            y = m1 * (x - mx1) + my1;
        } else {
            let m1 = -(x2 - x1) / (y2 - y1);
            let m2 = -(x3 - x2) / (y3 - y2);
            let mx1 = (x1 + x2) / 2.0;
            let mx2 = (x2 + x3) / 2.0;
            let my1 = (y1 + y2) / 2.0;
            let my2 = (y2 + y3) / 2.0;
            x = (m1 * mx1 - m2 * mx2 + my2 - my1) / (m1 - m2);
            y = m1 * (x - mx1) + my1;
        }
        let dx = x1 - x;
        let dy = y1 - y;
        ((dx * dx + dy * dy) as f64).sqrt() as f32
    }

    /// Ratio of the shortest vertex length to the circumradius.
    pub fn triangle_quality(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> f32 {
        let length1 = ((x1 * x1 + y1 * y1) as f64).sqrt() as f32;
        let length2 = ((x2 * x2 + y2 * y2) as f64).sqrt() as f32;
        let length3 = ((x3 * x3 + y3 * y3) as f64).sqrt() as f32;
        mathf::java_fmin(length1, mathf::java_fmin(length2, length3)) / Self::triangle_circumradius(x1, y1, x2, y2, x3, y3)
    }

    pub fn triangle_area(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> f32 {
        ((x1 - x3) * (y2 - y1) - (x1 - x2) * (y3 - y1)).abs() * 0.5
    }

    pub fn quadrilateral_centroid(
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
        centroid: &mut Vec2,
    ) -> &mut Vec2 {
        let avg_x1 = (x1 + x2 + x3) / 3.0;
        let avg_y1 = (y1 + y2 + y3) / 3.0;
        let avg_x2 = (x1 + x4 + x3) / 3.0;
        let avg_y2 = (y1 + y4 + y3) / 3.0;
        centroid.x = avg_x1 - (avg_x1 - avg_x2) / 2.0;
        centroid.y = avg_y1 - (avg_y1 - avg_y2) / 2.0;
        centroid
    }

    /// Centroid of a polygon given as consecutive x,y pairs. Panics if fewer than 3 points.
    pub fn polygon_centroid<'a>(polygon: &[f32], offset: i32, count: i32, centroid: &'a mut Vec2) -> &'a mut Vec2 {
        if count < 6 {
            panic!("IllegalArgumentException: A polygon must have 3 or more coordinate pairs.");
        }
        let (mut x, mut y, mut signed_area) = (0.0f32, 0.0f32, 0.0f32);
        let mut i = offset as usize;
        let n = (offset + count - 2) as usize;
        while i < n {
            let (x0, y0, x1, y1) = (polygon[i], polygon[i + 1], polygon[i + 2], polygon[i + 3]);
            let a = x0 * y1 - x1 * y0;
            signed_area += a;
            x += (x0 + x1) * a;
            y += (y0 + y1) * a;
            i += 2;
        }
        let (x0, y0, x1, y1) = (polygon[i], polygon[i + 1], polygon[offset as usize], polygon[offset as usize + 1]);
        let a = x0 * y1 - x1 * y0;
        signed_area += a;
        x += (x0 + x1) * a;
        y += (y0 + y1) * a;
        if signed_area == 0.0 {
            centroid.x = 0.0;
            centroid.y = 0.0;
        } else {
            signed_area *= 0.5;
            centroid.x = x / (6.0 * signed_area);
            centroid.y = y / (6.0 * signed_area);
        }
        centroid
    }

    /// Signed area of a polygon (positive if counter-clockwise).
    pub fn polygon_area(polygon: &[f32], offset: i32, count: i32) -> f32 {
        let mut area = 0.0f32;
        let n = offset + count;
        let mut i = offset;
        while i < n {
            let y1 = i + 1;
            let mut x2 = (i + 2) % n;
            if x2 < offset {
                x2 += offset;
            }
            let mut y2 = (i + 3) % n;
            if y2 < offset {
                y2 += offset;
            }
            area += polygon[i as usize] * polygon[y2 as usize];
            area -= polygon[x2 as usize] * polygon[y1 as usize];
            i += 2;
        }
        area * 0.5
    }

    /// `ensureCCW(float[] polygon)`
    pub fn ensure_ccw(polygon: &mut [f32]) {
        let len = polygon.len() as i32;
        Self::ensure_ccw_range(polygon, 0, len);
    }

    /// Reverses the vertex order if the polygon is clockwise.
    pub fn ensure_ccw_range(polygon: &mut [f32], offset: i32, count: i32) {
        if !Self::is_clockwise(polygon, offset, count) {
            return;
        }
        let last_x = offset + count - 2;
        let mut i = offset;
        let n = offset + count / 2;
        while i < n {
            let other = (last_x - i) as usize;
            let iu = i as usize;
            polygon.swap(iu, other);
            polygon.swap(iu + 1, other + 1);
            i += 2;
        }
    }

    pub fn is_clockwise(polygon: &[f32], offset: i32, count: i32) -> bool {
        if count <= 2 {
            return false;
        }
        let mut area = 0.0f32;
        let mut i = offset as usize;
        let n = (offset + count - 3) as usize;
        while i < n {
            let (p1x, p1y, p2x, p2y) = (polygon[i], polygon[i + 1], polygon[i + 2], polygon[i + 3]);
            area += p1x * p2y - p2x * p1y;
            i += 2;
        }
        let p1x = polygon[(offset + count - 2) as usize];
        let p1y = polygon[(offset + count - 1) as usize];
        let p2x = polygon[offset as usize];
        let p2y = polygon[offset as usize + 1];
        area + p1x * p2y - p2x * p1y < 0.0
    }
}
