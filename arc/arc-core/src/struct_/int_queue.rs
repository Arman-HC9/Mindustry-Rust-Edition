// port of: Arc-160.8/arc-core/src/arc/struct/IntQueue.java

//! A resizable, ordered array of ints with efficient add and remove at the beginning and end
//! (ring buffer, same index arithmetic as Java). Freed slots keep their old value, as in Java.

use std::fmt;

use crate::rt::ring::Ring;

#[derive(Clone, Debug)]
pub struct IntQueue {
    pub(crate) ring: Ring<i32>,
}

impl Default for IntQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl IntQueue {
    /// Creates a new queue which can hold 16 values without needing to resize the backing array.
    pub fn new() -> Self {
        Self::with_capacity(16)
    }

    pub fn with_capacity(initial_size: i32) -> Self {
        IntQueue { ring: Ring::new(initial_size, 0, false) }
    }

    /// Number of items currently in the queue (Java field `size`).
    #[inline]
    pub fn size(&self) -> i32 {
        self.ring.size
    }

    /// The backing array (Java field `values`).
    pub fn values(&self) -> &[i32] {
        &self.ring.values
    }

    pub fn add_last(&mut self, object: i32) {
        self.ring.add_last(object);
    }

    pub fn add_first(&mut self, object: i32) {
        self.ring.add_first(object);
    }

    pub fn shrink(&mut self) -> &[i32] {
        self.ring.shrink()
    }

    pub fn ensure_capacity(&mut self, additional: i32) {
        self.ring.ensure_capacity(additional);
    }

    pub fn remove_first(&mut self) -> i32 {
        self.ring.remove_first()
    }

    pub fn remove_last(&mut self) -> i32 {
        self.ring.remove_last()
    }

    /// Index (from head) of the first occurrence of `value`, or -1.
    pub fn index_of(&self, value: i32) -> i32 {
        self.ring.index_of_by(|v| *v == value)
    }

    /// Removes the first occurrence of `value`.
    pub fn remove_value(&mut self, value: i32) -> bool {
        let index = self.index_of(value);
        if index == -1 {
            return false;
        }
        self.remove_index(index);
        true
    }

    pub fn remove_index(&mut self, index: i32) -> i32 {
        self.ring.remove_index(index)
    }

    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    pub fn first(&self) -> i32 {
        *self.ring.first()
    }

    pub fn last(&self) -> i32 {
        *self.ring.last()
    }

    pub fn get(&self, index: i32) -> i32 {
        *self.ring.get(index)
    }

    pub fn set(&mut self, index: i32, value: i32) {
        self.ring.set(index, value);
    }

    pub fn clear(&mut self) {
        self.ring.clear();
    }

    /// Values from head to tail.
    pub fn iter(&self) -> impl Iterator<Item = i32> + '_ {
        self.ring.iter().copied()
    }
}

impl fmt::Display for IntQueue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.ring.to_string_with(|v| v.to_string()))
    }
}
