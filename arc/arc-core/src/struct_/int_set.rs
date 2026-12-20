// port of: Arc-160.8/arc-core/src/arc/struct/IntSet.java

//! An unordered set that uses int keys. Java iteration order (0 first, then table order).

use std::fmt;

use super::int_seq::IntSeq;
use crate::rt::hash_table::IntPlacer;
use crate::rt::java::JavaHash;
use crate::rt::prim_key_map::PrimKeyMap;

#[derive(Clone, Default)]
pub struct IntSet {
    pub(crate) map: PrimKeyMap<i32, (), IntPlacer>,
}

impl IntSet {
    /// Initial capacity 51, load factor 0.8.
    pub fn new() -> Self {
        IntSet { map: PrimKeyMap::new() }
    }

    pub fn with_capacity(initial_capacity: i32) -> Self {
        IntSet { map: PrimKeyMap::with_capacity(initial_capacity) }
    }

    pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
        IntSet { map: PrimKeyMap::with_capacity_load(initial_capacity, load_factor) }
    }

    /// Copy constructor.
    pub fn from_set(set: &IntSet) -> Self {
        IntSet { map: PrimKeyMap::from_map(&set.map) }
    }

    /// Java field `size`.
    #[inline]
    pub fn size(&self) -> i32 {
        self.map.size()
    }

    /// Returns true if the key was not already in the set.
    pub fn add(&mut self, key: i32) -> bool {
        self.map.put_missing(key, ()).is_none()
    }

    /// `addAll(IntSeq array)`
    pub fn add_all_seq(&mut self, array: &IntSeq) {
        self.add_all_range(array.as_slice(), 0, array.size);
    }

    /// `addAll(IntSeq array, int offset, int length)`
    pub fn add_all_seq_range(&mut self, array: &IntSeq, offset: i32, length: i32) {
        if offset + length > array.size {
            panic!(
                "IllegalArgumentException: offset + length must be <= size: {} + {} <= {}",
                offset, length, array.size
            );
        }
        self.add_all_range(array.as_slice(), offset, length);
    }

    /// `addAll(int... array)`
    pub fn add_all(&mut self, array: &[i32]) {
        self.add_all_range(array, 0, array.len() as i32);
    }

    /// `addAll(int[] array, int offset, int length)`
    pub fn add_all_range(&mut self, array: &[i32], offset: i32, length: i32) {
        self.ensure_capacity(length);
        for i in offset..offset + length {
            self.add(array[i as usize]);
        }
    }

    /// `addAll(IntSet set)`
    pub fn add_all_set(&mut self, set: &IntSet) {
        self.map.put_all(&set.map);
    }

    /// Returns true if the key was removed.
    pub fn remove(&mut self, key: i32) -> bool {
        self.map.remove(key).is_some()
    }

    pub fn not_empty(&self) -> bool {
        self.size() > 0
    }

    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }

    pub fn shrink(&mut self, maximum_capacity: i32) {
        self.map.shrink(maximum_capacity);
    }

    /// `clear(int maximumCapacity)`
    pub fn clear_to(&mut self, maximum_capacity: i32) {
        self.map.clear_to(maximum_capacity);
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn contains(&self, key: i32) -> bool {
        self.map.contains_key(key)
    }

    /// The first key in iteration order. Panics if the set is empty.
    pub fn first(&self) -> i32 {
        self.map.keys().next().unwrap_or_else(|| panic!("IllegalStateException: IntSet is empty."))
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        self.map.ensure_capacity(additional_capacity);
    }

    /// Keys in Java iteration order.
    pub fn iter(&self) -> impl Iterator<Item = i32> + '_ {
        self.map.keys()
    }

    /// Iterates like Java's iterator and calls `remove()` whenever `f` returns true.
    pub fn iterate_remove(&mut self, mut f: impl FnMut(i32) -> bool) {
        self.map.iterate_remove(|k, _| f(k));
    }

    /// `iterator().toArray()`
    pub fn to_array(&self) -> IntSeq {
        let mut s = IntSeq::with_ordered_capacity(true, self.size());
        for k in self.iter() {
            s.add(k);
        }
        s
    }

    /// Java `toString()`.
    pub fn java_to_string(&self) -> String {
        if self.size() == 0 {
            return "[]".into();
        }
        let parts: Vec<String> = self.map.entries_rev().map(|(k, _)| k.to_string()).collect();
        format!("[{}]", parts.join(", "))
    }
}

impl JavaHash for IntSet {
    fn java_hash(&self) -> i32 {
        let mut h = self.size();
        for (k, _) in self.map.table.iter() {
            h = h.wrapping_add(*k);
        }
        h
    }
}

impl PartialEq for IntSet {
    fn eq(&self, other: &Self) -> bool {
        self.map.equals_by(&other.map, |_, _| true)
    }
}

impl fmt::Display for IntSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.java_to_string())
    }
}

impl fmt::Debug for IntSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl IntSet {
    /// `each(Intc cons)`: iterator order.
    pub fn each(&self, mut cons: impl FnMut(i32)) {
        for i in self.iter() {
            cons(i);
        }
    }
}
