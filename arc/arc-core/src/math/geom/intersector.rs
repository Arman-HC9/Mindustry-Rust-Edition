// port of: Arc-160.8/arc-core/src/arc/math/geom/Intersector.java

//! Static methods for intersection testing between rays, segments, circles, rectangles and polygons.
//! The Java static scratch objects (`floatArray`, `ip`, `tmp`...) are locals here; results are identical.

use super::circle::Circle;
use super::polygon::Polygon;
use super::rect::Rect;
use super::shape2_d::Shape2D;
use super::vec2::Vec2;
use super::vec3::Vec3;
use super::vector::Vector;
use crate::math::mathf::{self, Mathf};
use crate::struct_::float_seq::FloatSeq;
use crate::struct_::seq::Seq;

/// `Intersector.MinimumTranslationVector`
#[derive(Clone, Copy, Debug, Default)]
pub struct MinimumTranslationVector {
    /// Unit length vector that indicates the direction for the separation.
    pub normal: Vec2,
    /// Distance of the translation required for the separation.
    pub depth: f32,
}

/// `(int)Math.signum(f)`
fn signum_int(f: f32) -> i32 {
    if f > 0.0 {
        1
    } else if f < 0.0 {
        -1
    } else {
        0
    }
}

pub struct Intersector;

impl Intersector {
    /// Sutherland-Hodgman clipping of `p1` by `p2`: returns the clipped polygon (empty if none).
    fn clip_polygons(p1: &[f32], p2: &[f32]) -> Option<FloatSeq> {
        let mut float_array2 = FloatSeq::new();
        let mut float_array = FloatSeq::new();
        float_array2.add_all_array(p1);
        let mut ep1 = Vec2::default();
        let mut ep2 = Vec2::default();
        let mut s = Vec2::default();
        let mut e = Vec2::default();
        let mut ip = Vec2::default();
        let mut i = 0;
        while i < p2.len() {
            ep1.set_xy(p2[i], p2[i + 1]);
            if i < p2.len() - 2 {
                ep2.set_xy(p2[i + 2], p2[i + 3]);
            } else {
                ep2.set_xy(p2[0], p2[1]);
            }
            if float_array2.size == 0 {
                return None;
            }
            s.set_xy(float_array2.get(float_array2.size - 2), float_array2.get(float_array2.size - 1));
            let mut j = 0;
            while j < float_array2.size {
                e.set_xy(float_array2.get(j), float_array2.get(j + 1));
                if Self::point_line_side(&ep2, &ep1, &e) > 0 {
                    if Self::point_line_side(&ep2, &ep1, &s) <= 0 {
                        Self::intersect_lines(&s, &e, &ep1, &ep2, Some(&mut ip));
                        if float_array.size < 2
                            || float_array.get(float_array.size - 2) != ip.x
                            || float_array.get(float_array.size - 1) != ip.y
                        {
                            float_array.add(ip.x);
                            float_array.add(ip.y);
                        }
                    }
                    float_array.add(e.x);
                    float_array.add(e.y);
                } else if Self::point_line_side(&ep2, &ep1, &s) > 0 {
                    Self::intersect_lines(&s, &e, &ep1, &ep2, Some(&mut ip));
                    float_array.add(ip.x);
                    float_array.add(ip.y);
                }
                s.set_xy(e.x, e.y);
                j += 2;
            }
            float_array2.clear();
            float_array2.add_all(&float_array);
            float_array.clear();
            i += 2;
        }
        Some(float_array2)
    }

    /// `intersectPolygons(float[] p1, float[] p2)`: whether the two polygons overlap.
    pub fn intersect_polygons(p1: &[f32], p2: &[f32]) -> bool {
        if p1.is_empty() || p2.is_empty() {
            return false;
        }
        match Self::clip_polygons(p1, p2) {
            Some(r) => r.size != 0,
            None => false,
        }
    }

    /// `isInTriangle(Vec3 point, Vec3 t1, Vec3 t2, Vec3 t3)`
    pub fn is_in_triangle_3d(point: &Vec3, t1: &Vec3, t2: &Vec3, t3: &Vec3) -> bool {
        let mut v0 = *t1;
        v0.sub(point);
        let mut v1 = *t2;
        v1.sub(point);
        let mut v2 = *t3;
        v2.sub(point);
        let ab = v0.dot(&v1);
        let ac = v0.dot(&v2);
        let bc = v1.dot(&v2);
        let cc = v2.dot(&v2);
        if bc * ac - cc * ab < 0.0 {
            return false;
        }
        let bb = v1.dot(&v1);
        !(ab * bc - ac * bb < 0.0)
    }

    pub fn is_inside_hexagon(cx: f32, cy: f32, d: f32, x: f32, y: f32) -> bool {
        let dx = (x - cx).abs() / d;
        let dy = (y - cy).abs() / d;
        let a = 0.25 * mathf::sqrt3;
        (dy <= a) && ((a * dx) as f64 + 0.25 * dy as f64 <= 0.5 * a as f64)
    }

    pub fn is_in_regular_polygon(sides: i32, cx: f32, cy: f32, radius: f32, rotation: f32, x: f32, y: f32) -> bool {
        let mut float_array = FloatSeq::new();
        let mut s = Vec2::default();
        for i in 0..sides {
            s.trns(i as f32 * 360.0 / sides as f32 + rotation, radius);
            float_array.add2(cx + s.x, cy + s.y);
        }
        Self::is_in_polygon(&float_array.items, 0, float_array.size, x, y)
    }

    /// `isInTriangle(Vec2 p, Vec2 a, Vec2 b, Vec2 c)`
    pub fn is_in_triangle_v(p: &Vec2, a: &Vec2, b: &Vec2, c: &Vec2) -> bool {
        Self::is_in_triangle(p.x, p.y, a.x, a.y, b.x, b.y, c.x, c.y)
    }

    /// Returns true if the given point is inside the triangle.
    pub fn is_in_triangle(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> bool {
        let px1 = px - ax;
        let py1 = py - ay;
        let side12 = (bx - ax) * py1 - (by - ay) * px1 > 0.0;
        if ((cx - ax) * py1 - (cy - ay) * px1 > 0.0) == side12 {
            return false;
        }
        ((cx - bx) * (py - by) - (cy - by) * (px - bx) > 0.0) == side12
    }

    /// `pointLineSide(Vec2, Vec2, Vec2)`: -1 if the point is to the right of the line, 1 if left, 0 on the line.
    pub fn point_line_side(line_point1: &Vec2, line_point2: &Vec2, point: &Vec2) -> i32 {
        Self::point_line_side_xy(line_point1.x, line_point1.y, line_point2.x, line_point2.y, point.x, point.y)
    }

    pub fn point_line_side_xy(lp1x: f32, lp1y: f32, lp2x: f32, lp2y: f32, px: f32, py: f32) -> i32 {
        signum_int((lp2x - lp1x) * (py - lp1y) - (lp2y - lp1y) * (px - lp1x))
    }

    /// `isInPolygon(Seq<Vec2> polygon, Vec2 point)`
    pub fn is_in_polygon_seq(polygon: &Seq<Vec2>, point: &Vec2) -> bool {
        let mut last_vertice = *polygon.peek();
        let mut odd_nodes = false;
        for i in 0..polygon.size() {
            let vertice = *polygon.get(i);
            if ((vertice.y < point.y && last_vertice.y >= point.y) || (last_vertice.y < point.y && vertice.y >= point.y))
                && vertice.x + (point.y - vertice.y) / (last_vertice.y - vertice.y) * (last_vertice.x - vertice.x) < point.x
            {
                odd_nodes = !odd_nodes;
            }
            last_vertice = vertice;
        }
        odd_nodes
    }

    /// Returns true if the specified point is in the polygon (x,y pairs from `offset`, `count` floats).
    pub fn is_in_polygon(polygon: &[f32], offset: i32, count: i32, x: f32, y: f32) -> bool {
        let mut odd_nodes = false;
        let mut j = offset + count - 2;
        let n = j;
        let mut i = offset;
        while i <= n {
            let yi = polygon[(i + 1) as usize];
            let yj = polygon[(j + 1) as usize];
            if (yi < y && yj >= y) || (yj < y && yi >= y) {
                let xi = polygon[i as usize];
                if xi + (y - yi) / (yj - yi) * (polygon[j as usize] - xi) < x {
                    odd_nodes = !odd_nodes;
                }
            }
            j = i;
            i += 2;
        }
        odd_nodes
    }

    /// `intersectPolygons(Polygon p1, Polygon p2, Polygon overlap)`: whether the polygons overlap;
    /// if so and `overlap` is given, it receives the overlapping polygon.
    pub fn intersect_polygons_overlap(p1: &Polygon, p2: &Polygon, overlap: Option<&mut Polygon>) -> bool {
        if p1.get_vertices().is_empty() || p2.get_vertices().is_empty() {
            return false;
        }
        let v1 = p1.get_transformed_vertices().clone();
        let v2 = p2.get_transformed_vertices().clone();
        let Some(result) = Self::clip_polygons(&v1, &v2) else {
            return false;
        };
        if result.size != 0 {
            if let Some(overlap) = overlap {
                if overlap.get_vertices().len() == result.size as usize {
                    // Java copies in place without marking the polygon dirty.
                    overlap.get_vertices_mut().copy_from_slice(&result.items[..result.size as usize]);
                } else {
                    overlap.set_vertices(result.to_array());
                }
            }
            true
        } else {
            false
        }
    }

    /// `distanceLinePoint(Vec2 start, Vec2 end, Vec2 point)`
    pub fn distance_line_point_v(start: &Vec2, end: &Vec2, point: &Vec2) -> f32 {
        Self::distance_line_point(start.x, start.y, end.x, end.y, point.x, point.y)
    }

    /// Distance from a point to the infinite line through (start, end).
    pub fn distance_line_point(start_x: f32, start_y: f32, end_x: f32, end_y: f32, point_x: f32, point_y: f32) -> f32 {
        let normal_length = (((end_x - start_x) * (end_x - start_x) + (end_y - start_y) * (end_y - start_y)) as f64).sqrt() as f32;
        ((point_x - start_x) * (end_y - start_y) - (point_y - start_y) * (end_x - start_x)).abs() / normal_length
    }

    pub fn distance_segment_point(start_x: f32, start_y: f32, end_x: f32, end_y: f32, point_x: f32, point_y: f32) -> f32 {
        let mut v = Vec2::default();
        Self::nearest_segment_point(start_x, start_y, end_x, end_y, point_x, point_y, &mut v).dst_xy(point_x, point_y)
    }

    /// `distanceSegmentPoint(Vec2 start, Vec2 end, Vec2 point)`
    pub fn distance_segment_point_v(start: &Vec2, end: &Vec2, point: &Vec2) -> f32 {
        let mut v = Vec2::default();
        Self::nearest_segment_point_v(start, end, point, &mut v).dst(point)
    }

    /// `nearestSegmentPoint(Vec2 start, Vec2 end, Vec2 point, Vec2 nearest)`
    pub fn nearest_segment_point_v<'a>(start: &Vec2, end: &Vec2, point: &Vec2, nearest: &'a mut Vec2) -> &'a mut Vec2 {
        let length2 = start.dst2(end);
        if length2 == 0.0 {
            return nearest.set(start);
        }
        let t = ((point.x - start.x) * (end.x - start.x) + (point.y - start.y) * (end.y - start.y)) / length2;
        if t < 0.0 {
            return nearest.set(start);
        }
        if t > 1.0 {
            return nearest.set(end);
        }
        nearest.set_xy(start.x + t * (end.x - start.x), start.y + t * (end.y - start.y))
    }

    /// The point on the segment nearest to the specified point.
    pub fn nearest_segment_point(
        start_x: f32,
        start_y: f32,
        end_x: f32,
        end_y: f32,
        point_x: f32,
        point_y: f32,
        nearest: &mut Vec2,
    ) -> &mut Vec2 {
        let x_diff = end_x - start_x;
        let y_diff = end_y - start_y;
        let length2 = x_diff * x_diff + y_diff * y_diff;
        if length2 == 0.0 {
            return nearest.set_xy(start_x, start_y);
        }
        let t = ((point_x - start_x) * (end_x - start_x) + (point_y - start_y) * (end_y - start_y)) / length2;
        if t < 0.0 {
            return nearest.set_xy(start_x, start_y);
        }
        if t > 1.0 {
            return nearest.set_xy(end_x, end_y);
        }
        nearest.set_xy(start_x + t * (end_x - start_x), start_y + t * (end_y - start_y))
    }

    /// Whether the segment intersects the circle (given by center and squared radius).
    pub fn intersect_segment_circle(start: &Vec2, end: &Vec2, center: &Vec2, square_radius: f32) -> bool {
        let mut tmp = Vec3::new(end.x - start.x, end.y - start.y, 0.0);
        let tmp1 = Vec3::new(center.x - start.x, center.y - start.y, 0.0);
        let l = tmp.len();
        let u = tmp1.dot(tmp.nor());
        let tmp2 = if u <= 0.0 {
            Vec3::new(start.x, start.y, 0.0)
        } else if u >= l {
            Vec3::new(end.x, end.y, 0.0)
        } else {
            let tmp3 = *tmp.scl(u); // remember tmp is already normalized
            Vec3::new(tmp3.x + start.x, tmp3.y + start.y, 0.0)
        };
        let x = center.x - tmp2.x;
        let y = center.y - tmp2.y;
        x * x + y * y <= square_radius
    }

    /// Checks whether the segment and the circle intersect; returns the distance (or +infinity)
    /// and sets `displacement` to the separation direction.
    pub fn intersect_segment_circle_displace(start: &Vec2, end: &Vec2, point: &Vec2, radius: f32, displacement: &mut Vec2) -> f32 {
        let mut u = (point.x - start.x) * (end.x - start.x) + (point.y - start.y) * (end.y - start.y);
        let mut d = start.dst(end);
        u /= d * d;
        if !(0.0..=1.0).contains(&u) {
            return f32::INFINITY;
        }
        let mut tmp = Vec3::new(end.x, end.y, 0.0);
        tmp.sub_xyz(start.x, start.y, 0.0);
        let mut tmp2 = Vec3::new(start.x, start.y, 0.0);
        tmp2.add(tmp.scl(u));
        d = tmp2.dst_xyz(point.x, point.y, 0.0);
        if d < radius {
            displacement.set(point).sub_xy(tmp2.x, tmp2.y).nor();
            d
        } else {
            f32::INFINITY
        }
    }

    /// Intersection of two rays: the distance along the first ray, or +infinity if collinear.
    pub fn intersect_ray_ray(start1: &Vec2, direction1: &Vec2, start2: &Vec2, direction2: &Vec2) -> f32 {
        let difx = start2.x - start1.x;
        let dify = start2.y - start1.y;
        let d1xd2 = direction1.x * direction2.y - direction1.y * direction2.x;
        if d1xd2 == 0.0 {
            return f32::INFINITY; // collinear
        }
        let d2sx = direction2.x / d1xd2;
        let d2sy = direction2.y / d1xd2;
        difx * d2sy - dify * d2sx
    }

    /// Intersects two infinite lines (p1-p2, p3-p4).
    pub fn intersect_lines(p1: &Vec2, p2: &Vec2, p3: &Vec2, p4: &Vec2, intersection: Option<&mut Vec2>) -> bool {
        Self::intersect_lines_xy(p1.x, p1.y, p2.x, p2.y, p3.x, p3.y, p4.x, p4.y, intersection)
    }

    pub fn intersect_lines_xy(
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
        intersection: Option<&mut Vec2>,
    ) -> bool {
        let d = (y4 - y3) * (x2 - x1) - (x4 - x3) * (y2 - y1);
        if d == 0.0 {
            return false;
        }
        if let Some(intersection) = intersection {
            let ua = ((x4 - x3) * (y1 - y3) - (y4 - y3) * (x1 - x3)) / d;
            intersection.set_xy(x1 + (x2 - x1) * ua, y1 + (y2 - y1) * ua);
        }
        true
    }

    /// Whether the infinite line through p1-p2 intersects the polygon.
    pub fn intersect_line_polygon(p1: &Vec2, p2: &Vec2, polygon: &Polygon) -> bool {
        let vertices = polygon.get_transformed_vertices();
        let (x1, y1, x2, y2) = (p1.x, p1.y, p2.x, p2.y);
        let n = vertices.len();
        let mut x3 = vertices[n - 2];
        let mut y3 = vertices[n - 1];
        let mut i = 0;
        while i < n {
            let x4 = vertices[i];
            let y4 = vertices[i + 1];
            let d = (y4 - y3) * (x2 - x1) - (x4 - x3) * (y2 - y1);
            if d != 0.0 {
                let yd = y1 - y3;
                let xd = x1 - x3;
                let ua = ((x4 - x3) * yd - (y4 - y3) * xd) / d;
                if (0.0..=1.0).contains(&ua) {
                    return true;
                }
            }
            x3 = x4;
            y3 = y4;
            i += 2;
        }
        false
    }

    /// Sets `intersection` to the overlap of the two rectangles, if they overlap.
    pub fn intersect_rectangles(rect1: &Rect, rect2: &Rect, intersection: &mut Rect) -> bool {
        if rect1.overlaps(rect2) {
            intersection.x = mathf::java_fmax(rect1.x, rect2.x);
            intersection.width = mathf::java_fmin(rect1.x + rect1.width, rect2.x + rect2.width) - intersection.x;
            intersection.y = mathf::java_fmax(rect1.y, rect2.y);
            intersection.height = mathf::java_fmin(rect1.y + rect1.height, rect2.y + rect2.height) - intersection.y;
            return true;
        }
        false
    }

    pub fn intersect_segment_rectangle_fast(
        startx: f32,
        starty: f32,
        endx: f32,
        endy: f32,
        rect_x: f32,
        rect_y: f32,
        rect_w: f32,
        rect_h: f32,
    ) -> bool {
        let deltax = endx - startx;
        let deltay = endy - starty;
        let x = rect_x + rect_w / 2.0;
        let y = rect_y + rect_h / 2.0;
        let halfx = rect_w / 2.0;
        let halfy = rect_h / 2.0;
        let scale_x = 1.0 / deltax;
        let scale_y = 1.0 / deltay;
        let sign_x = Mathf::sign(scale_x) as f32;
        let sign_y = Mathf::sign(scale_y) as f32;
        let near_time_x = (x - sign_x * halfx - startx) * scale_x;
        let near_time_y = (y - sign_y * halfy - starty) * scale_y;
        let far_time_x = (x + sign_x * halfx - startx) * scale_x;
        let far_time_y = (y + sign_y * halfy - starty) * scale_y;
        near_time_x < far_time_y
            && near_time_y < far_time_x
            && mathf::java_fmax(near_time_x, near_time_y) < 1.0
            && mathf::java_fmin(far_time_x, far_time_y) > 0.0
    }

    /// `intersectSegmentRectangle(startX, startY, endX, endY, rectX, rectY, rectW, rectH)`
    pub fn intersect_segment_rectangle_xywh(
        start_x: f32,
        start_y: f32,
        end_x: f32,
        end_y: f32,
        rect_x: f32,
        rect_y: f32,
        rect_w: f32,
        rect_h: f32,
    ) -> bool {
        let rect_end_x = rect_x + rect_w;
        let rect_end_y = rect_y + rect_h;
        Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect_x, rect_y, rect_x, rect_end_y, None)
            || Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect_x, rect_y, rect_end_x, rect_y, None)
            || Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect_end_x, rect_y, rect_end_x, rect_end_y, None)
            || Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect_x, rect_end_y, rect_end_x, rect_end_y, None)
            || Rect::contains_point_static(rect_x, rect_y, rect_w, rect_h, start_x, start_y)
    }

    /// Whether the segment intersects (or starts inside) the rectangle.
    pub fn intersect_segment_rectangle(start_x: f32, start_y: f32, end_x: f32, end_y: f32, rect: &Rect) -> bool {
        let rect_end_x = rect.x + rect.width;
        let rect_end_y = rect.y + rect.height;
        if Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect.x, rect.y, rect.x, rect_end_y, None) {
            return true;
        }
        if Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect.x, rect.y, rect_end_x, rect.y, None) {
            return true;
        }
        if Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect_end_x, rect.y, rect_end_x, rect_end_y, None) {
            return true;
        }
        if Self::intersect_segments_xy(start_x, start_y, end_x, end_y, rect.x, rect_end_y, rect_end_x, rect_end_y, None) {
            return true;
        }
        rect.contains(start_x, start_y)
    }

    /// `intersectSegmentRectangle(Vec2 start, Vec2 end, Rect rect)`
    pub fn intersect_segment_rectangle_v(start: &Vec2, end: &Vec2, rect: &Rect) -> bool {
        Self::intersect_segment_rectangle(start.x, start.y, end.x, end.y, rect)
    }

    /// Whether the segment p1-p2 intersects an edge of the polygon.
    pub fn intersect_segment_polygon(p1: &Vec2, p2: &Vec2, polygon: &Polygon) -> bool {
        let vertices = polygon.get_transformed_vertices();
        let (x1, y1, x2, y2) = (p1.x, p1.y, p2.x, p2.y);
        let n = vertices.len();
        let mut x3 = vertices[n - 2];
        let mut y3 = vertices[n - 1];
        let mut i = 0;
        while i < n {
            let x4 = vertices[i];
            let y4 = vertices[i + 1];
            let d = (y4 - y3) * (x2 - x1) - (x4 - x3) * (y2 - y1);
            if d != 0.0 {
                let yd = y1 - y3;
                let xd = x1 - x3;
                let ua = ((x4 - x3) * yd - (y4 - y3) * xd) / d;
                if (0.0..=1.0).contains(&ua) {
                    let ub = ((x2 - x1) * yd - (y2 - y1) * xd) / d;
                    if (0.0..=1.0).contains(&ub) {
                        return true;
                    }
                }
            }
            x3 = x4;
            y3 = y4;
            i += 2;
        }
        false
    }

    /// Intersects the two segments p1-p2 and p3-p4.
    pub fn intersect_segments(p1: &Vec2, p2: &Vec2, p3: &Vec2, p4: &Vec2, intersection: Option<&mut Vec2>) -> bool {
        Self::intersect_segments_xy(p1.x, p1.y, p2.x, p2.y, p3.x, p3.y, p4.x, p4.y, intersection)
    }

    pub fn intersect_segments_xy(
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
        intersection: Option<&mut Vec2>,
    ) -> bool {
        let d = (y4 - y3) * (x2 - x1) - (x4 - x3) * (y2 - y1);
        if d == 0.0 {
            return false;
        }
        let yd = y1 - y3;
        let xd = x1 - x3;
        let ua = ((x4 - x3) * yd - (y4 - y3) * xd) / d;
        if !(0.0..=1.0).contains(&ua) {
            return false;
        }
        let ub = ((x2 - x1) * yd - (y2 - y1) * xd) / d;
        if !(0.0..=1.0).contains(&ub) {
            return false;
        }
        if let Some(intersection) = intersection {
            intersection.set_xy(x1 + (x2 - x1) * ua, y1 + (y2 - y1) * ua);
        }
        true
    }

    /// `static float det(a, b, c, d)` (package-private).
    pub fn det(a: f32, b: f32, c: f32, d: f32) -> f32 {
        a * d - b * c
    }

    /// `static double detd(a, b, c, d)` (package-private).
    pub fn detd(a: f64, b: f64, c: f64, d: f64) -> f64 {
        a * d - b * c
    }

    pub fn overlaps_rect(x1: f32, y1: f32, w1: f32, h1: f32, x2: f32, y2: f32, w2: f32, h2: f32) -> bool {
        x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
    }

    /// `overlaps(Circle c1, Circle c2)`
    pub fn overlaps_circles(c1: &Circle, c2: &Circle) -> bool {
        c1.overlaps(c2)
    }

    /// `overlaps(Rect r1, Rect r2)`
    pub fn overlaps_rects(r1: &Rect, r2: &Rect) -> bool {
        r1.overlaps(r2)
    }

    /// `overlaps(Circle c, Rect r)`
    pub fn overlaps(c: &Circle, r: &Rect) -> bool {
        let mut closest_x = c.x;
        let mut closest_y = c.y;
        if c.x < r.x {
            closest_x = r.x;
        } else if c.x > r.x + r.width {
            closest_x = r.x + r.width;
        }
        if c.y < r.y {
            closest_y = r.y;
        } else if c.y > r.y + r.height {
            closest_y = r.y + r.height;
        }
        closest_x -= c.x;
        closest_x *= closest_x;
        closest_y -= c.y;
        closest_y *= closest_y;
        closest_x + closest_y < c.radius * c.radius
    }

    /// `overlapConvexPolygons(Polygon p1, Polygon p2, MinimumTranslationVector mtv)`
    pub fn overlap_convex_polygons(p1: &Polygon, p2: &Polygon, mtv: Option<&mut MinimumTranslationVector>) -> bool {
        let v1 = p1.get_transformed_vertices();
        let v2 = p2.get_transformed_vertices();
        Self::overlap_convex_polygons_array(&v1, &v2, mtv)
    }

    /// `overlapConvexPolygons(float[] verts1, float[] verts2, MinimumTranslationVector mtv)`
    pub fn overlap_convex_polygons_array(verts1: &[f32], verts2: &[f32], mtv: Option<&mut MinimumTranslationVector>) -> bool {
        Self::overlap_convex_polygons_range(verts1, 0, verts1.len() as i32, verts2, 0, verts2.len() as i32, mtv)
    }

    /// Separating axis test of two convex polygons; fills `mtv` with the minimum translation
    /// vector when they overlap. (As in Java, edge wrap-around uses `% count`, ignoring the offset.)
    pub fn overlap_convex_polygons_range(
        verts1: &[f32],
        offset1: i32,
        count1: i32,
        verts2: &[f32],
        offset2: i32,
        count2: i32,
        mtv: Option<&mut MinimumTranslationVector>,
    ) -> bool {
        let mut overlap = f32::MAX;
        let mut smallest_axis_x = 0.0f32;
        let mut smallest_axis_y = 0.0f32;
        let end1 = offset1 + count1;
        let end2 = offset2 + count2;

        // Get polygon1 axes
        let mut i = offset1;
        while i < end1 {
            let x1 = verts1[i as usize];
            let y1 = verts1[(i + 1) as usize];
            let x2 = verts1[((i + 2) % count1) as usize];
            let y2 = verts1[((i + 3) % count1) as usize];
            let mut axis_x = y1 - y2;
            let mut axis_y = -(x1 - x2);
            let length = ((axis_x * axis_x + axis_y * axis_y) as f64).sqrt() as f32;
            axis_x /= length;
            axis_y /= length;

            // Project polygon1 onto this axis
            let mut min1 = axis_x * verts1[0] + axis_y * verts1[1];
            let mut max1 = min1;
            let mut j = offset1;
            while j < end1 {
                let p = axis_x * verts1[j as usize] + axis_y * verts1[(j + 1) as usize];
                if p < min1 {
                    min1 = p;
                } else if p > max1 {
                    max1 = p;
                }
                j += 2;
            }

            // Project polygon2 onto this axis
            let mut num_in_normal_dir = 0;
            let mut min2 = axis_x * verts2[0] + axis_y * verts2[1];
            let mut max2 = min2;
            let mut j = offset2;
            while j < end2 {
                // Counts the number of points that are within the projected area.
                num_in_normal_dir -= Self::point_line_side_xy(x1, y1, x2, y2, verts2[j as usize], verts2[(j + 1) as usize]);
                let p = axis_x * verts2[j as usize] + axis_y * verts2[(j + 1) as usize];
                if p < min2 {
                    min2 = p;
                } else if p > max2 {
                    max2 = p;
                }
                j += 2;
            }

            if !(min1 <= min2 && max1 >= min2 || min2 <= min1 && max2 >= min1) {
                return false;
            } else {
                let mut o = mathf::java_fmin(max1, max2) - mathf::java_fmax(min1, min2);
                if min1 < min2 && max1 > max2 || min2 < min1 && max2 > max1 {
                    let mins = (min1 - min2).abs();
                    let maxs = (max1 - max2).abs();
                    if mins < maxs {
                        o += mins;
                    } else {
                        o += maxs;
                    }
                }
                if o < overlap {
                    overlap = o;
                    // Adjusts the direction based on the number of points found
                    smallest_axis_x = if num_in_normal_dir >= 0 { axis_x } else { -axis_x };
                    smallest_axis_y = if num_in_normal_dir >= 0 { axis_y } else { -axis_y };
                }
            }
            i += 2;
        }

        // Get polygon2 axes
        let mut i = offset2;
        while i < end2 {
            let x1 = verts2[i as usize];
            let y1 = verts2[(i + 1) as usize];
            let x2 = verts2[((i + 2) % count2) as usize];
            let y2 = verts2[((i + 3) % count2) as usize];
            let mut axis_x = y1 - y2;
            let mut axis_y = -(x1 - x2);
            let length = ((axis_x * axis_x + axis_y * axis_y) as f64).sqrt() as f32;
            axis_x /= length;
            axis_y /= length;

            // Project polygon1 onto this axis
            let mut num_in_normal_dir = 0;
            let mut min1 = axis_x * verts1[0] + axis_y * verts1[1];
            let mut max1 = min1;
            let mut j = offset1;
            while j < end1 {
                let p = axis_x * verts1[j as usize] + axis_y * verts1[(j + 1) as usize];
                // Counts the number of points that are within the projected area.
                num_in_normal_dir -= Self::point_line_side_xy(x1, y1, x2, y2, verts1[j as usize], verts1[(j + 1) as usize]);
                if p < min1 {
                    min1 = p;
                } else if p > max1 {
                    max1 = p;
                }
                j += 2;
            }

            // Project polygon2 onto this axis
            let mut min2 = axis_x * verts2[0] + axis_y * verts2[1];
            let mut max2 = min2;
            let mut j = offset2;
            while j < end2 {
                let p = axis_x * verts2[j as usize] + axis_y * verts2[(j + 1) as usize];
                if p < min2 {
                    min2 = p;
                } else if p > max2 {
                    max2 = p;
                }
                j += 2;
            }

            if !(min1 <= min2 && max1 >= min2 || min2 <= min1 && max2 >= min1) {
                return false;
            } else {
                let mut o = mathf::java_fmin(max1, max2) - mathf::java_fmax(min1, min2);
                if min1 < min2 && max1 > max2 || min2 < min1 && max2 > max1 {
                    let mins = (min1 - min2).abs();
                    let maxs = (max1 - max2).abs();
                    if mins < maxs {
                        o += mins;
                    } else {
                        o += maxs;
                    }
                }
                if o < overlap {
                    overlap = o;
                    // Adjusts the direction based on the number of points found
                    smallest_axis_x = if num_in_normal_dir < 0 { axis_x } else { -axis_x };
                    smallest_axis_y = if num_in_normal_dir < 0 { axis_y } else { -axis_y };
                }
            }
            i += 2;
        }
        if let Some(mtv) = mtv {
            mtv.normal.set_xy(smallest_axis_x, smallest_axis_y);
            mtv.depth = overlap;
        }
        true
    }
}
