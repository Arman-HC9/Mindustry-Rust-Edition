//! Shared core of the primitive-keyed maps and sets of `arc.struct` (IntMap, LongMap, IntIntMap,
//! IntFloatMap, IntSet). In Java the key 0 marks an empty slot, so the entry with key 0 is kept
//! outside the table (`hasZeroValue`/`zeroValue`) and comes first when iterating; the other
//! entries follow table order. `HashTable::extra` makes that entry count toward `size` in the
//! resize threshold checks, as in Java.

use super::hash_table::{HashTable, Placer};

pub struct PrimKeyMap<K, V, P> {
    pub(crate) table: HashTable<K, V, P>,
    pub(crate) zero_value: Option<V>,
}

impl<K: Clone, V: Clone, P> Clone for PrimKeyMap<K, V, P>
where
    HashTable<K, V, P>: Clone,
{
    fn clone(&self) -> Self {
        PrimKeyMap { table: self.table.clone(), zero_value: self.zero_value.clone() }
    }
}

impl<K: Copy + PartialEq + Default, V, P: Placer<K>> Default for PrimKeyMap<K, V, P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Copy + PartialEq + Default, V, P: Placer<K>> PrimKeyMap<K, V, P> {
    /// Initial capacity 51, load factor 0.8.
    pub fn new() -> Self {
        Self::with_capacity_load(51, 0.8)
    }

    pub fn with_capacity(initial_capacity: i32) -> Self {
        Self::with_capacity_load(initial_capacity, 0.8)
    }

    pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
        PrimKeyMap { table: HashTable::new(initial_capacity, load_factor), zero_value: None }
    }

    /// Copy constructor (same table layout as the source).
    pub fn from_map(map: &Self) -> Self
    where
        K: Clone,
        V: Clone,
    {
        PrimKeyMap { table: HashTable::copy_from(&map.table), zero_value: map.zero_value.clone() }
    }

    #[inline]
    fn is_zero(key: K) -> bool {
        key == K::default()
    }

    /// Java field `size` (includes the zero key).
    #[inline]
    pub fn size(&self) -> i32 {
        self.table.size + self.table.extra
    }

    fn set_zero(&mut self, v: Option<V>) {
        self.zero_value = v;
        self.table.extra = self.zero_value.is_some() as i32;
    }

    /// Puts the value, returning the previous one.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if Self::is_zero(key) {
            let old = self.zero_value.take();
            self.set_zero(Some(value));
            return old;
        }
        self.table.put(key, value)
    }

    /// Puts only if missing; returns the existing value otherwise (None when inserted).
    pub fn put_missing(&mut self, key: K, value: V) -> Option<&mut V> {
        if Self::is_zero(key) {
            if self.zero_value.is_none() {
                self.set_zero(Some(value));
                return None;
            }
            return self.zero_value.as_mut();
        }
        self.table.put_missing(key, value)
    }

    /// `putAll`: ensureCapacity, zero key first, then the source table in slot order.
    pub fn put_all(&mut self, map: &Self)
    where
        V: Clone,
    {
        self.ensure_capacity(map.size());
        if let Some(z) = &map.zero_value {
            self.put(K::default(), z.clone());
        }
        for (k, v) in map.table.iter() {
            self.put(*k, v.clone());
        }
    }

    pub fn get(&self, key: K) -> Option<&V> {
        if Self::is_zero(key) {
            return self.zero_value.as_ref();
        }
        self.table.get(&key)
    }

    pub fn get_mut(&mut self, key: K) -> Option<&mut V> {
        if Self::is_zero(key) {
            return self.zero_value.as_mut();
        }
        self.table.get_mut(&key)
    }

    /// `get(key, Prov<V> defaultValue)`: inserts the supplied value if missing.
    pub fn get_or_insert_with(&mut self, key: K, default_value: impl FnOnce() -> V) -> &mut V {
        if self.get(key).is_none() {
            self.put(key, default_value());
        }
        self.get_mut(key).unwrap()
    }

    pub fn remove(&mut self, key: K) -> Option<V> {
        if Self::is_zero(key) {
            let old = self.zero_value.take();
            self.set_zero(None);
            return old;
        }
        self.table.remove(&key)
    }

    pub fn contains_key(&self, key: K) -> bool {
        if Self::is_zero(key) {
            return self.zero_value.is_some();
        }
        self.table.contains_key(&key)
    }

    pub fn not_empty(&self) -> bool {
        self.size() > 0
    }

    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }

    /// Reduces the size of the backing arrays to be the specified capacity / loadFactor, or less.
    pub fn shrink(&mut self, maximum_capacity: i32) {
        if maximum_capacity < 0 {
            panic!("IllegalArgumentException: maximumCapacity must be >= 0: {maximum_capacity}");
        }
        self.table.shrink(maximum_capacity);
    }

    /// `clear(int maximumCapacity)`
    pub fn clear_to(&mut self, maximum_capacity: i32) {
        self.set_zero(None);
        self.table.clear_to(maximum_capacity);
    }

    pub fn clear(&mut self) {
        if self.size() == 0 {
            return;
        }
        self.table.clear();
        self.set_zero(None);
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        self.table.ensure_capacity(additional_capacity);
    }

    /// Entries in Java iteration order (zero key first, then slot order).
    pub fn entries(&self) -> impl Iterator<Item = (K, &V)> {
        self.zero_value.iter().map(|v| (K::default(), v)).chain(self.table.iter().map(|(k, v)| (*k, v)))
    }

    pub fn entries_mut(&mut self) -> impl Iterator<Item = (K, &mut V)> {
        self.zero_value.iter_mut().map(|v| (K::default(), v)).chain(self.table.iter_mut().map(|(k, v)| (*k, v)))
    }

    pub fn keys(&self) -> impl Iterator<Item = K> + '_ {
        self.entries().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.entries().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.entries_mut().map(|(_, v)| v)
    }

    /// Iterates like Java's iterator and calls `remove()` whenever `f` returns true.
    pub fn iterate_remove(&mut self, mut f: impl FnMut(K, &mut V) -> bool) {
        if let Some(z) = self.zero_value.as_mut() {
            if f(K::default(), z) {
                self.set_zero(None);
            }
        }
        self.table.iterate_remove(|k, v| f(*k, v));
    }

    /// Entries in `toString` order: zero key first, then the table from the last slot down.
    pub fn entries_rev(&self) -> impl Iterator<Item = (K, &V)> {
        self.zero_value
            .iter()
            .map(|v| (K::default(), v))
            .chain(self.table.slots.iter().rev().flatten().map(|(k, v)| (*k, v)))
    }

    /// Java `toString()`: "[k=v, ...]" in `entries_rev` order, `fmt` renders one entry.
    pub fn java_to_string_with(&self, mut fmt: impl FnMut(K, &V) -> String) -> String {
        if self.size() == 0 {
            return "[]".into();
        }
        let parts: Vec<String> = self.entries_rev().map(|(k, v)| fmt(k, v)).collect();
        format!("[{}]", parts.join(", "))
    }

    /// Java `equals`: same size, same zero entry, and every table entry found in `other`.
    pub fn equals_by(&self, other: &Self, mut eq: impl FnMut(&V, &V) -> bool) -> bool {
        if other.size() != self.size() {
            return false;
        }
        match (&self.zero_value, &other.zero_value) {
            (None, None) => {}
            (Some(a), Some(b)) => {
                if !eq(a, b) {
                    return false;
                }
            }
            _ => return false,
        }
        self.table.iter().all(|(k, v)| other.table.get(k).is_some_and(|o| eq(v, o)))
    }

    /// Searches values from the last slot down (zero entry first), as Java's `findKey`/`containsValue`.
    pub fn find_key_by(&self, mut pred: impl FnMut(&V) -> bool) -> Option<K> {
        if let Some(z) = &self.zero_value {
            if pred(z) {
                return Some(K::default());
            }
        }
        self.table.slots.iter().rev().flatten().find(|(_, v)| pred(v)).map(|(k, _)| *k)
    }
}
