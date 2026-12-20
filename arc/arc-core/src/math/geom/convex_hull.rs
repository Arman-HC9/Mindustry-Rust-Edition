// port of: Arc-160.8/arc-core/src/arc/math/geom/ConvexHull.java

//! Computes the convex hull of a set of points using the monotone chain convex hull algorithm
//! (aka Andrew's algorithm). The points are sorted with the same hand-written quicksort as Java,
//! so the output (including index order) is identical.

use crate::struct_::float_seq::FloatSeq;
use crate::struct_::int_seq::IntSeq;
use crate::struct_::short_seq::ShortSeq;

pub struct ConvexHull {
    quicksort_stack: IntSeq,
    hull: FloatSeq,
    indices: IntSeq,
    original_indices: ShortSeq,
    sorted_points: Vec<f32>,
}

impl Default for ConvexHull {
    fn default() -> Self {
        Self::new()
    }
}

impl ConvexHull {
    pub fn new() -> Self {
        ConvexHull {
            quicksort_stack: IntSeq::new(),
            hull: FloatSeq::new(),
            indices: IntSeq::new(),
            original_indices: ShortSeq::with_ordered_capacity(false, 0),
            sorted_points: Vec::new(),
        }
    }

    /// `computePolygon(FloatSeq points, boolean sorted)`
    pub fn compute_polygon_seq(&mut self, points: &FloatSeq, sorted: bool) -> &FloatSeq {
        self.compute_polygon(&points.items, 0, points.size, sorted)
    }

    /// `computePolygon(float[] polygon, boolean sorted)`
    pub fn compute_polygon_array(&mut self, polygon: &[f32], sorted: bool) -> &FloatSeq {
        self.compute_polygon(polygon, 0, polygon.len() as i32, sorted)
    }

    /// Returns a list of points on the convex hull in counter-clockwise order. The last point is
    /// the same as the first one. The returned list is reused by the next call.
    pub fn compute_polygon(&mut self, points: &[f32], offset: i32, count: i32, sorted: bool) -> &FloatSeq {
        let mut sorted_buf = std::mem::take(&mut self.sorted_points);
        let (pts, offset): (&[f32], i32) = if !sorted {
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
        self.hull.clear();
        let mut i = offset;
        while i < end {
            let x = pts[i as usize];
            let y = pts[i as usize + 1];
            while self.hull.size >= 4 && self.ccw(x, y) <= 0.0 {
                self.hull.size -= 2;
            }
            self.hull.add(x);
            self.hull.add(y);
            i += 2;
        }
        let mut i = end - 4;
        let t = self.hull.size + 2;
        while i >= offset {
            let x = pts[i as usize];
            let y = pts[i as usize + 1];
            while self.hull.size >= t && self.ccw(x, y) <= 0.0 {
                self.hull.size -= 2;
            }
            self.hull.add(x);
            self.hull.add(y);
            i -= 2;
        }
        self.sorted_points = sorted_buf;
        &self.hull
    }

    /// `computeIndices(FloatSeq points, boolean sorted, boolean yDown)`
    pub fn compute_indices_seq(&mut self, points: &FloatSeq, sorted: bool, y_down: bool) -> &IntSeq {
        self.compute_indices(&points.items, 0, points.size, sorted, y_down)
    }

    /// `computeIndices(float[] polygon, boolean sorted, boolean yDown)`
    pub fn compute_indices_array(&mut self, polygon: &[f32], sorted: bool, y_down: bool) -> &IntSeq {
        self.compute_indices(polygon, 0, polygon.len() as i32, sorted, y_down)
    }

    /// Computes a hull the same as `compute_polygon` but returns indices of the specified points.
    pub fn compute_indices(&mut self, points: &[f32], offset: i32, count: i32, sorted: bool, y_down: bool) -> &IntSeq {
        let mut sorted_buf = std::mem::take(&mut self.sorted_points);
        let (pts, offset): (&[f32], i32) = if !sorted {
            if sorted_buf.len() < count as usize {
                sorted_buf = vec![0.0; count as usize];
            }
            sorted_buf[..count as usize].copy_from_slice(&points[offset as usize..(offset + count) as usize]);
            self.sort_with_indices(&mut sorted_buf, count, y_down);
            (&sorted_buf, 0)
        } else {
            (points, offset)
        };
        let end = offset + count;
        self.indices.clear();
        self.hull.clear();
        let mut i = offset;
        let mut index = i / 2;
        while i < end {
            let x = pts[i as usize];
            let y = pts[i as usize + 1];
            while self.hull.size >= 4 && self.ccw(x, y) <= 0.0 {
                self.hull.size -= 2;
                self.indices.size -= 1;
            }
            self.hull.add(x);
            self.hull.add(y);
            self.indices.add(index);
            i += 2;
            index += 1;
        }
        let mut i = end - 4;
        let mut index = i / 2;
        let t = self.hull.size + 2;
        while i >= offset {
            let x = pts[i as usize];
            let y = pts[i as usize + 1];
            while self.hull.size >= t && self.ccw(x, y) <= 0.0 {
                self.hull.size -= 2;
                self.indices.size -= 1;
            }
            self.hull.add(x);
            self.hull.add(y);
            self.indices.add(index);
            i -= 2;
            index -= 1;
        }
        if !sorted {
            for i in 0..self.indices.size as usize {
                self.indices.items[i] = self.original_indices.items[self.indices.items[i] as usize] as i32;
            }
        }
        self.sorted_points = sorted_buf;
        &self.indices
    }

    /// Returns > 0 if the points are a counterclockwise turn, < 0 if clockwise, and 0 if colinear.
    fn ccw(&self, p3x: f32, p3y: f32) -> f32 {
        let hull = &self.hull;
        let size = hull.size;
        let p1x = hull.get(size - 4);
        let p1y = hull.get(size - 3);
        let p2x = hull.get(size - 2);
        let p2y = hull.peek();
        (p2x - p1x) * (p3y - p1y) - (p2y - p1y) * (p3x - p1x)
    }

    /// Sorts x,y pairs of values by the x value, then the y value.
    fn sort(&mut self, values: &mut [f32], count: i32) {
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
            let i = Self::quicksort_partition(values, lower, upper);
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

    fn quicksort_partition(values: &mut [f32], lower: i32, upper: i32) -> i32 {
        let x = values[lower as usize];
        let y = values[lower as usize + 1];
        let mut up = upper;
        let mut down = lower;
        while down < up {
            while down < up && values[down as usize] <= x {
                down += 2;
            }
            while values[up as usize] > x || (values[up as usize] == x && values[up as usize + 1] < y) {
                up -= 2;
            }
            if down < up {
                values.swap(down as usize, up as usize);
                values.swap(down as usize + 1, up as usize + 1);
            }
        }
        values[lower as usize] = values[up as usize];
        values[up as usize] = x;
        values[lower as usize + 1] = values[up as usize + 1];
        values[up as usize + 1] = y;
        up
    }

    /// Sorts x,y pairs of values by the x value, then the y value and stores unsorted original indices.
    fn sort_with_indices(&mut self, values: &mut [f32], count: i32, y_down: bool) {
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
            let i = Self::quicksort_partition_with_indices(values, lower, upper, y_down, &mut self.original_indices.items);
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

    fn quicksort_partition_with_indices(values: &mut [f32], lower: i32, upper: i32, y_down: bool, original_indices: &mut [i16]) -> i32 {
        let x = values[lower as usize];
        let y = values[lower as usize + 1];
        let mut up = upper;
        let mut down = lower;
        while down < up {
            while down < up && values[down as usize] <= x {
                down += 2;
            }
            if y_down {
                while values[up as usize] > x || (values[up as usize] == x && values[up as usize + 1] < y) {
                    up -= 2;
                }
            } else {
                while values[up as usize] > x || (values[up as usize] == x && values[up as usize + 1] > y) {
                    up -= 2;
                }
            }
            if down < up {
                values.swap(down as usize, up as usize);
                values.swap(down as usize + 1, up as usize + 1);
                original_indices.swap((down / 2) as usize, (up / 2) as usize);
            }
        }
        values[lower as usize] = values[up as usize];
        values[up as usize] = x;
        values[lower as usize + 1] = values[up as usize + 1];
        values[up as usize + 1] = y;
        original_indices.swap((lower / 2) as usize, (up / 2) as usize);
        up
    }
}
