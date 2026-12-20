// port of: Arc-160.8/arc-core/src/arc/struct/IntMap.java

//! An unordered map that uses int keys. Iteration order is the Java one (zero key first, then
//! table order). The shared implementation is `rt::prim_key_map::PrimKeyMap`.

use std::fmt;

use super::int_seq::IntSeq;
use super::seq::Seq;
use crate::rt::hash_table::IntPlacer;
use crate::rt::java::JavaHash;
use crate::rt::prim_key_map::PrimKeyMap;

pub type IntMap<V> = PrimKeyMap<i32, V, IntPlacer>;

/// `IntMap.Entry`
#[derive(Clone, Debug, PartialEq)]
pub struct Entry<V> {
    pub key: i32,
    pub value: V,
}

impl<V: fmt::Display> fmt::Display for Entry<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={}", self.key, self.value)
    }
}

impl<V> PrimKeyMap<i32, V, IntPlacer> {
    /// `IntMap.of(Object... values)`
    pub fn of(values: impl IntoIterator<Item = (i32, V)>) -> Self {
        let mut map = Self::new();
        for (k, v) in values {
            map.put(k, v);
        }
        map
    }

    /// `get(int key, V defaultValue)`
    pub fn get_or<'a>(&'a self, key: i32, default_value: &'a V) -> &'a V {
        self.get(key).unwrap_or(default_value)
    }

    /// Returns true if the specified value is in the map.
    pub fn contains_value(&self, value: &V, _identity: bool) -> bool
    where
        V: PartialEq,
    {
        self.find_key_by(|v| v == value).is_some()
    }

    /// Returns the key for the specified value, or `not_found`.
    pub fn find_key(&self, value: &V, _identity: bool, not_found: i32) -> i32
    where
        V: PartialEq,
    {
        self.find_key_by(|v| v == value).unwrap_or(not_found)
    }

    /// `keys().toArray()`
    pub fn keys_seq(&self) -> IntSeq {
        let mut s = IntSeq::with_ordered_capacity(true, self.size());
        for k in self.keys() {
            s.add(k);
        }
        s
    }

    /// `values().toSeq()`
    pub fn values_seq(&self) -> Seq<V>
    where
        V: Clone,
    {
        let mut s = Seq::with_ordered_capacity(true, self.size());
        for v in self.values() {
            s.add(v.clone());
        }
        s
    }

    /// Java `toString()`.
    pub fn java_to_string(&self) -> String
    where
        V: fmt::Display,
    {
        self.java_to_string_with(|k, v| format!("{k}={v}"))
    }
}

impl<V: JavaHash> JavaHash for PrimKeyMap<i32, V, IntPlacer> {
    fn java_hash(&self) -> i32 {
        let mut h = self.size();
        if let Some(z) = &self.zero_value {
            h = h.wrapping_add(z.java_hash());
        }
        for (k, v) in self.table.iter() {
            h = h.wrapping_add(k.wrapping_mul(31));
            h = h.wrapping_add(v.java_hash());
        }
        h
    }
}

impl<V: PartialEq> PartialEq for PrimKeyMap<i32, V, IntPlacer> {
    fn eq(&self, other: &Self) -> bool {
        self.equals_by(other, |a, b| a == b)
    }
}

impl<V: fmt::Display> fmt::Display for PrimKeyMap<i32, V, IntPlacer> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.java_to_string())
    }
}

impl<V: fmt::Debug> fmt::Debug for PrimKeyMap<i32, V, IntPlacer> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entries()).finish()
    }
}
