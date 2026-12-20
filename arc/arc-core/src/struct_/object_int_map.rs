// port of: Arc-160.8/arc-core/src/arc/struct/ObjectIntMap.java

//! An unordered map where the keys are objects and the values are unboxed ints. Same hashing and
//! iteration order as the Java class (see `rt::hash_table`).

use super::int_seq::IntSeq;
use super::seq::Seq;
use crate::obj_prim_map_common;
use crate::rt::java::JavaHash;

obj_prim_map_common!(ObjectIntMap, Entry, i32, |v| v);

impl<K: JavaHash + PartialEq> ObjectIntMap<K> {
    /// `get(K key)`: 0 if missing.
    pub fn get(&self, key: &K) -> i32 {
        self.get_or(key, 0)
    }

    /// `increment(K key)`
    pub fn increment(&mut self, key: K) -> i32 {
        self.increment_full(key, 0, 1)
    }

    /// `increment(K key, int increment)`
    pub fn increment_by(&mut self, key: K, increment: i32) -> i32 {
        self.increment_full(key, 0, increment)
    }

    /// `remove(K key)`: 0 if missing.
    pub fn remove(&mut self, key: &K) -> i32 {
        self.remove_or(key, 0)
    }

    /// Returns true if the specified value is in the map (searches from the end of the table).
    pub fn contains_value(&self, value: i32) -> bool {
        self.table.slots.iter().rev().flatten().any(|(_, v)| *v == value)
    }

    /// Returns the key for the specified value (searches from the end of the table).
    pub fn find_key(&self, value: i32) -> Option<&K> {
        self.table.slots.iter().rev().flatten().find(|(_, v)| *v == value).map(|(k, _)| k)
    }

    /// `entries().toArray()`
    pub fn entries_seq(&self) -> Seq<Entry<K>>
    where
        K: Clone,
    {
        let mut s = Seq::new();
        for e in self.entries() {
            s.add(e);
        }
        s
    }

    /// `values().toSeq()`
    pub fn values_seq(&self) -> IntSeq {
        let mut s = IntSeq::with_ordered_capacity(true, self.size());
        for v in self.values() {
            s.add(v);
        }
        s
    }
}
