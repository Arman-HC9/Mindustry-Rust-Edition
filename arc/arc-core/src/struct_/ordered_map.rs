// port of: Arc-160.8/arc-core/src/arc/struct/OrderedMap.java

//! An `ObjectMap` that also keeps its keys in a `Seq`, in insertion order. Iteration
//! (`entries`, `keys`, `values`, `each`, `to_string`) follows that order. Methods Java does not
//! override (`find_key`, `contains_value`, `hash`, `equals`, `copy`) keep `ObjectMap` behavior.

use std::fmt;

use super::object_map::ObjectMap;
use super::seq::Seq;
use crate::rt::java::JavaHash;

pub struct OrderedMap<K, V> {
    pub(crate) map: ObjectMap<K, V>,
    pub(crate) keys: Seq<K>,
}

impl<K: Clone, V: Clone> Clone for OrderedMap<K, V> {
    fn clone(&self) -> Self {
        OrderedMap { map: self.map.clone(), keys: self.keys.clone() }
    }
}

impl<K: JavaHash + PartialEq + Clone, V> Default for OrderedMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: JavaHash + PartialEq + Clone, V> OrderedMap<K, V> {
    /// `OrderedMap.of(Object... values)`
    pub fn of(values: impl IntoIterator<Item = (K, V)>) -> Self {
        let mut map = Self::new();
        for (k, v) in values {
            map.put(k, v);
        }
        map
    }

    pub fn new() -> Self {
        OrderedMap { map: ObjectMap::new(), keys: Seq::new() }
    }

    pub fn with_capacity(initial_capacity: i32) -> Self {
        OrderedMap { map: ObjectMap::with_capacity(initial_capacity), keys: Seq::with_capacity(initial_capacity) }
    }

    pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
        OrderedMap {
            map: ObjectMap::with_capacity_load(initial_capacity, load_factor),
            keys: Seq::with_capacity(initial_capacity),
        }
    }

    /// Copy constructor.
    pub fn from_map(map: &OrderedMap<K, V>) -> Self
    where
        V: Clone,
    {
        OrderedMap { map: ObjectMap::from_map(&map.map), keys: map.keys.copy() }
    }

    /// Java field `size`.
    #[inline]
    pub fn size(&self) -> i32 {
        self.map.size()
    }

    /// Puts a value; a new key goes to the end of the order, an existing key keeps its place.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if let Some(v) = self.map.get_mut(&key) {
            return Some(std::mem::replace(v, value));
        }
        self.keys.add(key.clone());
        self.map.put(key, value);
        None
    }

    /// Puts only if missing; returns the existing value otherwise.
    pub fn put_missing(&mut self, key: K, value: V) -> Option<&mut V> {
        if self.map.contains_key(&key) {
            return self.map.get_mut(&key);
        }
        self.keys.add(key.clone());
        self.map.put(key, value);
        None
    }

    /// `putAll(Object... values)`
    pub fn put_all_pairs(&mut self, values: impl IntoIterator<Item = (K, V)>) {
        for (k, v) in values {
            self.put(k, v);
        }
    }

    /// Inherited `putAll(ObjectMap map)`: source table order.
    pub fn put_all(&mut self, map: &ObjectMap<K, V>)
    where
        V: Clone,
    {
        self.map.ensure_capacity(map.size());
        for (k, v) in map.entries() {
            self.put(k.clone(), v.clone());
        }
    }

    /// `putAll(OrderedMap map)`: source key order.
    pub fn put_all_ordered(&mut self, map: &OrderedMap<K, V>)
    where
        V: Clone,
    {
        self.map.ensure_capacity(map.size());
        for k in map.keys.iter() {
            let v = map.map.get(k).unwrap().clone();
            self.put(k.clone(), v);
        }
    }

    /// `merge(ObjectMap map)`
    pub fn merge(&mut self, map: &ObjectMap<K, V>) -> &mut Self
    where
        V: Clone,
    {
        self.put_all(map);
        self
    }

    /// Iterates through key/value pairs in order.
    pub fn each(&self, mut cons: impl FnMut(&K, &V)) {
        for (k, v) in self.entries() {
            cons(k, v);
        }
    }

    /// `copy()`: Java returns a plain `ObjectMap` copy (not overridden).
    pub fn copy(&self) -> ObjectMap<K, V>
    where
        V: Clone,
    {
        ObjectMap::from_map(&self.map)
    }

    /// `set(ObjectMap value)`: clear, then putAll.
    pub fn set(&mut self, value: &ObjectMap<K, V>)
    where
        V: Clone,
    {
        self.clear();
        self.put_all(value);
    }

    pub fn get_throw(&self, key: &K, error: impl FnOnce() -> String) -> &V {
        self.map.get_throw(key, error)
    }

    /// `get(K key, Prov<V> supplier)`
    pub fn get_or_insert_with(&mut self, key: K, supplier: impl FnOnce() -> V) -> &mut V {
        if !self.map.contains_key(&key) {
            self.put(key.clone(), supplier());
        }
        self.map.get_mut(&key).unwrap()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.map.get_mut(key)
    }

    /// `get(K key, V defaultValue)`
    pub fn get_or<'a>(&'a self, key: &K, default_value: &'a V) -> &'a V {
        self.map.get_or(key, default_value)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.keys.remove_value(key);
        self.map.remove(key)
    }

    pub fn remove_index(&mut self, index: i32) -> Option<V> {
        let key = self.keys.remove(index);
        self.map.remove(&key)
    }

    /// Changes the key `before` to `after` without changing its position in the order or its value.
    /// Returns false if `after` is already present or `before` is missing.
    pub fn alter(&mut self, before: &K, after: K) -> bool {
        if self.map.contains_key(&after) {
            return false;
        }
        let index = self.keys.index_of(before);
        if index == -1 {
            return false;
        }
        let v = self.map.remove(before).unwrap();
        self.map.put(after.clone(), v);
        self.keys.set(index, after);
        true
    }

    /// Changes the key at `index` to `after` without changing its position or value.
    pub fn alter_index(&mut self, index: i32, after: K) -> bool {
        if index < 0 || index >= self.size() || self.map.contains_key(&after) {
            return false;
        }
        let before = self.keys.get(index).clone();
        let v = self.map.remove(&before).unwrap();
        self.map.put(after.clone(), v);
        self.keys.set(index, after);
        true
    }

    pub fn not_empty(&self) -> bool {
        self.map.not_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn shrink(&mut self, maximum_capacity: i32) {
        self.map.shrink(maximum_capacity);
    }

    /// `clear(int maximumCapacity)`
    pub fn clear_to(&mut self, maximum_capacity: i32) {
        self.keys.clear();
        self.map.clear_to(maximum_capacity);
    }

    pub fn clear(&mut self) {
        self.keys.clear();
        self.map.clear();
    }

    pub fn contains_value(&self, value: &V, identity: bool) -> bool
    where
        V: PartialEq,
    {
        self.map.contains_value(value, identity)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Inherited `findKey`: table order.
    pub fn find_key(&self, value: &V, identity: bool) -> Option<&K>
    where
        V: PartialEq,
    {
        self.map.find_key(value, identity)
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        self.map.ensure_capacity(additional_capacity);
    }

    /// The keys in order (`orderedKeys()`).
    pub fn ordered_keys(&self) -> &Seq<K> {
        &self.keys
    }

    /// `orderedKeys()` for reordering (Java callers sort it in place). Only reorder: the keys must stay the same set.
    pub fn ordered_keys_mut(&mut self) -> &mut Seq<K> {
        &mut self.keys
    }

    /// Entries in insertion order.
    pub fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
        self.keys.iter().map(|k| (k, self.map.get(k).unwrap()))
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.keys.iter()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.keys.iter().map(|k| self.map.get(k).unwrap())
    }

    /// Calls `f` on each value in order, mutably.
    pub fn for_each_value_mut(&mut self, mut f: impl FnMut(&K, &mut V)) {
        for i in 0..self.keys.size() {
            let k = self.keys.get(i);
            f(k, self.map.get_mut(k).unwrap());
        }
    }

    /// `keys().toSeq()`
    pub fn keys_seq(&self) -> Seq<K> {
        let mut s = Seq::with_ordered_capacity(true, self.size());
        for k in self.keys.iter() {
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

    /// Iterates in order and removes the entries for which `f` returns true
    /// (Java `OrderedMapEntries.remove`: `map.remove(key); nextIndex--`).
    pub fn iterate_remove(&mut self, mut f: impl FnMut(&K, &mut V) -> bool) {
        let mut next_index = 0;
        while next_index < self.size() {
            let key = self.keys.get(next_index).clone();
            next_index += 1;
            if f(&key, self.map.get_mut(&key).unwrap()) {
                self.remove(&key);
                next_index -= 1;
            }
        }
    }

    /// `toString(String separator, boolean braces)` in key order.
    pub fn to_string_with(&self, separator: &str, braces: bool) -> String
    where
        K: fmt::Display,
        V: fmt::Display,
    {
        if self.size() == 0 {
            return if braces { "{}".into() } else { String::new() };
        }
        let mut buffer = String::with_capacity(32);
        if braces {
            buffer.push('{');
        }
        for (i, (k, v)) in self.entries().enumerate() {
            if i > 0 {
                buffer.push_str(separator);
            }
            buffer.push_str(&format!("{k}={v}"));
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

    /// The underlying `ObjectMap` (what a Java `ObjectMap` reference to this map would see).
    pub fn as_object_map(&self) -> &ObjectMap<K, V> {
        &self.map
    }
}

impl<K: JavaHash + PartialEq, V: JavaHash> JavaHash for OrderedMap<K, V> {
    fn java_hash(&self) -> i32 {
        self.map.java_hash()
    }
}

impl<K: JavaHash + PartialEq, V: PartialEq> PartialEq for OrderedMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.map == other.map
    }
}

impl<K: JavaHash + PartialEq + Clone + fmt::Display, V: fmt::Display> fmt::Display for OrderedMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_string_with(", ", true))
    }
}

impl<K: JavaHash + PartialEq + Clone + fmt::Debug, V: fmt::Debug> fmt::Debug for OrderedMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entries()).finish()
    }
}
