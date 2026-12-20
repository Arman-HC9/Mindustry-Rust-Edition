// port of: Arc-160.8/arc-core/src/arc/struct/ArrayMap.java

//! An ordered or unordered map of objects backed by parallel key and value arrays. Lookups scan
//! linearly (from the end for `get`/`contains_key`, from the start for `index_of_key`), which is
//! fast for small maps. Unordered removal moves the last entry into the hole, as in Java.

use std::fmt;

use crate::math::mathf::Mathf;
use crate::rt::java::JavaHash;

#[derive(Clone, Debug)]
pub struct ArrayMap<K, V> {
    pub keys: Vec<K>,
    pub values: Vec<V>,
    pub ordered: bool,
}

impl<K: PartialEq, V> Default for ArrayMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: PartialEq, V> ArrayMap<K, V> {
    /// Creates an ordered map with a capacity of 16.
    pub fn new() -> Self {
        Self::with_ordered_capacity(true, 16)
    }

    pub fn with_capacity(capacity: i32) -> Self {
        Self::with_ordered_capacity(true, capacity)
    }

    pub fn with_ordered_capacity(ordered: bool, capacity: i32) -> Self {
        ArrayMap { keys: Vec::with_capacity(capacity as usize), values: Vec::with_capacity(capacity as usize), ordered }
    }

    /// `ArrayMap(Class keyArrayType, Class valueArrayType)`: unordered, capacity 16.
    pub fn new_unordered() -> Self {
        Self::with_ordered_capacity(false, 16)
    }

    /// Copy constructor.
    pub fn from_map(array: &ArrayMap<K, V>) -> Self
    where
        K: Clone,
        V: Clone,
    {
        ArrayMap { keys: array.keys.clone(), values: array.values.clone(), ordered: array.ordered }
    }

    /// Java field `size`.
    #[inline]
    pub fn size(&self) -> i32 {
        self.keys.len() as i32
    }

    /// Puts the entry (replacing the value of an existing key) and returns its index.
    pub fn put(&mut self, key: K, value: V) -> i32 {
        let index = self.index_of_key(&key);
        if index == -1 {
            self.keys.push(key);
            self.values.push(value);
            return self.size() - 1;
        }
        self.keys[index as usize] = key;
        self.values[index as usize] = value;
        index
    }

    /// `put(K key, V value, int index)`: removes an existing entry for the key, then inserts at `index`.
    pub fn put_at(&mut self, key: K, value: V, index: i32) -> i32 {
        let existing_index = self.index_of_key(&key);
        if existing_index != -1 {
            self.remove_index(existing_index);
        }
        self.keys.insert(index as usize, key);
        self.values.insert(index as usize, value);
        index
    }

    pub fn put_all(&mut self, map: &ArrayMap<K, V>)
    where
        K: Clone,
        V: Clone,
    {
        self.put_all_range(map, 0, map.size());
    }

    /// Appends the entries without checking for existing keys (as in Java).
    pub fn put_all_range(&mut self, map: &ArrayMap<K, V>, offset: i32, length: i32)
    where
        K: Clone,
        V: Clone,
    {
        if offset + length > map.size() {
            panic!("IllegalArgumentException: offset + length must be <= size: {} + {} <= {}", offset, length, map.size());
        }
        let r = offset as usize..(offset + length) as usize;
        self.keys.extend_from_slice(&map.keys[r.clone()]);
        self.values.extend_from_slice(&map.values[r]);
    }

    /// Returns the value for the key (searching from the end), or None.
    pub fn get(&self, key: &K) -> Option<&V> {
        (0..self.keys.len()).rev().find(|&i| self.keys[i] == *key).map(|i| &self.values[i])
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let i = (0..self.keys.len()).rev().find(|&i| self.keys[i] == *key)?;
        Some(&mut self.values[i])
    }

    /// Returns the key for the specified value (searching from the end), or None.
    pub fn get_key(&self, value: &V, _identity: bool) -> Option<&K>
    where
        V: PartialEq,
    {
        (0..self.values.len()).rev().find(|&i| self.values[i] == *value).map(|i| &self.keys[i])
    }

    fn check(&self, index: i32) {
        if index >= self.size() {
            panic!("IndexOutOfBoundsException: {index}");
        }
    }

    pub fn get_key_at(&self, index: i32) -> &K {
        self.check(index);
        &self.keys[index as usize]
    }

    pub fn get_value_at(&self, index: i32) -> &V {
        self.check(index);
        &self.values[index as usize]
    }

    pub fn first_key(&self) -> &K {
        if self.keys.is_empty() {
            panic!("IllegalStateException: Map is empty.");
        }
        &self.keys[0]
    }

    pub fn first_value(&self) -> &V {
        if self.keys.is_empty() {
            panic!("IllegalStateException: Map is empty.");
        }
        &self.values[0]
    }

    pub fn set_key(&mut self, index: i32, key: K) {
        self.check(index);
        self.keys[index as usize] = key;
    }

    pub fn set_value(&mut self, index: i32, value: V) {
        self.check(index);
        self.values[index as usize] = value;
    }

    /// Inserts at `index`; unordered maps move the entry at `index` to the end instead of shifting.
    pub fn insert(&mut self, index: i32, key: K, value: V) {
        if index > self.size() {
            panic!("IndexOutOfBoundsException: {index}");
        }
        let i = index as usize;
        if self.ordered || i == self.keys.len() {
            self.keys.insert(i, key);
            self.values.insert(i, value);
        } else {
            let old_key = std::mem::replace(&mut self.keys[i], key);
            let old_value = std::mem::replace(&mut self.values[i], value);
            self.keys.push(old_key);
            self.values.push(old_value);
        }
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.keys.iter().rev().any(|k| k == key)
    }

    pub fn contains_value(&self, value: &V, _identity: bool) -> bool
    where
        V: PartialEq,
    {
        self.values.iter().rev().any(|v| v == value)
    }

    pub fn index_of_key(&self, key: &K) -> i32 {
        self.keys.iter().position(|k| k == key).map_or(-1, |i| i as i32)
    }

    pub fn index_of_value(&self, value: &V, _identity: bool) -> i32
    where
        V: PartialEq,
    {
        self.values.iter().position(|v| v == value).map_or(-1, |i| i as i32)
    }

    pub fn remove_key(&mut self, key: &K) -> Option<V> {
        let i = self.index_of_key(key);
        if i == -1 {
            return None;
        }
        Some(self.remove_index(i).1)
    }

    pub fn remove_value(&mut self, value: &V, identity: bool) -> bool
    where
        V: PartialEq,
    {
        let i = self.index_of_value(value, identity);
        if i == -1 {
            return false;
        }
        self.remove_index(i);
        true
    }

    /// Removes and returns the entry at the specified index.
    pub fn remove_index(&mut self, index: i32) -> (K, V) {
        self.check(index);
        let i = index as usize;
        if self.ordered {
            (self.keys.remove(i), self.values.remove(i))
        } else {
            (self.keys.swap_remove(i), self.values.swap_remove(i))
        }
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Returns the last key.
    pub fn peek_key(&self) -> &K {
        self.keys.last().expect("ArrayIndexOutOfBoundsException: -1")
    }

    /// Returns the last value.
    pub fn peek_value(&self) -> &V {
        self.values.last().expect("ArrayIndexOutOfBoundsException: -1")
    }

    /// `clear(int maximumCapacity)`
    pub fn clear_to(&mut self, maximum_capacity: i32) {
        self.clear();
        self.keys.shrink_to(maximum_capacity as usize);
        self.values.shrink_to(maximum_capacity as usize);
    }

    pub fn clear(&mut self) {
        self.keys.clear();
        self.values.clear();
    }

    pub fn shrink(&mut self) {
        self.keys.shrink_to_fit();
        self.values.shrink_to_fit();
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        if additional_capacity < 0 {
            panic!("IllegalArgumentException: additionalCapacity must be >= 0: {additional_capacity}");
        }
        self.keys.reserve(additional_capacity as usize);
        self.values.reserve(additional_capacity as usize);
    }

    pub fn reverse(&mut self) {
        self.keys.reverse();
        self.values.reverse();
    }

    /// Shuffles with `Mathf.random` (same draws as Java).
    pub fn shuffle(&mut self) {
        for i in (0..self.keys.len()).rev() {
            let ii = Mathf::random_int(i as i32) as usize;
            self.keys.swap(i, ii);
            self.values.swap(i, ii);
        }
    }

    /// Reduces the size to `new_size` (no-op if already smaller).
    pub fn truncate(&mut self, new_size: i32) {
        if self.size() <= new_size {
            return;
        }
        self.keys.truncate(new_size as usize);
        self.values.truncate(new_size as usize);
    }

    /// Entries in array order.
    pub fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
        self.keys.iter().zip(self.values.iter())
    }

    pub fn entries_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.keys.iter().zip(self.values.iter_mut())
    }

    /// Iterates in order and removes the entries for which `f` returns true
    /// (Java iterator `remove`: `index--; removeIndex(index)`).
    pub fn iterate_remove(&mut self, mut f: impl FnMut(&K, &mut V) -> bool) {
        let mut index = 0usize;
        while index < self.keys.len() {
            let remove = f(&self.keys[index], &mut self.values[index]);
            index += 1;
            if remove {
                index -= 1;
                self.remove_index(index as i32);
            }
        }
    }
}

impl<K: JavaHash, V: JavaHash> JavaHash for ArrayMap<K, V> {
    fn java_hash(&self) -> i32 {
        let mut h: i32 = 0;
        for (k, v) in self.keys.iter().zip(self.values.iter()) {
            h = h.wrapping_add(k.java_hash().wrapping_mul(31));
            h = h.wrapping_add(v.java_hash());
        }
        h
    }
}

impl<K: PartialEq, V: PartialEq> PartialEq for ArrayMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        other.size() == self.size() && self.entries().all(|(k, v)| other.get(k) == Some(v))
    }
}

impl<K: fmt::Display, V: fmt::Display> fmt::Display for ArrayMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.keys.iter().zip(self.values.iter()).map(|(k, v)| format!("{k}={v}")).collect();
        write!(f, "{{{}}}", parts.join(", "))
    }
}
