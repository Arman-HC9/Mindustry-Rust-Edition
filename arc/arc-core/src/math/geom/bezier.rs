// port of: Arc-160.8/arc-core/src/arc/math/geom/Bezier.java

//! Implementation of the Bezier curve (first, second and third degree). The Java `tmp` fields are
//! scratch vectors only; they are locals here.

use super::path::Path;
use super::vector::Vector;
use crate::math::mathf::Mathf;
use crate::struct_::seq::Seq;

#[derive(Clone, Debug)]
pub struct Bezier<T: Vector + Clone> {
    pub points: Seq<T>,
}

impl<T: Vector + Clone> Default for Bezier<T> {
    fn default() -> Self {
        Bezier { points: Seq::new() }
    }
}

impl<T: Vector + Clone> Bezier<T> {
    /// `Bezier(T... points)`
    pub fn new(points: &[T]) -> Self {
        let mut b = Self::default();
        b.set(points);
        b
    }

    /// Simple linear interpolation.
    pub fn linear<'a>(out: &'a mut T, t: f32, p0: &T, p1: &T) -> &'a mut T {
        let mut tmp = p1.cpy();
        out.set(p0).scl(1.0 - t).add(tmp.scl(t))
    }

    /// Simple linear interpolation derivative.
    pub fn linear_derivative<'a>(out: &'a mut T, _t: f32, p0: &T, p1: &T) -> &'a mut T {
        out.set(p1).sub(p0)
    }

    /// Quadratic Bezier curve.
    pub fn quadratic<'a>(out: &'a mut T, t: f32, p0: &T, p1: &T, p2: &T) -> &'a mut T {
        let dt = 1.0 - t;
        let mut tmp = p1.cpy();
        out.set(p0).scl(dt * dt).add(tmp.set(p1).scl(2.0 * dt * t)).add(tmp.set(p2).scl(t * t))
    }

    /// Quadratic Bezier curve derivative.
    pub fn quadratic_derivative<'a>(out: &'a mut T, t: f32, p0: &T, p1: &T, p2: &T) -> &'a mut T {
        let mut tmp = p1.cpy();
        out.set(p1).sub(p0).scl(2.0).scl(1.0 - t).add(tmp.set(p2).sub(p1).scl(t).scl(2.0))
    }

    /// Cubic Bezier curve.
    pub fn cubic<'a>(out: &'a mut T, t: f32, p0: &T, p1: &T, p2: &T, p3: &T) -> &'a mut T {
        let dt = 1.0 - t;
        let dt2 = dt * dt;
        let t2 = t * t;
        let mut tmp = p1.cpy();
        out.set(p0)
            .scl(dt2 * dt)
            .add(tmp.set(p1).scl(3.0 * dt2 * t))
            .add(tmp.set(p2).scl(3.0 * dt * t2))
            .add(tmp.set(p3).scl(t2 * t))
    }

    /// Cubic Bezier curve derivative.
    pub fn cubic_derivative<'a>(out: &'a mut T, t: f32, p0: &T, p1: &T, p2: &T, p3: &T) -> &'a mut T {
        let dt = 1.0 - t;
        let dt2 = dt * dt;
        let t2 = t * t;
        let mut tmp = p1.cpy();
        out.set(p1)
            .sub(p0)
            .scl(dt2 * 3.0)
            .add(tmp.set(p2).sub(p1).scl(dt * t * 6.0))
            .add(tmp.set(p3).sub(p2).scl(t2 * 3.0))
    }

    /// `set(T... points)`
    pub fn set(&mut self, points: &[T]) -> &mut Self {
        self.set_range(points, 0, points.len() as i32)
    }

    /// `set(T[] points, int offset, int length)`: panics unless 2 to 4 points.
    pub fn set_range(&mut self, points: &[T], offset: i32, length: i32) -> &mut Self {
        if !(2..=4).contains(&length) {
            panic!("ArcRuntimeException: Only first, second and third degree Bezier curves are supported.");
        }
        self.points.clear();
        for p in &points[offset as usize..(offset + length) as usize] {
            self.points.add(p.clone());
        }
        self
    }

    /// `set(T p1, T p2, T p3)`
    pub fn set3(&mut self, p1: T, p2: T, p3: T) -> &mut Self {
        self.points.clear();
        self.points.add(p1);
        self.points.add(p2);
        self.points.add(p3);
        self
    }

    /// `set(Seq<T> points)`
    pub fn set_seq(&mut self, points: &Seq<T>) -> &mut Self {
        self.set_range(&points.items[..points.size() as usize], 0, points.size())
    }

    /// `set(Seq<T> points, int offset, int length)`
    pub fn set_seq_range(&mut self, points: &Seq<T>, offset: i32, length: i32) -> &mut Self {
        self.set_range(&points.items[..points.size() as usize], offset, length)
    }
}

impl<T: Vector + Clone> Path<T> for Bezier<T> {
    fn value_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T {
        let p = |i| self.points.get(i);
        match self.points.size() {
            2 => {
                Self::linear(out, t, p(0), p(1));
            }
            3 => {
                Self::quadratic(out, t, p(0), p(1), p(2));
            }
            4 => {
                Self::cubic(out, t, p(0), p(1), p(2), p(3));
            }
            _ => {}
        }
        out
    }

    fn derivative_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T {
        let p = |i| self.points.get(i);
        match self.points.size() {
            2 => {
                Self::linear_derivative(out, t, p(0), p(1));
            }
            3 => {
                Self::quadratic_derivative(out, t, p(0), p(1), p(2));
            }
            4 => {
                Self::cubic_derivative(out, t, p(0), p(1), p(2), p(3));
            }
            _ => {}
        }
        out
    }

    fn approximate(&self, v: &T) -> f32 {
        let p1 = self.points.get(0);
        let p2 = self.points.get(self.points.size() - 1);
        let l1_sqr = p1.dst2(p2);
        let l2_sqr = v.dst2(p2);
        let l3_sqr = v.dst2(p1);
        let l1 = (l1_sqr as f64).sqrt() as f32;
        let s = (l2_sqr + l1_sqr - l3_sqr) / (2.0 * l1);
        Mathf::clamp((l1 - s) / l1, 0.0, 1.0)
    }

    fn locate(&self, v: &T) -> f32 {
        self.approximate(v)
    }

    fn approx_length(&self, samples: i32) -> f32 {
        let mut temp_length = 0.0f32;
        let mut tmp2 = self.points.get(0).cpy();
        let mut tmp3 = self.points.get(0).cpy();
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
