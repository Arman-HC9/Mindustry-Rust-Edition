// port of: Arc-160.8/arc-core/src/arc/struct/ShortSeq.java

//! A resizable, ordered or unordered short array. Layout and API: see `rt::prim_seq`.

use crate::{prim_seq_common, prim_seq_search};

prim_seq_common!(ShortSeq, i16, 0, |v| v as i32);
prim_seq_search!(ShortSeq, i16);

impl ShortSeq {
    /// `add(int value)`: casts the specified value to short and adds it.
    pub fn add_int(&mut self, value: i32) {
        self.add(value as i16);
    }

    pub fn sort(&mut self) {
        self.as_mut_slice().sort();
    }
}
