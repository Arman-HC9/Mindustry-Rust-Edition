// port of: Arc-160.8/arc-core/src/arc/struct/DelayedRemovalSeq.java

//! A `Seq` in which removals are queued during iteration and normally occur in `end()`:
//! between `begin()` and `end()`, `remove`/`remove_range`/`clear` are delayed, and
//! `set`/`insert`/`swap`/`pop`/`sort`/`reverse`/`shuffle`/`truncate`/`set_size` panic.
//! Other `Seq` methods are reached through `Deref`/`DerefMut`.

use super::int_seq::IntSeq;
use super::seq::Seq;

pub struct DelayedRemovalSeq<T> {
    seq: Seq<T>,
    iterating: i32,
    remove: IntSeq,
    clear: i32,
}

impl<T> std::ops::Deref for DelayedRemovalSeq<T> {
    type Target = Seq<T>;
    fn deref(&self) -> &Seq<T> {
        &self.seq
    }
}

impl<T> std::ops::DerefMut for DelayedRemovalSeq<T> {
    fn deref_mut(&mut self) -> &mut Seq<T> {
        &mut self.seq
    }
}

impl<T: Clone> Default for DelayedRemovalSeq<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> DelayedRemovalSeq<T> {
    pub fn new() -> Self {
        Self::from_seq(Seq::new())
    }

    /// `DelayedRemovalSeq(Seq array)` and the other Seq constructors.
    pub fn from_seq(seq: Seq<T>) -> Self {
        DelayedRemovalSeq { seq, iterating: 0, remove: IntSeq::with_capacity(0), clear: 0 }
    }

    pub fn with(array: impl IntoIterator<Item = T>) -> Self {
        Self::from_seq(Seq::with(array))
    }

    fn check_not_iterating(&self) {
        if self.iterating > 0 {
            panic!("IllegalStateException: Invalid between begin/end.");
        }
    }

    pub fn begin(&mut self) {
        self.iterating += 1;
    }

    pub fn end(&mut self) {
        if self.iterating == 0 {
            panic!("IllegalStateException: begin must be called before end.");
        }
        self.iterating -= 1;
        if self.iterating == 0 {
            if self.clear > 0 && self.clear == self.seq.size() {
                self.remove.clear();
                self.seq.clear();
            } else {
                for _ in 0..self.remove.size {
                    let index = self.remove.pop();
                    if index >= self.clear {
                        self.seq.remove(index);
                    }
                }
                for i in (0..self.clear).rev() {
                    self.seq.remove(i);
                }
            }
            self.clear = 0;
        }
    }

    fn remove_intern(&mut self, index: i32) {
        if index < self.clear {
            return;
        }
        for i in 0..self.remove.size {
            let remove_index = self.remove.get(i);
            if index == remove_index {
                return;
            }
            if index < remove_index {
                self.remove.insert(i, index);
                return;
            }
        }
        self.remove.add(index);
    }

    /// `remove(T value, boolean identity)`
    pub fn remove_value(&mut self, value: &T) -> bool
    where
        T: PartialEq,
    {
        if self.iterating > 0 {
            let index = self.seq.index_of(value);
            if index == -1 {
                return false;
            }
            self.remove_intern(index);
            return true;
        }
        self.seq.remove_value(value)
    }

    /// `remove(int index)`: delayed while iterating (returns the value, still in place).
    pub fn remove(&mut self, index: i32) -> T {
        if self.iterating > 0 {
            self.remove_intern(index);
            return self.seq.get(index).clone();
        }
        self.seq.remove(index)
    }

    pub fn remove_range(&mut self, start: i32, end: i32) {
        if self.iterating > 0 {
            let mut i = end;
            while i >= start {
                self.remove_intern(i);
                i -= 1;
            }
        } else {
            self.seq.remove_range(start, end);
        }
    }

    pub fn clear(&mut self) -> &mut Self {
        if self.iterating > 0 {
            self.clear = self.seq.size();
            return self;
        }
        self.seq.clear();
        self
    }

    pub fn set(&mut self, index: i32, value: T) {
        self.check_not_iterating();
        self.seq.set(index, value);
    }

    pub fn insert(&mut self, index: i32, value: T) {
        self.check_not_iterating();
        self.seq.insert(index, value);
    }

    pub fn swap(&mut self, first: i32, second: i32) {
        self.check_not_iterating();
        self.seq.swap(first, second);
    }

    pub fn pop(&mut self) -> T {
        self.check_not_iterating();
        self.seq.pop()
    }

    pub fn sort(&mut self) -> &mut Self
    where
        T: Ord,
    {
        self.check_not_iterating();
        self.seq.sort();
        self
    }

    pub fn sort_by(&mut self, comparator: impl Fn(&T, &T) -> i32) -> &mut Self {
        self.check_not_iterating();
        self.seq.sort_by(comparator);
        self
    }

    pub fn reverse(&mut self) -> &mut Self {
        self.check_not_iterating();
        self.seq.reverse();
        self
    }

    pub fn shuffle(&mut self) -> &mut Self {
        self.check_not_iterating();
        self.seq.shuffle();
        self
    }

    pub fn truncate(&mut self, new_size: i32) {
        self.check_not_iterating();
        self.seq.truncate(new_size);
    }

    pub fn set_size(&mut self, new_size: i32, fill: impl FnMut() -> T) -> &mut [T] {
        self.check_not_iterating();
        self.seq.set_size(new_size, fill)
    }
}
