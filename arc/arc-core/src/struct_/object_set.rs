// port of: Arc-160.8/arc-core/src/arc/struct/ObjectSet.java

//! An unordered set where the keys are objects. Linear probing, backward-shift removal and Fibonacci
//! hashing, identical to Java (same iteration order). `tableSize` lives in `rt::hash_table::table_size`.

use std::fmt;

use super::seq::Seq;
use crate::rt::hash_table::{HashTable, ObjPlacer};
use crate::rt::java::JavaHash;

pub struct ObjectSet<T> {
    pub(crate) table: HashTable<T, (), ObjPlacer>,
}

impl<T: Clone> Clone for ObjectSet<T> {
    fn clone(&self) -> Self {
        ObjectSet { table: self.table.clone() }
    }
}

impl<T: JavaHash + PartialEq> Default for ObjectSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: JavaHash + PartialEq> ObjectSet<T> {
    /// Creates a new set with an initial capacity of 51 and a load factor of 0.8.
    pub fn new() -> Self {
        Self::with_capacity_load(51, 0.8)
    }

    pub fn with_capacity(initial_capacity: i32) -> Self {
        Self::with_capacity_load(initial_capacity, 0.8)
    }

    pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
        ObjectSet { table: HashTable::new(initial_capacity, load_factor) }
    }

    /// `ObjectSet(ObjectSet set)`: creates a new set identical to the specified set.
    pub fn from_set(set: &ObjectSet<T>) -> Self
    where
        T: Clone,
    {
        ObjectSet { table: HashTable::copy_from(&set.table) }
    }

    /// `ObjectSet.with(T... array)`
    pub fn with(array: &[T]) -> Self
    where
        T: Clone,
    {
        let mut set = Self::new();
        set.add_all_array(array);
        set
    }

    /// `ObjectSet.with(Seq<T> array)`
    pub fn with_seq(array: &Seq<T>) -> Self
    where
        T: Clone,
    {
        let mut set = Self::new();
        set.add_all_seq(array);
        set
    }

    #[inline]
    pub fn size(&self) -> i32 {
        self.table.size
    }

    pub fn copy(&self) -> Self
    where
        T: Clone,
    {
        let mut result = Self::new();
        result.add_all(self);
        result
    }

    pub fn select(&self, mut predicate: impl FnMut(&T) -> bool) -> Self
    where
        T: Clone,
    {
        let mut arr = Self::new();
        for t in self.iter() {
            if predicate(t) {
                arr.add(t.clone());
            }
        }
        arr
    }

    pub fn to_seq(&self) -> Seq<T>
    where
        T: Clone,
    {
        let mut s = Seq::with_ordered_capacity(true, self.size());
        for t in self.iter() {
            s.add(t.clone());
        }
        s
    }

    pub fn each(&self, mut cons: impl FnMut(&T)) {
        for t in self.iter() {
            cons(t);
        }
    }

    pub fn find(&self, mut predicate: impl FnMut(&T) -> bool) -> Option<&T> {
        self.iter().find(|t| predicate(t))
    }

    pub fn any(&self) -> bool {
        self.table.size > 0
    }

    /// Returns true if the key was not already in the set.
    pub fn add(&mut self, key: T) -> bool {
        let i = self.table.locate_key(&key);
        if i >= 0 {
            return false;
        }
        self.table.put(key, ());
        true
    }

    /// `addAll(Seq array)`
    pub fn add_all_seq(&mut self, array: &Seq<T>)
    where
        T: Clone,
    {
        self.add_all_slice(&array.items, 0, array.size());
    }

    /// `addAll(Seq array, int offset, int length)`
    pub fn add_all_seq_range(&mut self, array: &Seq<T>, offset: i32, length: i32)
    where
        T: Clone,
    {
        if offset + length > array.size() {
            panic!("IllegalArgumentException: offset + length must be <= size: {offset} + {length} <= {}", array.size());
        }
        self.add_all_slice(&array.items, offset, length);
    }

    /// `addAll(T... array)`
    pub fn add_all_array(&mut self, array: &[T]) -> bool
    where
        T: Clone,
    {
        self.add_all_slice(array, 0, array.len() as i32)
    }

    /// `addAll(T[] array, int offset, int length)`
    pub fn add_all_slice(&mut self, array: &[T], offset: i32, length: i32) -> bool
    where
        T: Clone,
    {
        self.ensure_capacity(length);
        let old_size = self.size();
        for v in &array[offset as usize..(offset + length) as usize] {
            self.add(v.clone());
        }
        old_size != self.size()
    }

    /// `addAll(ObjectSet set)`
    pub fn add_all(&mut self, set: &ObjectSet<T>)
    where
        T: Clone,
    {
        self.ensure_capacity(set.size());
        for k in set.iter() {
            self.add(k.clone());
        }
    }

    /// `removeAll(T[] array, int offset, int length)`
    pub fn remove_all_slice(&mut self, array: &[T], offset: i32, length: i32) {
        for v in &array[offset as usize..(offset + length) as usize] {
            self.remove(v);
        }
    }

    /// `removeAll(T[] array)`
    pub fn remove_all_array(&mut self, array: &[T]) {
        for t in array {
            self.remove(t);
        }
    }

    /// `removeAll(Seq array)`
    pub fn remove_all_seq(&mut self, array: &Seq<T>) {
        self.remove_all_slice(&array.items, 0, array.size());
    }

    /// Returns true if the key was removed.
    pub fn remove(&mut self, key: &T) -> bool {
        self.table.remove(key).is_some()
    }

    pub fn not_empty(&self) -> bool {
        self.table.size > 0
    }

    pub fn is_empty(&self) -> bool {
        self.table.size == 0
    }

    pub fn shrink(&mut self, maximum_capacity: i32) {
        self.table.shrink(maximum_capacity);
    }

    /// `clear(int maximumCapacity)`
    pub fn clear_to(&mut self, maximum_capacity: i32) {
        self.table.clear_to(maximum_capacity);
    }

    pub fn clear(&mut self) {
        self.table.clear();
    }

    pub fn contains(&self, key: &T) -> bool {
        self.table.contains_key(key)
    }

    /// Returns the stored key equal to `key`, if any.
    pub fn get(&self, key: &T) -> Option<&T> {
        self.table.get_key(key)
    }

    /// Panics (IllegalStateException) if empty.
    pub fn first(&self) -> &T {
        self.iter().next().expect("IllegalStateException: ObjectSet is empty.")
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        self.table.ensure_capacity(additional_capacity);
    }

    /// `toString(String separator)`: Java prints from the end of the table.
    pub fn to_string_sep(&self, separator: &str) -> String
    where
        T: fmt::Display,
    {
        let mut buffer = String::with_capacity(32);
        let mut first = true;
        for (k, _) in self.table.slots.iter().rev().flatten() {
            if !first {
                buffer.push_str(separator);
            }
            first = false;
            buffer.push_str(&k.to_string());
        }
        buffer
    }

    /// `iterator()`: keys in Java iteration order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.table.iter().map(|(k, _)| k)
    }

    /// Iterates like Java's `iterator()` and calls `remove()` whenever `f` returns true.
    pub fn iterate_remove(&mut self, mut f: impl FnMut(&T) -> bool) {
        self.table.iterate_remove(|k, _| f(k));
    }
}

impl<T: JavaHash + PartialEq> JavaHash for ObjectSet<T> {
    fn java_hash(&self) -> i32 {
        let mut h = self.table.size;
        for k in self.iter() {
            h = h.wrapping_add(k.java_hash());
        }
        h
    }
}

impl<T: JavaHash + PartialEq> PartialEq for ObjectSet<T> {
    fn eq(&self, other: &Self) -> bool {
        other.size() == self.size() && self.iter().all(|k| other.contains(k))
    }
}

impl<T: JavaHash + PartialEq + fmt::Display> fmt::Display for ObjectSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{{}}}", self.to_string_sep(", "))
    }
}

impl<T: fmt::Debug> fmt::Debug for ObjectSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.table.slots.iter().flatten().map(|(k, _)| k)).finish()
    }
}

impl<T: JavaHash + PartialEq> crate::util::eachable::Eachable<T> for ObjectSet<T> {
    fn each(&self, cons: &mut dyn FnMut(&T)) {
        for t in self.iter() {
            cons(t);
        }
    }
}
