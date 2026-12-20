// port of: Arc-160.8/arc-core/src/arc/struct/LongSeq.java

//! A resizable, ordered or unordered long array. Layout and API: see `rt::prim_seq`.

use crate::rt::java::long_hash;
use crate::{prim_seq_common, prim_seq_search};

prim_seq_common!(LongSeq, i64, 0, long_hash);
prim_seq_search!(LongSeq, i64);

impl LongSeq {
    pub fn sort(&mut self) {
        self.as_mut_slice().sort();
    }
}
