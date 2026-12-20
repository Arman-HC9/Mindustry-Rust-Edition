// port of: Arc-160.8/arc-core/src/arc/math/geom/Path.java

/// Interface that specifies a path of type T within the window 0.0<=t<=1.0.
pub trait Path<T> {
    fn derivative_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T;

    /// Sets `out` to the value at the specified time on the path.
    fn value_at<'a>(&self, out: &'a mut T, t: f32) -> &'a mut T;

    /// The approximated value (between 0 and 1) on the path which is closest to the specified value.
    /// Note that the implementation of this method might be optimized for speed against precision.
    fn approximate(&self, v: &T) -> f32;

    /// The precise location (between 0 and 1) on the path which is closest to the specified value.
    fn locate(&self, v: &T) -> f32;

    fn approx_length(&self, samples: i32) -> f32;
}
