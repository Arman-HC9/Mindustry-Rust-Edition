// port of: Arc-160.8/arc-core/src/arc/struct/Queue.java

//! A resizable, ordered array of objects with efficient add and remove at the beginning and end.
//! Values in the backing array may wrap back to the beginning, making add and remove at the
//! beginning and end O(1) (unless the backing array needs to resize when adding). Deque
//! functionality is provided via `remove_last` and `add_first`.

use std::fmt;

use crate::rt::java::JavaHash;
use crate::rt::ring::Ring;
use crate::util::eachable::Eachable;

#[derive(Clone)]
pub struct Queue<T: Clone> {
    pub(crate) ring: Ring<Option<T>>,
}

impl<T: Clone> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Queue<T> {
    /// Creates a new Queue which can hold 16 values without needing to resize the backing array.
    pub fn new() -> Self {
        Self::with_capacity(16)
    }

    /// `Queue(int initialSize)` (also `Queue(int, Class)`).
    pub fn with_capacity(initial_size: i32) -> Self {
        Queue { ring: Ring::new(initial_size, None, true) }
    }

    /// Number of items currently in the queue (Java field `size`).
    #[inline]
    pub fn size(&self) -> i32 {
        self.ring.size
    }

    /// `toArray(Class)`: the values from head to tail.
    pub fn to_array(&self) -> Vec<T> {
        self.iter().cloned().collect()
    }

    /// Append given object to the tail (enqueue to tail). Unless backing array needs resizing, operates in O(1) time.
    pub fn add_last(&mut self, object: T) {
        self.ring.add_last(Some(object));
    }

    pub fn add(&mut self, object: T) {
        self.add_last(object);
    }

    /// Prepend given object to the head (enqueue to head).
    pub fn add_first(&mut self, object: T) {
        self.ring.add_first(Some(object));
    }

    /// Resizes the backing array to exactly `size`.
    pub fn shrink(&mut self) {
        self.ring.shrink();
    }

    /// Increases the size of the backing array to accommodate the specified number of additional items.
    pub fn ensure_capacity(&mut self, additional: i32) {
        self.ring.ensure_capacity(additional);
    }

    /// Remove the first item from the queue (dequeue from head). Panics if empty.
    pub fn remove_first(&mut self) -> T {
        self.ring.remove_first().expect("null element")
    }

    /// Remove the last item from the queue (dequeue from tail). Panics if empty.
    pub fn remove_last(&mut self) -> T {
        self.ring.remove_last().expect("null element")
    }

    /// `contains(T value)`: Java compares by identity by default; equality is used here.
    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.index_of(value) != -1
    }

    /// `indexOf(T value, boolean identity)`: index from head, or -1.
    pub fn index_of(&self, value: &T) -> i32
    where
        T: PartialEq,
    {
        self.ring.index_of_by(|v| v.as_ref() == Some(value))
    }

    /// `indexOf(Boolf<T> value)`
    pub fn index_of_by(&self, mut value: impl FnMut(&T) -> bool) -> i32 {
        self.ring.index_of_by(|v| value(v.as_ref().unwrap()))
    }

    /// `remove(Boolf<T> value)`: removes the first match.
    pub fn remove_by(&mut self, value: impl FnMut(&T) -> bool) -> bool {
        let i = self.index_of_by(value);
        if i != -1 {
            self.remove_index(i);
            return true;
        }
        false
    }

    /// `remove(T value)`: removes the first equal value.
    pub fn remove(&mut self, value: &T) -> bool
    where
        T: PartialEq,
    {
        let index = self.index_of(value);
        if index == -1 {
            return false;
        }
        self.remove_index(index);
        true
    }

    /// Removes and returns the item at the specified index.
    pub fn remove_index(&mut self, index: i32) -> T {
        self.ring.remove_index(index).expect("null element")
    }

    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    pub fn any(&self) -> bool {
        self.ring.size > 0
    }

    /// The first (head) item, without removing it. Panics if empty.
    pub fn first(&self) -> &T {
        self.ring.first().as_ref().unwrap()
    }

    /// The last (tail) item, without removing it. Panics if empty.
    pub fn last(&self) -> &T {
        self.ring.last().as_ref().unwrap()
    }

    /// The element at the specified index (0 = head).
    pub fn get(&self, index: i32) -> &T {
        self.ring.get(index).as_ref().unwrap()
    }

    pub fn get_mut(&mut self, index: i32) -> &mut T {
        self.ring.get_mut(index).as_mut().unwrap()
    }

    /// Removes all values from this queue.
    pub fn clear(&mut self) {
        self.ring.clear();
    }

    /// Values from head to tail.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.ring.iter().map(|v| v.as_ref().unwrap())
    }

    /// Iterates from head to tail, removing the values for which `f` returns true
    /// (Java iterator `remove`: `index--; removeIndex(index)`).
    pub fn iterate_remove(&mut self, mut f: impl FnMut(&T) -> bool) {
        let mut index = 0;
        while index < self.size() {
            let remove = f(self.get(index));
            index += 1;
            if remove {
                index -= 1;
                self.remove_index(index);
            }
        }
    }

    pub fn each(&self, mut c: impl FnMut(&T)) {
        for v in self.iter() {
            c(v);
        }
    }

    pub fn find(&self, mut func: impl FnMut(&T) -> bool) -> Option<&T> {
        self.iter().find(|v| func(v))
    }
}

impl<T: Clone> Eachable<T> for Queue<T> {
    fn each(&self, cons: &mut dyn FnMut(&T)) {
        for v in self.iter() {
            cons(v);
        }
    }
}

impl<T: Clone + JavaHash> JavaHash for Queue<T> {
    fn java_hash(&self) -> i32 {
        let mut hash = self.size() + 1;
        for v in self.iter() {
            hash = hash.wrapping_mul(31).wrapping_add(v.java_hash());
        }
        hash
    }
}

impl<T: Clone + PartialEq> PartialEq for Queue<T> {
    fn eq(&self, other: &Self) -> bool {
        self.size() == other.size() && self.iter().zip(other.iter()).all(|(a, b)| a == b)
    }
}

impl<T: Clone + fmt::Display> fmt::Display for Queue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.ring.to_string_with(|v| match v {
            Some(x) => x.to_string(),
            None => "null".into(),
        }))
    }
}

impl<T: Clone + fmt::Debug> fmt::Debug for Queue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
