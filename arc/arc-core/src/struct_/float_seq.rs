// port of: Arc-160.8/arc-core/src/arc/struct/FloatSeq.java

//! A resizable, ordered or unordered float array. Layout and API: see `rt::prim_seq`.

use super::seq::Seq;
use crate::math::geom::vec2::Vec2;
use crate::rt::java::{float_compare, float_to_int_bits, ord};
use crate::{prim_seq_common, prim_seq_search};

prim_seq_common!(FloatSeq, f32, 0.0, float_to_int_bits);
prim_seq_search!(FloatSeq, f32);

impl FloatSeq {
    /// Converts this float array to a Vec2 array, with pairs used for coordinates.
    pub fn to_vec2_array(&self) -> Seq<Vec2> {
        let mut out = Seq::with_capacity(self.size / 2);
        let mut i = 0;
        while i < self.size {
            out.add(Vec2::new(self.items[i as usize], self.items[(i + 1) as usize]));
            i += 2;
        }
        out
    }

    pub fn sum(&self) -> f32 {
        let mut s = 0f32;
        for &v in self.as_slice() {
            s += v;
        }
        s
    }

    /// `Arrays.sort(float[])`: total order of `Float.compare`.
    pub fn sort(&mut self) {
        self.as_mut_slice().sort_by(|a, b| ord(float_compare(*a, *b)));
    }
}
