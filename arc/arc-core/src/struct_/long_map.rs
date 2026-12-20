// port of: Arc-160.8/arc-core/src/arc/struct/LongMap.java

//! An unordered map that uses long keys. Java iteration order (zero key first, then table order).
//! Placement hashes `key ^ key >>> 32`, as in Java.

use std::fmt;

use super::long_seq::LongSeq;
use super::seq::Seq;
use crate::rt::hash_table::LongPlacer;
use crate::rt::java::JavaHash;
use crate::rt::prim_key_map::PrimKeyMap;

pub type LongMap<V> = PrimKeyMap<i64, V, LongPlacer>;

/// `LongMap.Entry`
#[derive(Clone, Debug, PartialEq)]
pub struct Entry<V> {
    pub key: i64,
    pub value: V,
}

impl<V: fmt::Display> fmt::Display for Entry<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={}", self.key, self.value)
    }
}

impl<V> PrimKeyMap<i64, V, LongPlacer> {
    /// `eachValue(Cons<V> iterator)`: the zero key's value, then the table from the last slot to the first.
    pub fn each_value(&self, mut iterator: impl FnMut(&V)) {
        for (_, v) in self.entries_rev() {
            iterator(v);
        }
    }

    /// `get(long key, V defaultValue)`
    pub fn get_or<'a>(&'a self, key: i64, default_value: &'a V) -> &'a V {
        self.get(key).unwrap_or(default_value)
    }

    /// Returns the key for the specified value, or `not_found`.
    pub fn find_key(&self, value: &V, _identity: bool, not_found: i64) -> i64
    where
        V: PartialEq,
    {
        self.find_key_by(|v| v == value).unwrap_or(not_found)
    }

    pub fn contains_value(&self, value: &V, _identity: bool) -> bool
    where
        V: PartialEq,
    {
        self.find_key_by(|v| v == value).is_some()
    }

    /// `keys().toSeq()`
    pub fn keys_seq(&self) -> LongSeq {
        let mut s = LongSeq::with_ordered_capacity(true, self.size());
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

    /// `equalsIdentity`: compares values with `==` (here: `PartialEq`).
    pub fn equals_identity(&self, other: &Self) -> bool
    where
        V: PartialEq,
    {
        self.equals_by(other, |a, b| a == b)
    }
}

impl<V: JavaHash> JavaHash for PrimKeyMap<i64, V, LongPlacer> {
    fn java_hash(&self) -> i32 {
        let mut h = self.size();
        if let Some(z) = &self.zero_value {
            h = h.wrapping_add(z.java_hash());
        }
        for (k, v) in self.table.iter() {
            // `h += key * 31` with int h and long key: (int)(h + key * 31)
            h = (h as i64).wrapping_add(k.wrapping_mul(31)) as i32;
            h = h.wrapping_add(v.java_hash());
        }
        h
    }
}

impl<V: PartialEq> PartialEq for PrimKeyMap<i64, V, LongPlacer> {
    fn eq(&self, other: &Self) -> bool {
        self.equals_by(other, |a, b| a == b)
    }
}

impl<V: fmt::Display> fmt::Display for PrimKeyMap<i64, V, LongPlacer> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.java_to_string())
    }
}

impl<V: fmt::Debug> fmt::Debug for PrimKeyMap<i64, V, LongPlacer> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entries()).finish()
    }
}
