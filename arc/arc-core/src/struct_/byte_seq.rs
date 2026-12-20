// port of: Arc-160.8/arc-core/src/arc/struct/ByteSeq.java

//! A resizable, ordered or unordered byte array. Layout and API: see `rt::prim_seq`.

use crate::{prim_seq_common, prim_seq_search};

prim_seq_common!(ByteSeq, i8, 0, |v| v as i32);
prim_seq_search!(ByteSeq, i8);

impl ByteSeq {
    pub fn sort(&mut self) {
        self.as_mut_slice().sort();
    }
}
