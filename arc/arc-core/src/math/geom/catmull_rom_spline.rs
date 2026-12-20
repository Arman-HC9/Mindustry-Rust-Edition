// port of: Arc-160.8/arc-core/src/arc/math/geom/CatmullRomSpline.java

//! Catmull-Rom spline through a list of control points. The Java `tmp` fields are scratch
//! vectors only; they are locals here (no observable state).

use super::path::Path;
use super::vector::Vector;
use crate::math::mathf::Mathf;

#[derive(Clone, Debug, Default)]
pub struct CatmullRomSpline<T: Vector> {
    pub control_points: Vec<T>,
    pub continuous: bool,
    pub span_count: i32,
}

impl<T: Vector> CatmullRomSpline<T> {
    pub fn new(control_points: Vec<T>, continuous: bool) -> Self {
        let mut s = CatmullRomSpline { control_points: Vec::new(), continuous: false, span_count: 0 };
        s.set(control_points, continuous);
        s
    }

    /// Calculates the catmullrom value for the given position (t), in [0, 1].
    pub fn calculate<'a>(out: &'a mut T, t: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = if continuous { points.len() as i32 } else { points.len() as i32 - 3 };
        let mut u = t * n as f32;
        let i = if t >= 1.0 { n - 1 } else { u as i32 };
        u -= i as f32;
        Self::calculate_span(out, i, u, points, continuous)
    }

    /// `calculate(out, int i, float u, points, continuous, tmp)`: value of span `i` at `u` in [0, 1].
    pub fn calculate_span<'a>(out: &'a mut T, i: i32, u: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = points.len() as i32;
        let u2 = u * u;
        let u3 = u2 * u;
        let p = |k: i32| &points[k as usize];
        out.set(p(i)).scl(1.5 * u3 - 2.5 * u2 + 1.0);
        let mut tmp = points[0].cpy();
        if continuous || i > 0 {
            out.add(tmp.set(p((n + i - 1) % n)).scl(-0.5 * u3 + u2 - 0.5 * u));
        }
        if continuous || i < (n - 1) {
            out.add(tmp.set(p((i + 1) % n)).scl(-1.5 * u3 + 2.0 * u2 + 0.5 * u));
        }
        if continuous || i < (n - 2) {
            out.add(tmp.set(p((i + 2) % n)).scl(0.5 * u3 - 0.5 * u2));
        }
        out
    }

    /// Calculates the derivative of the catmullrom spline for the given position (t), in [0, 1].
    pub fn derivative<'a>(out: &'a mut T, t: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = if continuous { points.len() as i32 } else { points.len() as i32 - 3 };
        let mut u = t * n as f32;
        let i = if t >= 1.0 { n - 1 } else { u as i32 };
        u -= i as f32;
        Self::derivative_span(out, i, u, points, continuous)
    }

    /// Derivative of span `i` at `u`:
    /// catmull'(u) = 0.5 *((-p0 + p2) + 2 * (2*p0 - 5*p1 + 4*p2 - p3) * u + 3 * (-p0 + 3*p1 - 3*p2 + p3) * u * u)
    pub fn derivative_span<'a>(out: &'a mut T, i: i32, u: f32, points: &[T], continuous: bool) -> &'a mut T {
        let n = points.len() as i32;
        let u2 = u * u;
        let p = |k: i32| &points[k as usize];
        out.set(p(i)).scl(-u * 5.0 + u2 * 4.5);
        let mut tmp = points[0].cpy();
        if continuous || i > 0 {
            out.add(tmp.set(p((n + i - 1) % n)).scl(-0.5 + u * 2.0 - u2 * 1.5));
        }
        if continuous || i < (n - 1) {
            out.add(tmp.set(p((i + 1) % n)).scl(0.5 + u * 4.0 - u2 * 4.5));
        }
        if continuous || i < (n - 2) {
            out.add(tmp.set(p((i + 2) % n)).scl(-u + u2 * 1.5));
        }
        out
    }

    pub fn set(&mut self, control_points: Vec<T>, continuous: bool) -> &mut Self {
        self.span_count = if continuous { control_points.len() as i32 } else { control_points.len() as i32 - 3 };
        self.control_points = control_points;
        self.continuous = continuous;
        self
    }

    /// `valueAt(T out, int span, float u)`
    pub fn value_at_span<'a>(&self, out: &'a mut T, span: i32, u: f32) -> &'a mut T {
        Self::calculate_span(out, if self.continuous { span } else { span + 1 }, u, &self.control_points, self.continuous)
    }

    /// `derivativeAt(T out, int span, float u)`
    pub fn derivative_at_span<'a>(&self, out: &'a mut T, span: i32, u: f32) -> &'a mut T {
        Self::derivative_span(out, if self.continuous { span } else { span + 1 }, u, &self.control_points, self.continuous)
    }

    /// The span closest to the specified value.
    pub fn nearest(&self, v: &T) -> i32 {
        self.nearest_range(v, 0, self.span_count)
    }

    /// `nearest(T in, int start, int count)`
    pub fn nearest_range(&self, v: &T, mut start: i32, count: i32) -> i32 {
        while start < 0 {
            start += self.span_count;
        }
        let mut result = start % self.span_count;
        let mut dst = v.dst2(&self.control_points[result as usize]);
        for i in 1..count {
            let idx = (start + i) % self.span_count;
            let d = v.dst2(&self.control_points[idx as usize]);
            if d < dst {
                dst = d;
                result = idx;
            }
        }
        result
    }

    /// `approximate(T in, int start, int count)`
    pub fn approximate_range(&self, v: &T, start: i32, count: i32) -> f32 {
        self.approximate_near(v, self.nearest_range(v, start, count))
    }

    /// `approximate(T in, int near)`
    pub fn approximate_near(&self, v: &T, near: i32) -> f32 {
        let mut n = near;
        let cp = &self.control_points;
        let nearest = &cp[n as usize];
        let previous = &cp[if n > 0 { n - 1 } else { self.span_count - 1 } as usize];
        let next = &cp[((n + 1) % self.span_count) as usize];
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

impl<T: Vector> Path<T> for CatmullRomSpline<T> {
    fn derivative_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T {
        let n = self.span_count;
        let mut u = t * n as f32;
        let i = if t >= 1.0 { n - 1 } else { u as i32 };
        u -= i as f32;
        self.derivative_at_span(out, i, u)
    }

    fn value_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T {
        let n = self.span_count;
        let mut u = t * n as f32;
        let i = if t >= 1.0 { n - 1 } else { u as i32 };
        u -= i as f32;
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
