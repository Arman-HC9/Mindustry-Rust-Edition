//! Shared open-addressing core of Arc's hash collections (ObjectMap, ObjectSet, ObjectIntMap,
//! ObjectFloatMap, IntMap, IntSet, IntIntMap, IntFloatMap, LongMap, OrderedMap, OrderedSet).
//!
//! It reproduces the Java implementation exactly: Fibonacci hashing (`hash * 0x9E3779B97F4A7C15 >>> shift`),
//! linear probing, backward-shift deletion, `tableSize`, load-factor thresholds and resize policy, so
//! iteration order (table order) is identical to Java's for equal hash codes.

use std::marker::PhantomData;

/// How a key is turned into the 64-bit value that Fibonacci hashing multiplies.
pub trait Placer<K> {
    fn place_value(key: &K) -> i64;
}

/// Object keys (ObjectMap, ObjectSet, ...): `hashCode()` promoted to long.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjPlacer;
impl<K: crate::rt::java::JavaHash> Placer<K> for ObjPlacer {
    #[inline]
    fn place_value(key: &K) -> i64 {
        key.java_hash() as i64
    }
}

/// int keys (IntMap, IntSet, ...): the int itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct IntPlacer;
impl Placer<i32> for IntPlacer {
    #[inline]
    fn place_value(key: &i32) -> i64 {
        *key as i64
    }
}

/// long keys (LongMap): `item ^ item >>> 32`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LongPlacer;
impl Placer<i64> for LongPlacer {
    #[inline]
    fn place_value(key: &i64) -> i64 {
        *key ^ crate::rt::java::lushr(*key, 32)
    }
}

/// `ObjectSet.tableSize(int capacity, float loadFactor)`
pub fn table_size(capacity: i32, load_factor: f32) -> i32 {
    if capacity < 0 {
        panic!("IllegalArgumentException: capacity must be >= 0: {capacity}");
    }
    let ts = crate::math::mathf::Mathf::next_power_of_two(std::cmp::max(
        2,
        libm::ceil((capacity as f32 / load_factor) as f64) as i32,
    ));
    if ts > 1 << 30 {
        panic!("IllegalArgumentException: The required capacity is too large: {capacity}");
    }
    ts
}

pub struct HashTable<K, V, P> {
    pub size: i32,
    /// Entries stored outside the table that still count toward Java's `size` (the zero key of
    /// IntMap/IntSet/LongMap...). Used in the resize threshold checks exactly like Java.
    pub extra: i32,
    pub slots: Vec<Option<(K, V)>>,
    pub load_factor: f32,
    pub threshold: i32,
    pub shift: i32,
    pub mask: i32,
    _p: PhantomData<P>,
}

impl<K: Clone, V: Clone, P> Clone for HashTable<K, V, P> {
    fn clone(&self) -> Self {
        HashTable {
            size: self.size,
            extra: self.extra,
            slots: self.slots.clone(),
            load_factor: self.load_factor,
            threshold: self.threshold,
            shift: self.shift,
            mask: self.mask,
            _p: PhantomData,
        }
    }
}

impl<K: PartialEq, V, P: Placer<K>> HashTable<K, V, P> {
    pub fn new(initial_capacity: i32, load_factor: f32) -> Self {
        if load_factor <= 0.0 || load_factor >= 1.0 {
            panic!("IllegalArgumentException: loadFactor must be > 0 and < 1: {load_factor}");
        }
        let ts = table_size(initial_capacity, load_factor);
        let mut slots = Vec::with_capacity(ts as usize);
        slots.resize_with(ts as usize, || None);
        let mask = ts - 1;
        HashTable {
            size: 0,
            extra: 0,
            slots,
            load_factor,
            threshold: (ts as f32 * load_factor) as i32,
            shift: (mask as i64 as u64).leading_zeros() as i32,
            mask,
            _p: PhantomData,
        }
    }

    /// Copy constructor: `new X(map)` keeps the same table layout.
    pub fn copy_from(other: &Self) -> Self
    where
        K: Clone,
        V: Clone,
    {
        let mut t = Self::new((other.slots.len() as f32 * other.load_factor) as i32, other.load_factor);
        // Java uses System.arraycopy; tables have the same length because tableSize round-trips.
        if t.slots.len() == other.slots.len() {
            t.slots.clone_from_slice(&other.slots);
            t.size = other.size;
            t.extra = other.extra;
        } else {
            for (k, v) in other.slots.iter().flatten() {
                t.put(k.clone(), v.clone());
            }
        }
        t
    }

    #[inline]
    pub fn capacity(&self) -> i32 {
        self.slots.len() as i32
    }

    #[inline]
    pub fn place(&self, item: &K) -> i32 {
        crate::rt::java::lushr(P::place_value(item).wrapping_mul(0x9E3779B97F4A7C15u64 as i64), self.shift) as i32
    }

    /// Returns the index of the key if found, else `-(index + 1)` for the next empty index.
    pub fn locate_key(&self, key: &K) -> i32 {
        let mut i = self.place(key);
        loop {
            match &self.slots[i as usize] {
                None => return -(i + 1),
                Some((other, _)) if other == key => return i,
                _ => {}
            }
            i = (i + 1) & self.mask;
        }
    }

    /// Returns the old value if the key was present.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        let i = self.locate_key(&key);
        if i >= 0 {
            let slot = self.slots[i as usize].as_mut().unwrap();
            return Some(std::mem::replace(&mut slot.1, value));
        }
        let i = -(i + 1);
        self.slots[i as usize] = Some((key, value));
        self.size += 1;
        if self.size + self.extra >= self.threshold {
            self.resize(self.capacity() << 1);
        }
        None
    }

    /// Inserts only if missing. Returns a reference to the existing value if present.
    pub fn put_missing(&mut self, key: K, value: V) -> Option<&mut V> {
        let i = self.locate_key(&key);
        if i >= 0 {
            return Some(&mut self.slots[i as usize].as_mut().unwrap().1);
        }
        let i = -(i + 1);
        self.slots[i as usize] = Some((key, value));
        self.size += 1;
        if self.size + self.extra >= self.threshold {
            self.resize(self.capacity() << 1);
        }
        None
    }

    fn put_resize(&mut self, key: K, value: V) {
        let mut i = self.place(&key);
        loop {
            if self.slots[i as usize].is_none() {
                self.slots[i as usize] = Some((key, value));
                return;
            }
            i = (i + 1) & self.mask;
        }
    }

    /// Java `get(key, Prov)` pattern: inserts the supplied value when missing (same placement as `put`).
    pub fn get_or_insert_with(&mut self, key: K, supplier: impl FnOnce() -> V) -> &mut V
    where
        K: Clone,
    {
        let mut i = self.locate_key(&key);
        if i < 0 {
            self.put(key.clone(), supplier());
            i = self.locate_key(&key);
        }
        &mut self.slots[i as usize].as_mut().unwrap().1
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let i = self.locate_key(key);
        if i < 0 { None } else { self.slots[i as usize].as_ref().map(|s| &s.1) }
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let i = self.locate_key(key);
        if i < 0 { None } else { self.slots[i as usize].as_mut().map(|s| &mut s.1) }
    }

    pub fn get_key(&self, key: &K) -> Option<&K> {
        let i = self.locate_key(key);
        if i < 0 { None } else { self.slots[i as usize].as_ref().map(|s| &s.0) }
    }

    /// Removes the entry at table index `i` with backward-shift deletion. Returns the final emptied index
    /// (Java iterators compare it with `currentIndex`) and the removed entry.
    pub fn remove_at(&mut self, mut i: i32) -> (i32, (K, V)) {
        let removed = self.slots[i as usize].take().unwrap();
        let mask = self.mask;
        let mut next = (i + 1) & mask;
        while let Some((key, _)) = &self.slots[next as usize] {
            let placement = self.place(key);
            if ((next - placement) & mask) > ((i - placement) & mask) {
                self.slots[i as usize] = self.slots[next as usize].take();
                i = next;
            }
            next = (next + 1) & mask;
        }
        self.slots[i as usize] = None;
        self.size -= 1;
        (i, removed)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.locate_key(key);
        if i < 0 {
            return None;
        }
        Some(self.remove_at(i).1 .1)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.locate_key(key) >= 0
    }

    pub fn shrink(&mut self, mut maximum_capacity: i32) {
        if maximum_capacity < 0 {
            panic!("IllegalArgumentException: maximumCapacity must be >= 0: {maximum_capacity}");
        }
        if self.size + self.extra > maximum_capacity {
            maximum_capacity = self.size + self.extra;
        }
        let ts = table_size(maximum_capacity, self.load_factor);
        if self.capacity() > ts {
            self.resize(ts);
        }
    }

    pub fn clear_to(&mut self, maximum_capacity: i32) {
        let ts = table_size(maximum_capacity, self.load_factor);
        if self.capacity() <= ts {
            self.clear();
            return;
        }
        self.size = 0;
        self.slots.iter_mut().for_each(|s| *s = None);
        self.resize(ts);
    }

    pub fn clear(&mut self) {
        if self.size == 0 {
            return;
        }
        self.size = 0;
        self.slots.iter_mut().for_each(|s| *s = None);
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        let ts = table_size(self.size + self.extra + additional_capacity, self.load_factor);
        if self.capacity() < ts {
            self.resize(ts);
        }
    }

    pub fn resize(&mut self, new_size: i32) {
        self.threshold = (new_size as f32 * self.load_factor) as i32;
        self.mask = new_size - 1;
        self.shift = (self.mask as i64 as u64).leading_zeros() as i32;
        let mut fresh = Vec::with_capacity(new_size as usize);
        fresh.resize_with(new_size as usize, || None);
        let old = std::mem::replace(&mut self.slots, fresh);
        if self.size > 0 {
            for (k, v) in old.into_iter().flatten() {
                self.put_resize(k, v);
            }
        }
    }

    /// Iterates entries in table order (Java iteration order).
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.slots.iter().filter_map(|s| s.as_ref().map(|(k, v)| (k, v)))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.slots.iter_mut().filter_map(|s| s.as_mut().map(|(k, v)| (&*k, v)))
    }

    /// Emulates a Java iterator loop calling `iterator.remove()` when `f` returns true,
    /// including its `--nextIndex` behaviour after a backward shift.
    pub fn iterate_remove(&mut self, mut f: impl FnMut(&K, &mut V) -> bool) {
        let mut next_index: i32 = -1;
        let find_next = |t: &Self, mut ni: i32| -> i32 {
            loop {
                ni += 1;
                if ni >= t.capacity() || t.slots[ni as usize].is_some() {
                    return ni;
                }
            }
        };
        next_index = find_next(self, next_index);
        while next_index < self.capacity() {
            let current = next_index;
            let remove = {
                let (k, v) = self.slots[current as usize].as_mut().unwrap();
                f(k, v)
            };
            next_index = find_next(self, next_index);
            if remove {
                let (i, _) = self.remove_at(current);
                if i != current {
                    next_index -= 1;
                }
                // Java re-checks hasNext lazily via findNextIndex only on next(); the slot at
                // nextIndex may now be empty after a shift, so skip forward from the adjusted index.
                if next_index < self.capacity() && self.slots[next_index as usize].is_none() {
                    next_index = find_next(self, next_index);
                }
            }
        }
    }
}
