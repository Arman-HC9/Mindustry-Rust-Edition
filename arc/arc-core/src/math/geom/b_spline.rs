// port of: Arc-160.8/arc-core/src/arc/math/geom/BSpline.java

//! B-spline (only degree 3 is implemented, as in Java). The Java `tmp` fields are scratch
//! vectors only; they are locals here.

use super::path::Path;
use super::vector::Vector;
use crate::math::mathf::Mathf;
use crate::struct_::seq::Seq;

const D6: f32 = 1.0 / 6.0;

#[derive(Clone, Debug)]
pub struct BSpline<T: Vector + Clone> {
    pub control_points: Vec<T>,
    pub knots: Seq<T>,
    pub degree: i32,
    pub continuous: bool,
    pub span_count: i32,
}

fn span_of(t: f32, n: i32) -> (i32, f32) {
    let mut u = t * n as f32;
    let i = if t >= 1.0 { n - 1 } else { u as i32 };
    u -= i as f32;
    (i, u)
}

impl<T: Vector + Clone> BSpline<T> {
    pub fn new(control_points: Vec<T>, degree: i32, continuous: bool) -> Self {
        let mut s = BSpline { control_points: Vec::new(), knots: Seq::new(), degree: 0, continuous: false, span_count: 0 };
        s.set(control_points, degree, continuous);
        s
    }

    /// Calculates the cubic b-spline value for the given position (t), in [0, 1].
    pub fn cubic<'a>(out: &'a mut T, t: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = if continuous { points.len() as i32 } else { points.len() as i32 - 3 };
        let (i, u) = span_of(t, n);
        Self::cubic_span(out, i, u, points, continuous)
    }

    /// Note: as in Java, this computes the value (`cubic`), not the derivative.
    pub fn cubic_derivative<'a>(out: &'a mut T, t: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = if continuous { points.len() as i32 } else { points.len() as i32 - 3 };
        let (i, u) = span_of(t, n);
        Self::cubic_span(out, i, u, points, continuous)
    }

    /// `cubic(out, int i, float u, points, continuous, tmp)`
    pub fn cubic_span<'a>(out: &'a mut T, i: i32, u: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = points.len() as i32;
        let dt = 1.0 - u;
        let t2 = u * u;
        let t3 = t2 * u;
        let p = |k: i32| &points[k as usize];
        let mut tmp = points[0].cpy();
        out.set(p(i)).scl((3.0 * t3 - 6.0 * t2 + 4.0) * D6);
        if continuous || i > 0 {
            out.add(tmp.set(p((n + i - 1) % n)).scl(dt * dt * dt * D6));
        }
        if continuous || i < (n - 1) {
            out.add(tmp.set(p((i + 1) % n)).scl((-3.0 * t3 + 3.0 * t2 + 3.0 * u + 1.0) * D6));
        }
        if continuous || i < (n - 2) {
            out.add(tmp.set(p((i + 2) % n)).scl(t3 * D6));
        }
        out
    }

    /// `cubic_derivative(out, int i, float u, points, continuous, tmp)`
    pub fn cubic_derivative_span<'a>(out: &'a mut T, i: i32, u: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = points.len() as i32;
        let dt = 1.0 - u;
        let t2 = u * u;
        let p = |k: i32| &points[k as usize];
        let mut tmp = points[0].cpy();
        out.set(p(i)).scl(1.5 * t2 - 2.0 * u);
        if continuous || i > 0 {
            out.add(tmp.set(p((n + i - 1) % n)).scl(-0.5 * dt * dt));
        }
        if continuous || i < (n - 1) {
            out.add(tmp.set(p((i + 1) % n)).scl(-1.5 * t2 + u + 0.5));
        }
        if continuous || i < (n - 2) {
            out.add(tmp.set(p((i + 2) % n)).scl(0.5 * t2));
        }
        out
    }

    /// Calculates the n-degree b-spline value for the given position (t), in [0, 1].
    pub fn calculate<'a>(out: &'a mut T, t: f32, points: &[T], degree: i32, continuous: bool) -> &'a mut T {
        let n = if continuous { points.len() as i32 } else { points.len() as i32 - degree };
        let (i, u) = span_of(t, n);
        Self::calculate_span(out, i, u, points, degree, continuous)
    }

    pub fn derivative<'a>(out: &'a mut T, t: f32, points: &[T], degree: i32, continuous: bool) -> &'a mut T {
        let n = if continuous { points.len() as i32 } else { points.len() as i32 - degree };
        let (i, u) = span_of(t, n);
        Self::derivative_span(out, i, u, points, degree, continuous)
    }

    /// Only degree 3 is computed; other degrees leave `out` unchanged.
    pub fn calculate_span<'a>(out: &'a mut T, i: i32, u: f32, points: &[T], degree: i32, continuous: bool) -> &'a mut T {
        if degree == 3 {
            return Self::cubic_span(out, i, u, points, continuous);
        }
        out
    }

    pub fn derivative_span<'a>(out: &'a mut T, i: i32, u: f32, points: &[T], degree: i32, continuous: bool) -> &'a mut T {
        if degree == 3 {
            return Self::cubic_derivative_span(out, i, u, points, continuous);
        }
        out
    }

    pub fn set(&mut self, control_points: Vec<T>, degree: i32, continuous: bool) -> &mut Self {
        self.degree = degree;
        self.continuous = continuous;
        self.span_count = if continuous { control_points.len() as i32 } else { control_points.len() as i32 - degree };
        self.knots.clear();
        self.knots.ensure_capacity(self.span_count);
        for i in 0..self.span_count {
            let mut knot = control_points[0].cpy();
            let idx = if continuous { i } else { (i as f32 + 0.5 * degree as f32) as i32 };
            Self::calculate_span(&mut knot, idx, 0.0, &control_points, degree, continuous);
            self.knots.add(knot);
        }
        self.control_points = control_points;
        self
    }

    /// `valueAt(T out, int span, float u)`
    pub fn value_at_span<'a>(&self, out: &'a mut T, span: i32, u: f32) -> &'a mut T {
        let i = if self.continuous { span } else { span + (self.degree as f32 * 0.5) as i32 };
        Self::calculate_span(out, i, u, &self.control_points, self.degree, self.continuous)
    }

    /// `derivativeAt(T out, int span, float u)`
    pub fn derivative_at_span<'a>(&self, out: &'a mut T, span: i32, u: f32) -> &'a mut T {
        let i = if self.continuous { span } else { span + (self.degree as f32 * 0.5) as i32 };
        Self::derivative_span(out, i, u, &self.control_points, self.degree, self.continuous)
    }

    /// The span closest to the specified value (by knot).
    pub fn nearest(&self, v: &T) -> i32 {
        self.nearest_range(v, 0, self.span_count)
    }

    pub fn nearest_range(&self, v: &T, mut start: i32, count: i32) -> i32 {
        while start < 0 {
            start += self.span_count;
        }
        let mut result = start % self.span_count;
        let mut dst = v.dst2(self.knots.get(result));
        for i in 1..count {
            let idx = (start + i) % self.span_count;
            let d = v.dst2(self.knots.get(idx));
            if d < dst {
                dst = d;
                result = idx;
            }
        }
        result
    }

    pub fn approximate_range(&self, v: &T, start: i32, count: i32) -> f32 {
        self.approximate_near(v, self.nearest_range(v, start, count))
    }

    pub fn approximate_near(&self, v: &T, near: i32) -> f32 {
        let mut n = near;
        let nearest = self.knots.get(n);
        let previous = self.knots.get(if n > 0 { n - 1 } else { self.span_count - 1 });
        let next = self.knots.get((n + 1) % self.span_count);
        let dst_prev2 = v.dst2(previous);
        let dst_next2 = v.dst2(next);
        let (p1, p2, p3);
        if dst_next2 < dst_prev2 {
            p1 = nearest;
            p2 = next;
            p3 = v;
        } else {
            p1 = previous;
            p2 = nearest;
            p3 = v;
            n = if n > 0 { n - 1 } else { self.span_count - 1 };
        }
        let l1_sqr = p1.dst2(p2);
        let l2_sqr = p3.dst2(p2);
        let l3_sqr = p3.dst2(p1);
        let l1 = (l1_sqr as f64).sqrt() as f32;
        let s = (l2_sqr + l1_sqr - l3_sqr) / (2.0 * l1);
        let u = Mathf::clamp((l1 - s) / l1, 0.0, 1.0);
        (n as f32 + u) / self.span_count as f32
    }
}

impl<T: Vector + Clone> Path<T> for BSpline<T> {
    fn derivative_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T {
        let (i, u) = span_of(t, self.span_count);
        self.derivative_at_span(out, i, u)
    }

    fn value_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T {
        let (i, u) = span_of(t, self.span_count);
        self.value_at_span(out, i, u)
    }

    fn approximate(&self, v: &T) -> f32 {
        self.approximate_near(v, self.nearest(v))
    }

    fn locate(&self, v: &T) -> f32 {
        self.approximate(v)
    }

    fn approx_length(&self, samples: i32) -> f32 {
        let mut temp_length = 0.0f32;
        let mut tmp2 = self.control_points[0].cpy();
        let mut tmp3 = self.control_points[0].cpy();
        for i in 0..samples {
            tmp2.set(&tmp3);
            self.value_at(&mut tmp3, i as f32 / (samples as f32 - 1.0));
            if i > 0 {
                temp_length += tmp2.dst(&tmp3);
            }
        }
        temp_length
    }
}
