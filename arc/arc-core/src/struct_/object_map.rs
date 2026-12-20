// port of: Arc-160.8/arc-core/src/arc/struct/ObjectMap.java

//! An unordered map where the keys and values are objects. Null keys are not allowed.
//! This implementation uses linear probing with the backward shift algorithm for removal, and Fibonacci
//! hashing; iteration follows table order exactly like the Java version.
//!
//! Port notes: Java nullable values are expressed by choosing `V = Option<X>` where needed. The Java
//! `entries()`/`keys()`/`values()` reusable iterators become Rust iterators; removal during iteration
//! is `iterate_remove`, which follows `Iterator.remove()` exactly.

use std::fmt;

use super::seq::Seq;
use crate::rt::hash_table::{HashTable, ObjPlacer};
use crate::rt::java::JavaHash;

pub struct ObjectMap<K, V> {
    pub(crate) table: HashTable<K, V, ObjPlacer>,
}

impl<K: Clone, V: Clone> Clone for ObjectMap<K, V> {
    fn clone(&self) -> Self {
        ObjectMap { table: self.table.clone() }
    }
}

impl<K: JavaHash + PartialEq, V> Default for ObjectMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// `ObjectMap.Entry`
#[derive(Clone, Debug, PartialEq)]
pub struct Entry<K, V> {
    pub key: K,
    pub value: V,
}

impl<K: fmt::Display, V: fmt::Display> fmt::Display for Entry<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={}", self.key, self.value)
    }
}

impl<K: JavaHash + PartialEq, V> ObjectMap<K, V> {
    /// `ObjectMap.of(Object... values)`
    pub fn of(values: impl IntoIterator<Item = (K, V)>) -> Self {
        let mut map = Self::new();
        for (k, v) in values {
            map.put(k, v);
        }
        map
    }

    /// Creates a new map with an initial capacity of 51 and a load factor of 0.8.
    pub fn new() -> Self {
        Self::with_capacity_load(51, 0.8)
    }

    pub fn with_capacity(initial_capacity: i32) -> Self {
        Self::with_capacity_load(initial_capacity, 0.8)
    }

    pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
        ObjectMap { table: HashTable::new(initial_capacity, load_factor) }
    }

    /// `ObjectMap(ObjectMap map)`: creates a new map identical to the specified map.
    pub fn from_map(map: &ObjectMap<K, V>) -> Self
    where
        K: Clone,
        V: Clone,
    {
        ObjectMap { table: HashTable::copy_from(&map.table) }
    }

    /// Java field `size`.
    #[inline]
    pub fn size(&self) -> i32 {
        self.table.size
    }

    /// Returns the old value associated with the specified key, or None.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        self.table.put(key, value)
    }

    /// Puts only if the key is missing; returns the existing value otherwise.
    pub fn put_missing(&mut self, key: K, value: V) -> Option<&mut V> {
        self.table.put_missing(key, value)
    }

    /// `putAll(Object... values)`
    pub fn put_all_pairs(&mut self, values: impl IntoIterator<Item = (K, V)>) {
        for (k, v) in values {
            self.put(k, v);
        }
    }

    /// `putAll(ObjectMap map)`
    pub fn put_all(&mut self, map: &ObjectMap<K, V>)
    where
        K: Clone,
        V: Clone,
    {
        self.ensure_capacity(map.size());
        for (k, v) in map.table.iter() {
            self.put(k.clone(), v.clone());
        }
    }

    pub fn merge(&mut self, map: &ObjectMap<K, V>) -> &mut Self
    where
        K: Clone,
        V: Clone,
    {
        self.put_all(map);
        self
    }

    /// `each(Cons2<K, V> cons)`
    pub fn each(&self, mut cons: impl FnMut(&K, &V)) {
        for (k, v) in self.table.iter() {
            cons(k, v);
        }
    }

    pub fn copy(&self) -> Self
    where
        K: Clone,
        V: Clone,
    {
        Self::from_map(self)
    }

    /// `set(ObjectMap value)`
    pub fn set(&mut self, value: &ObjectMap<K, V>)
    where
        K: Clone,
        V: Clone,
    {
        self.clear();
        self.put_all(value);
    }

    /// `getThrow(K key, Prov<RuntimeException> error)`: panics with the error message if missing.
    pub fn get_throw(&self, key: &K, error: impl FnOnce() -> String) -> &V {
        match self.get(key) {
            Some(v) => v,
            None => panic!("{}", error()),
        }
    }

    /// `get(K key, Prov<V> supplier)`: returns the value, inserting the supplied one if missing.
    pub fn get_or_insert_with(&mut self, key: K, supplier: impl FnOnce() -> V) -> &mut V
    where
        K: Clone,
    {
        self.table.get_or_insert_with(key, supplier)
    }

    /// Returns the value for the specified key, or None if the key is not in the map.
    pub fn get(&self, key: &K) -> Option<&V> {
        self.table.get(key)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.table.get_mut(key)
    }

    /// `get(K key, V defaultValue)`
    pub fn get_or<'a>(&'a self, key: &K, default_value: &'a V) -> &'a V {
        self.get(key).unwrap_or(default_value)
    }

    /// Returns the value for the removed key, or None if the key is not in the map.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.table.remove(key)
    }

    pub fn not_empty(&self) -> bool {
        self.table.size > 0
    }

    pub fn is_empty(&self) -> bool {
        self.table.size == 0
    }

    /// Reduces the size of the backing arrays to be the specified capacity / loadFactor, or less.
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

    /// Returns true if the specified value is in the map (searches from the end of the table, like Java).
    pub fn contains_value(&self, value: &V, _identity: bool) -> bool
    where
        V: PartialEq,
    {
        self.table.slots.iter().rev().flatten().any(|(_, v)| v == value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.table.contains_key(key)
    }

    /// Returns the key for the specified value, or None (searches from the end of the table, like Java).
    pub fn find_key(&self, value: &V, _identity: bool) -> Option<&K>
    where
        V: PartialEq,
    {
        self.table.slots.iter().rev().flatten().find(|(_, v)| v == value).map(|(k, _)| k)
    }

    /// Increases the size of the backing array to accommodate the specified number of additional items.
    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        self.table.ensure_capacity(additional_capacity);
    }

    /// `toString(String separator, boolean braces)`: Java prints entries from the end of the table.
    pub fn to_string_with(&self, separator: &str, braces: bool) -> String
    where
        K: fmt::Display,
        V: fmt::Display,
    {
        if self.table.size == 0 {
            return if braces { "{}".into() } else { String::new() };
        }
        let mut buffer = String::with_capacity(32);
        if braces {
            buffer.push('{');
        }
        let mut first = true;
        for (k, v) in self.table.slots.iter().rev().flatten() {
            if !first {
                buffer.push_str(separator);
            }
            first = false;
            buffer.push_str(&k.to_string());
            buffer.push('=');
            buffer.push_str(&v.to_string());
        }
        if braces {
            buffer.push('}');
        }
        buffer
    }

    /// `toString(String separator)`
    pub fn to_string_sep(&self, separator: &str) -> String
    where
        K: fmt::Display,
        V: fmt::Display,
    {
        self.to_string_with(separator, false)
    }

    /// `entries()` / `iterator()`: entries in Java iteration order.
    pub fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
        self.table.iter()
    }

    pub fn entries_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.table.iter_mut()
    }

    /// `keys()`
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.table.iter().map(|(k, _)| k)
    }

    /// `values()`
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.table.iter().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.table.iter_mut().map(|(_, v)| v)
    }

    /// `keys().toSeq()`
    pub fn keys_seq(&self) -> Seq<K>
    where
        K: Clone,
    {
        let mut s = Seq::with_ordered_capacity(true, self.size());
        for k in self.keys() {
            s.add(k.clone());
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

    /// Iterates like Java's `entries()` and calls `Iterator.remove()` whenever `f` returns true.
    pub fn iterate_remove(&mut self, f: impl FnMut(&K, &mut V) -> bool) {
        self.table.iterate_remove(f);
    }
}

impl<K: JavaHash + PartialEq, V: JavaHash> JavaHash for ObjectMap<K, V> {
    fn java_hash(&self) -> i32 {
        let mut h = self.table.size;
        for (k, v) in self.table.iter() {
            h = h.wrapping_add(k.java_hash());
            h = h.wrapping_add(v.java_hash());
        }
        h
    }
}

impl<K: JavaHash + PartialEq, V: PartialEq> PartialEq for ObjectMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        if other.size() != self.size() {
            return false;
        }
        self.table.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

impl<K: JavaHash + PartialEq + fmt::Display, V: fmt::Display> fmt::Display for ObjectMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_with(", ", true))
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for ObjectMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.table.slots.iter().flatten().map(|(k, v)| (k, v))).finish()
    }
}
