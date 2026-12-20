// port of: Arc-160.8/arc-core/src/arc/struct/ComparableTimSort.java

//! TimSort on naturally ordered (`Comparable`) elements. See [`super::tim_sort`] for why the
//! Rust stable sort gives the same results.

#[derive(Default)]
pub struct ComparableTimSort;

impl ComparableTimSort {
    pub fn new() -> Self {
        ComparableTimSort
    }

    /// `static void sort(Object[] a)`
    pub fn sort<T: Ord>(a: &mut [T]) {
        a.sort();
    }

    /// `static void sort(Object[] a, int lo, int hi)`
    pub fn sort_range<T: Ord>(a: &mut [T], lo: usize, hi: usize) {
        if lo > hi {
            panic!("IllegalArgumentException: fromIndex({lo}) > toIndex({hi})");
        }
        a[lo..hi].sort();
    }

    /// `public void doSort(Object[] a, int lo, int hi)`
    pub fn do_sort<T: Ord>(&mut self, a: &mut [T], lo: usize, hi: usize) {
        Self::sort_range(a, lo, hi);
    }
}
