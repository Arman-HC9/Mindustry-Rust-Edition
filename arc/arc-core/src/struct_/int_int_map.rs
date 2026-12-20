// port of: Arc-160.8/arc-core/src/arc/struct/IntIntMap.java

//! An unordered map where the keys and values are ints. Java iteration order (zero key first,
//! then table order). Accessors return 0 (or the given default) for missing keys, as in Java.

crate::prim_val_map_common!(IntIntMap, i32, i32, crate::rt::hash_table::IntPlacer, 0, |v| v, |v| v.to_string());

/// `IntIntMap.Entry`
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Entry {
    pub key: i32,
    pub value: i32,
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}={}", self.key, self.value)
    }
}

impl IntIntMap {
    /// `values().toArray()`
    pub fn values_seq(&self) -> crate::struct_::int_seq::IntSeq {
        let mut s = crate::struct_::int_seq::IntSeq::with_ordered_capacity(true, self.size());
        for v in self.map.values() {
            s.add(*v);
        }
        s
    }
}

impl IntIntMap {
    /// `increment(int key)`: adds 1 (default value 0), returns the previous value.
    pub fn increment(&mut self, key: i32) -> i32 {
        self.increment_full(key, 0, 1)
    }
}

impl IntIntMap {
    /// `IntIntMap.of(int... values)`: key/value pairs.
    pub fn of(values: &[i32]) -> IntIntMap {
        let mut map = IntIntMap::new();
        let mut i = 0;
        while i < values.len() {
            map.put(values[i], values[i + 1]);
            i += 2;
        }
        map
    }

    /// Returns true if the specified value is in the map. Note this traverses the entire map and compares every value, which
    /// may be an expensive operation.
    pub fn contains_value(&self, value: i32) -> bool {
        self.map.entries_rev().any(|(_, &v)| v == value)
    }
}
