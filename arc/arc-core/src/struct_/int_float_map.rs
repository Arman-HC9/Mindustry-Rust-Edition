// port of: Arc-160.8/arc-core/src/arc/struct/IntFloatMap.java

//! An unordered map where the keys are ints and values are floats. Java iteration order (zero key
//! first, then table order). Accessors return 0 (or the given default) for missing keys.

use crate::rt::java::{float_to_raw_int_bits, float_to_string};

crate::prim_val_map_common!(
    IntFloatMap,
    i32,
    f32,
    crate::rt::hash_table::IntPlacer,
    0.0,
    float_to_raw_int_bits,
    float_to_string
);

/// `IntFloatMap.Entry`
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Entry {
    pub key: i32,
    pub value: f32,
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}={}", self.key, float_to_string(self.value))
    }
}

impl IntFloatMap {
    /// `findKey(float value, float epsilon, int notFound)`
    pub fn find_key_eps(&self, value: f32, epsilon: f32, not_found: i32) -> i32 {
        self.map.find_key_by(|v| (*v - value).abs() <= epsilon).unwrap_or(not_found)
    }

    /// `values().toArray()`
    pub fn values_seq(&self) -> crate::struct_::float_seq::FloatSeq {
        let mut s = crate::struct_::float_seq::FloatSeq::with_ordered_capacity(true, self.size());
        for v in self.map.values() {
            s.add(*v);
        }
        s
    }
}

impl IntFloatMap {
    /// `increment(int key)`: adds 1 (default value 0), returns the previous value.
    pub fn increment(&mut self, key: i32) -> f32 {
        self.increment_full(key, 0.0, 1.0)
    }
}

impl IntFloatMap {
    /// Returns true if the specified value is in the map. Note this traverses the entire map and compares every value, which
    /// may be an expensive operation.
    pub fn contains_value(&self, value: f32) -> bool {
        self.map.entries_rev().any(|(_, &v)| v == value)
    }

    /// `containsValue(float value, float epsilon)`
    pub fn contains_value_eps(&self, value: f32, epsilon: f32) -> bool {
        self.map.entries_rev().any(|(_, &v)| (v - value).abs() <= epsilon)
    }
}
