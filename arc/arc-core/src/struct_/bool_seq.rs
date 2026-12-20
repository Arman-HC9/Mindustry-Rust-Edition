// port of: Arc-160.8/arc-core/src/arc/struct/BoolSeq.java

//! A resizable, ordered or unordered boolean array. Layout and API: see `rt::prim_seq`.
//! (No search, incr/mul or sort methods in the Java class.)

use crate::prim_seq_common;
use crate::rt::java::bool_hash;

prim_seq_common!(BoolSeq, bool, false, bool_hash);

impl BoolSeq {
    /// Removes from this array the first instance of each element in the specified array.
    pub fn remove_all(&mut self, array: &BoolSeq) -> bool {
        let mut size = self.size;
        let start_size = size;
        for i in 0..array.size {
            let item = array.get(i);
            for ii in 0..size {
                if item == self.items[ii as usize] {
                    self.remove_index(ii);
                    size -= 1;
                    break;
                }
            }
        }
        size != start_size
    }
}
