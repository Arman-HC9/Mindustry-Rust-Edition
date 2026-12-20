// port of: Arc-160.8/arc-core/src/arc/struct/OrderedSet.java

//! An `ObjectSet` that also keeps its items in a `Seq`, in insertion order. Iteration and every
//! method that iterates in Java (`each`, `find`, `select`, `to_seq`, `to_string`) follows that order.

use std::fmt;

use super::object_set::ObjectSet;
use super::seq::Seq;
use crate::rt::java::JavaHash;

pub struct OrderedSet<T> {
    pub(crate) set: ObjectSet<T>,
    pub(crate) items: Seq<T>,
}

impl<T: Clone> Clone for OrderedSet<T> {
    fn clone(&self) -> Self {
        OrderedSet { set: self.set.clone(), items: self.items.clone() }
    }
}

impl<T: JavaHash + PartialEq + Clone> Default for OrderedSet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: JavaHash + PartialEq + Clone> OrderedSet<T> {
    pub fn new() -> Self {
        OrderedSet { set: ObjectSet::new(), items: Seq::new() }
    }

    pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
        OrderedSet {
            set: ObjectSet::with_capacity_load(initial_capacity, load_factor),
            items: Seq::with_capacity(initial_capacity),
        }
    }

    pub fn with_capacity(initial_capacity: i32) -> Self {
        OrderedSet { set: ObjectSet::with_capacity(initial_capacity), items: Seq::with_capacity(initial_capacity) }
    }

    /// Copy constructor.
    pub fn from_set(set: &OrderedSet<T>) -> Self {
        OrderedSet { set: ObjectSet::from_set(&set.set), items: set.items.copy() }
    }

    /// Java field `size`.
    #[inline]
    pub fn size(&self) -> i32 {
        self.set.size()
    }

    /// Adds at the end; returns false if already present.
    pub fn add(&mut self, key: T) -> bool {
        if !self.set.add(key.clone()) {
            return false;
        }
        self.items.add(key);
        true
    }

    /// `add(T key, int index)`: inserts at `index`, or moves an existing key there (returning false).
    /// Java looks the existing key up by identity (and fails if only an equal object is found);
    /// Rust has no identity for values, so equality is used.
    pub fn add_at(&mut self, key: T, index: i32) -> bool {
        if !self.set.add(key.clone()) {
            let old_index = self.items.index_of(&key);
            if old_index != index {
                let v = self.items.remove(old_index);
                self.items.insert(index, v);
            }
            return false;
        }
        self.items.insert(index, key);
        true
    }

    /// `addAll(OrderedSet set)`: in the source order.
    pub fn add_all_ordered(&mut self, set: &OrderedSet<T>) {
        self.ensure_capacity(set.size());
        for k in set.items.iter() {
            self.add(k.clone());
        }
    }

    /// Inherited `addAll(ObjectSet set)`: source table order.
    pub fn add_all(&mut self, set: &ObjectSet<T>) {
        self.ensure_capacity(set.size());
        for k in set.iter() {
            self.add(k.clone());
        }
    }

    /// Inherited `addAll(Seq array)`.
    pub fn add_all_seq(&mut self, array: &Seq<T>) {
        self.add_all_slice(&array.items, 0, array.size());
    }

    /// Inherited `addAll(T... array)`; returns true if the size changed.
    pub fn add_all_array(&mut self, array: &[T]) -> bool {
        self.add_all_slice(array, 0, array.len() as i32)
    }

    /// Inherited `addAll(T[] array, int offset, int length)`.
    pub fn add_all_slice(&mut self, array: &[T], offset: i32, length: i32) -> bool {
        self.ensure_capacity(length);
        let old_size = self.size();
        for i in offset..offset + length {
            self.add(array[i as usize].clone());
        }
        old_size != self.size()
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) {
        self.set.ensure_capacity(additional_capacity);
        self.items.ensure_capacity(additional_capacity);
    }

    pub fn remove(&mut self, key: &T) -> bool {
        if !self.set.remove(key) {
            return false;
        }
        self.items.remove_value(key);
        true
    }

    pub fn remove_index(&mut self, index: i32) -> T {
        let key = self.items.remove(index);
        self.set.remove(&key);
        key
    }

    /// Replaces `before` by `after` at the same position.
    pub fn alter(&mut self, before: &T, after: T) -> bool {
        if self.contains(&after) {
            return false;
        }
        if !self.set.remove(before) {
            return false;
        }
        self.set.add(after.clone());
        let idx = self.items.index_of(before);
        self.items.set(idx, after);
        true
    }

    pub fn alter_index(&mut self, index: i32, after: T) -> bool {
        if index < 0 || index >= self.size() || self.contains(&after) {
            return false;
        }
        let before = self.items.get(index).clone();
        self.set.remove(&before);
        self.set.add(after.clone());
        self.items.set(index, after);
        true
    }

    /// `clear(int maximumCapacity)`
    pub fn clear_to(&mut self, maximum_capacity: i32) {
        self.items.clear();
        self.set.clear_to(maximum_capacity);
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.set.clear();
    }

    pub fn shrink(&mut self, maximum_capacity: i32) {
        self.set.shrink(maximum_capacity);
    }

    pub fn contains(&self, key: &T) -> bool {
        self.set.contains(key)
    }

    pub fn get(&self, key: &T) -> Option<&T> {
        self.set.get(key)
    }

    pub fn not_empty(&self) -> bool {
        self.size() > 0
    }

    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }

    pub fn any(&self) -> bool {
        self.size() > 0
    }

    /// The items in order (`orderedItems()`).
    pub fn ordered_items(&self) -> &Seq<T> {
        &self.items
    }

    /// The items in order, mutable (Java `orderedItems()` returns the live array).
    pub fn ordered_items_mut(&mut self) -> &mut Seq<T> {
        &mut self.items
    }

    pub fn first(&self) -> &T {
        self.items.first()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    pub fn each(&self, mut cons: impl FnMut(&T)) {
        for t in self.items.iter() {
            cons(t);
        }
    }

    pub fn find(&self, mut predicate: impl FnMut(&T) -> bool) -> Option<&T> {
        self.items.iter().find(|t| predicate(t))
    }

    /// `select`: a plain `ObjectSet` of matching items, added in order.
    pub fn select(&self, mut predicate: impl FnMut(&T) -> bool) -> ObjectSet<T> {
        let mut arr = ObjectSet::new();
        for t in self.items.iter() {
            if predicate(t) {
                arr.add(t.clone());
            }
        }
        arr
    }

    /// `toSeq()`
    pub fn to_seq(&self) -> Seq<T> {
        let mut s = Seq::with_ordered_capacity(true, self.size());
        for t in self.items.iter() {
            s.add(t.clone());
        }
        s
    }

    /// Iterates in order and removes the items for which `f` returns true
    /// (Java iterator `remove`: `nextIndex--; removeIndex(nextIndex)`).
    pub fn iterate_remove(&mut self, mut f: impl FnMut(&T) -> bool) {
        let mut next_index = 0;
        while next_index < self.size() {
            let remove = f(self.items.get(next_index));
            next_index += 1;
            if remove {
                next_index -= 1;
                self.remove_index(next_index);
            }
        }
    }

    /// `toString(String separator)`
    pub fn to_string_sep(&self, separator: &str) -> String
    where
        T: fmt::Display,
    {
        self.items.to_string_sep(separator)
    }

    /// The underlying `ObjectSet`.
    pub fn as_object_set(&self) -> &ObjectSet<T> {
        &self.set
    }
}

impl<T: JavaHash> JavaHash for OrderedSet<T> {
    fn java_hash(&self) -> i32 {
        let mut h = self.items.size();
        for t in self.items.iter() {
            h = h.wrapping_add(t.java_hash());
        }
        h
    }
}

impl<T: JavaHash + PartialEq + Clone> PartialEq for OrderedSet<T> {
    fn eq(&self, other: &Self) -> bool {
        other.size() == self.size() && self.items.iter().all(|t| other.contains(t))
    }
}

impl<T: fmt::Display> fmt::Display for OrderedSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.items.iter().map(|t| t.to_string()).collect();
        write!(f, "{{{}}}", parts.join(", "))
    }
}

impl<T: fmt::Debug> fmt::Debug for OrderedSet<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.items.iter()).finish()
    }
}

impl<T: JavaHash + PartialEq + Clone> crate::util::eachable::Eachable<T> for OrderedSet<T> {
    fn each(&self, cons: &mut dyn FnMut(&T)) {
        for t in self.items.iter() {
            cons(t);
        }
    }
}
