// port of: Arc-160.8/arc-core/src/arc/struct/IntSeq.java

//! A resizable, ordered or unordered int array. Avoids the boxing that occurs with `Seq<Integer>`.
//! If unordered, this class avoids a memory copy when removing elements (the last element is moved
//! to the removed element's position). Layout and API: see `rt::prim_seq`.

use crate::math::rand::Rand;
use crate::{prim_seq_common, prim_seq_search};

prim_seq_common!(IntSeq, i32, 0, |v| v);
prim_seq_search!(IntSeq, i32);

impl IntSeq {
    /// `range(int min, int max)`: [min, max).
    pub fn range(min: i32, max: i32) -> IntSeq {
        let mut out = IntSeq::new();
        for i in min..max {
            out.add(i);
        }
        out
    }

    /// The most common value (Java implementation, including its inner loop starting at 1).
    pub fn mode(&self) -> i32 {
        let mut count = 1;
        let mut popular = if self.size == 0 { 0 } else { self.items[0] };
        for i in 0..(self.size - 1).max(0) {
            let temp = self.items[i as usize];
            let mut temp_count = 0;
            for j in 1..self.size {
                if temp == self.items[j as usize] {
                    temp_count += 1;
                }
            }
            if temp_count > count {
                popular = temp;
                count = temp_count;
            }
        }
        popular
    }

    /// `each(Intc iterator)`
    pub fn each(&self, mut iterator: impl FnMut(i32)) {
        for i in 0..self.size as usize {
            iterator(self.items[i]);
        }
    }

    pub fn count(&self, value: i32) -> i32 {
        self.as_slice().iter().filter(|&&v| v == value).count() as i32
    }

    pub fn sum(&self) -> i32 {
        let mut sum = 0i32;
        for &v in self.as_slice() {
            sum = sum.wrapping_add(v);
        }
        sum
    }

    /// `chunked(int chunkSize, Cons<int[]> iterator)`
    pub fn chunked(&self, chunk_size: i32, mut iterator: impl FnMut(&[i32])) {
        let mut i = 0;
        while i < self.size {
            iterator(&self.items[i as usize..std::cmp::min(i + chunk_size, self.size) as usize]);
            i += chunk_size;
        }
    }

    pub fn add_unique(&mut self, value: i32) -> bool {
        if !self.contains(value) {
            self.add(value);
            return true;
        }
        false
    }

    pub fn sort(&mut self) {
        self.as_mut_slice().sort();
    }

    /// `shuffle(Rand rand)`
    pub fn shuffle_with(&mut self, rand: &mut Rand) {
        let mut i = self.size - 1;
        while i >= 0 {
            let ii = rand.next_int_n(i + 1);
            self.items.swap(i as usize, ii as usize);
            i -= 1;
        }
    }
}
