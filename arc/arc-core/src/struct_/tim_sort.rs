// port of: Arc-160.8/arc-core/src/arc/struct/TimSort.java

//! Stable, adaptive merge sort with a comparator (the JDK TimSort algorithm).
//!
//! Rust's slice `sort_by` is also a stable sort. For any consistent comparator, a stable sort has
//! exactly one possible result, so this gives the same output as the Java TimSort. (The Java version
//! may throw "Comparison method violates its general contract!" for inconsistent comparators; here
//! the order is then unspecified but the call never fails.)

use crate::rt::java::ord;

#[derive(Default)]
pub struct TimSort;

impl TimSort {
    pub fn new() -> Self {
        TimSort
    }

    /// `static <T> void sort(T[] a, Comparator c)`
    pub fn sort<T>(a: &mut [T], c: impl Fn(&T, &T) -> i32) {
        a.sort_by(|x, y| ord(c(x, y)));
    }

    /// `static <T> void sort(T[] a, int lo, int hi, Comparator c)`
    pub fn sort_range<T>(a: &mut [T], lo: usize, hi: usize, c: impl Fn(&T, &T) -> i32) {
        Self::range_check(a.len(), lo, hi);
        a[lo..hi].sort_by(|x, y| ord(c(x, y)));
    }

    /// `public void doSort(Object[] a, Comparator c, int lo, int hi)`
    pub fn do_sort<T>(&mut self, a: &mut [T], c: impl Fn(&T, &T) -> i32, lo: usize, hi: usize) {
        Self::sort_range(a, lo, hi, c);
    }

    fn range_check(array_len: usize, from_index: usize, to_index: usize) {
        if from_index > to_index {
            panic!("IllegalArgumentException: fromIndex({from_index}) > toIndex({to_index})");
        }
        if to_index > array_len {
            panic!("ArrayIndexOutOfBoundsException: {to_index}");
        }
    }
}
