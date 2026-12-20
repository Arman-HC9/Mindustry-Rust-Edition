// port of: Arc-160.8/arc-core/src/arc/struct/ObjectFloatMap.java

//! An unordered map where the keys are objects and the values are unboxed floats. Same hashing and
//! iteration order as the Java class (see `rt::hash_table`).

use super::float_seq::FloatSeq;
use crate::obj_prim_map_common;
use crate::rt::java::{float_to_raw_int_bits, JavaHash};

obj_prim_map_common!(ObjectFloatMap, Entry, f32, float_to_raw_int_bits);

impl<K: JavaHash + PartialEq> ObjectFloatMap<K> {
    /// `each(Cons<Entry<K>> cons)`
    pub fn each(&self, mut cons: impl FnMut(Entry<K>))
    where
        K: Clone,
    {
        for e in self.entries() {
            cons(e);
        }
    }

    /// `increment(K key, float defaultValue, float increment)`
    pub fn increment(&mut self, key: K, default_value: f32, increment: f32) -> f32 {
        self.increment_full(key, default_value, increment)
    }

    /// `remove(K key, float defaultValue)`
    pub fn remove(&mut self, key: &K, default_value: f32) -> f32 {
        self.remove_or(key, default_value)
    }

    /// `containsValue(float value)`: exact comparison, searched from the end of the table.
    pub fn contains_value(&self, value: f32) -> bool {
        self.table.slots.iter().rev().flatten().any(|(_, v)| *v == value)
    }

    /// `containsValue(float value, float epsilon)`
    pub fn contains_value_eps(&self, value: f32, epsilon: f32) -> bool {
        self.table.slots.iter().rev().flatten().any(|(_, v)| (*v - value).abs() <= epsilon)
    }

    /// `findKey(float value)`
    pub fn find_key(&self, value: f32) -> Option<&K> {
        self.table.slots.iter().rev().flatten().find(|(_, v)| *v == value).map(|(k, _)| k)
    }

    /// `findKey(float value, float epsilon)`
    pub fn find_key_eps(&self, value: f32, epsilon: f32) -> Option<&K> {
        self.table.slots.iter().rev().flatten().find(|(_, v)| (*v - value).abs() <= epsilon).map(|(k, _)| k)
    }

    /// `values().toSeq()`
    pub fn values_seq(&self) -> FloatSeq {
        let mut s = FloatSeq::with_ordered_capacity(true, self.size());
        for v in self.values() {
            s.add(v);
        }
        s
    }
}
