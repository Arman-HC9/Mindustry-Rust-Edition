// port of: Arc-160.8/arc-core/src/arc/struct/Sort.java

//! Provides methods to sort arrays of objects (TimSort, identical to `Arrays.sort`).

use super::comparable_tim_sort::ComparableTimSort;
use super::seq::Seq;
use super::tim_sort::TimSort;

pub struct Sort {
    tim_sort: TimSort,
    comparable_tim_sort: ComparableTimSort,
}

thread_local! {
    static INSTANCE: std::cell::RefCell<Sort> = std::cell::RefCell::new(Sort::new());
}

impl Sort {
    fn new() -> Self {
        Sort { tim_sort: TimSort::new(), comparable_tim_sort: ComparableTimSort::new() }
    }

    /// Returns a Sort instance for convenience (thread-local).
    pub fn instance<R>(f: impl FnOnce(&mut Sort) -> R) -> R {
        INSTANCE.with(|s| f(&mut s.borrow_mut()))
    }

    pub fn sort_seq<T: Ord>(&mut self, a: &mut Seq<T>) {
        let n = a.size() as usize;
        self.comparable_tim_sort.do_sort(&mut a.items, 0, n);
    }

    pub fn sort<T: Ord>(&mut self, a: &mut [T]) {
        let n = a.len();
        self.comparable_tim_sort.do_sort(a, 0, n);
    }

    pub fn sort_range<T: Ord>(&mut self, a: &mut [T], from_index: usize, to_index: usize) {
        self.comparable_tim_sort.do_sort(a, from_index, to_index);
    }

    pub fn sort_seq_by<T>(&mut self, a: &mut Seq<T>, c: impl Fn(&T, &T) -> i32) {
        let n = a.size() as usize;
        self.tim_sort.do_sort(&mut a.items, c, 0, n);
    }

    pub fn sort_by<T>(&mut self, a: &mut [T], c: impl Fn(&T, &T) -> i32) {
        let n = a.len();
        self.tim_sort.do_sort(a, c, 0, n);
    }

    pub fn sort_range_by<T>(&mut self, a: &mut [T], c: impl Fn(&T, &T) -> i32, from_index: usize, to_index: usize) {
        self.tim_sort.do_sort(a, c, from_index, to_index);
    }
}
