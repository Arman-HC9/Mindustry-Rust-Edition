// port of: Arc-160.8/arc-core/src/arc/struct/Seq.java

//! A resizable, ordered or unordered array of objects. If unordered, this class avoids a memory copy when removing
//! elements (the last element is moved to the removed element's position).
//!
//! Port notes:
//! - `items` holds exactly `size` elements (Java's trailing `null` slots do not exist); `size()` is `items.len()`.
//! - Indices and sizes are `i32` like Java; out-of-range accesses panic like `IndexOutOfBoundsException`.
//! - Java `equals` is `PartialEq`; the `identity` variants compare with `PartialEq` too (Rust values have no
//!   separate reference identity; shared objects are handles whose equality is identity).
//! - Java overloads get descriptive suffixes; the Java signature is given in each doc comment.

use std::fmt;

use super::float_seq::FloatSeq;
use super::int_seq::IntSeq;
use super::object_int_map::ObjectIntMap;
use super::object_map::ObjectMap;
use super::object_set::ObjectSet;
use super::sort::Sort;
use crate::util::structs::Structs;
use crate::math::mathf::Mathf;
use crate::math::rand::Rand;
use crate::rt::java::JavaHash;

#[derive(Clone)]
pub struct Seq<T> {
    /// Provides direct access to the underlying array (exactly `size()` elements).
    pub items: Vec<T>,
    pub ordered: bool,
}

/// `public static int iteratorsAllocated` (kept for API parity; Rust iterators never allocate).
pub static ITERATORS_ALLOCATED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

impl<T> Default for Seq<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn grow(size: usize, factor: f32) -> usize {
    std::cmp::max(8, (size as f32 * factor) as i32 as usize)
}

impl<T> Seq<T> {
    /// Creates an ordered array with a capacity of 16.
    pub fn new() -> Self {
        Self::with_ordered_capacity(true, 16)
    }

    /// Creates an ordered array with the specified capacity.
    pub fn with_capacity(capacity: i32) -> Self {
        Self::with_ordered_capacity(true, capacity)
    }

    /// `Seq(boolean ordered)`
    pub fn with_ordered(ordered: bool) -> Self {
        Self::with_ordered_capacity(ordered, 16)
    }

    /// `Seq(boolean ordered, int capacity)`
    pub fn with_ordered_capacity(ordered: bool, capacity: i32) -> Self {
        if capacity < 0 {
            panic!("NegativeArraySizeException: {capacity}");
        }
        Seq { items: Vec::with_capacity(capacity as usize), ordered }
    }

    /// `Seq(T[] array)` / `Seq.with(T...)`
    pub fn with(array: impl IntoIterator<Item = T>) -> Self {
        let items: Vec<T> = array.into_iter().collect();
        Seq { items, ordered: true }
    }

    /// `Seq.with(Iterable<T>)`
    pub fn with_iter(array: impl IntoIterator<Item = T>) -> Self {
        let mut out = Seq::new();
        for t in array {
            out.add(t);
        }
        out
    }

    /// `Seq(boolean ordered, T[] array, int start, int count)`
    pub fn from_slice(ordered: bool, array: &[T], start: i32, count: i32) -> Self
    where
        T: Clone,
    {
        let mut s = Self::with_ordered_capacity(ordered, count);
        s.items.extend_from_slice(&array[start as usize..(start + count) as usize]);
        s
    }

    /// `public static <T, V> Seq<V> map(T[] array, Func<T, V> mapper)`
    pub fn map_array<A, F: FnMut(&A) -> T>(array: &[A], mut mapper: F) -> Seq<T> {
        let mut result = Seq::with_capacity(array.len() as i32);
        for a in array {
            result.add(mapper(a));
        }
        result
    }

    /// `public static <T> Seq<T> select(T[] array, Boolf<T> test)`
    pub fn select_array(array: &[T], mut test: impl FnMut(&T) -> bool) -> Seq<T>
    where
        T: Clone,
    {
        let mut out = Seq::with_capacity(array.len() as i32);
        for t in array {
            if test(t) {
                out.add(t.clone());
            }
        }
        out
    }

    /// Java field `size`.
    #[inline]
    pub fn size(&self) -> i32 {
        self.items.len() as i32
    }

    #[inline]
    fn bounds(&self, index: i32, what: &str) {
        if index < 0 || index >= self.size() {
            panic!("IndexOutOfBoundsException: {what} can't be >= size: {index} >= {}", self.size());
        }
    }

    pub fn as_map<K, V>(&self, mut keygen: impl FnMut(&T) -> K, mut valgen: impl FnMut(&T) -> V) -> ObjectMap<K, V>
    where
        K: JavaHash + PartialEq,
    {
        let mut map = ObjectMap::new();
        for it in &self.items {
            map.put(keygen(it), valgen(it));
        }
        map
    }

    /// `asMap(Func<T, K> keygen)`
    pub fn as_map_key<K>(&self, keygen: impl FnMut(&T) -> K) -> ObjectMap<K, T>
    where
        K: JavaHash + PartialEq,
        T: Clone,
    {
        self.as_map(keygen, |t| t.clone())
    }

    pub fn group_by<K>(&self, mut keygen: impl FnMut(&T) -> K) -> ObjectMap<K, Seq<T>>
    where
        K: JavaHash + PartialEq + Clone,
        T: Clone,
    {
        let mut map: ObjectMap<K, Seq<T>> = ObjectMap::new();
        for item in &self.items {
            map.get_or_insert_with(keygen(item), Seq::new).add(item.clone());
        }
        map
    }

    pub fn group_by_count<K>(&self, mut keygen: impl FnMut(&T) -> K) -> ObjectIntMap<K>
    where
        K: JavaHash + PartialEq,
    {
        let mut map = ObjectIntMap::new();
        for it in &self.items {
            map.increment(keygen(it));
        }
        map
    }

    pub fn as_set(&self) -> ObjectSet<T>
    where
        T: JavaHash + PartialEq + Clone,
    {
        ObjectSet::with_seq(self)
    }

    pub fn copy(&self) -> Seq<T>
    where
        T: Clone,
    {
        self.clone()
    }

    /// `ArrayList<T> list()`
    pub fn list(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.items.clone()
    }

    pub fn sumf(&self, mut summer: impl FnMut(&T) -> f32) -> f32 {
        let mut sum = 0f32;
        for it in &self.items {
            sum += summer(it);
        }
        sum
    }

    pub fn sum(&self, mut summer: impl FnMut(&T) -> i32) -> i32 {
        let mut sum = 0i32;
        for it in &self.items {
            sum = sum.wrapping_add(summer(it));
        }
        sum
    }

    /// `each(Boolf pred, Cons consumer)`
    pub fn each_filter(&self, mut pred: impl FnMut(&T) -> bool, mut consumer: impl FnMut(&T)) {
        for i in 0..self.items.len() {
            if pred(&self.items[i]) {
                consumer(&self.items[i]);
            }
        }
    }

    /// `each(Cons consumer)` (Eachable)
    pub fn each(&self, mut consumer: impl FnMut(&T)) {
        for it in &self.items {
            consumer(it);
        }
    }

    /// `replace(Func<T, T> mapper)`
    pub fn replace_with(&mut self, mut mapper: impl FnMut(&T) -> T) {
        for it in self.items.iter_mut() {
            *it = mapper(it);
        }
    }

    pub fn flat_map<R>(&self, mut mapper: impl FnMut(&T) -> Vec<R>) -> Seq<R> {
        let mut arr = Seq::with_capacity(self.size());
        for it in &self.items {
            for r in mapper(it) {
                arr.add(r);
            }
        }
        arr
    }

    pub fn map<R>(&self, mut mapper: impl FnMut(&T) -> R) -> Seq<R> {
        let mut arr = Seq::with_capacity(self.size());
        for it in &self.items {
            arr.add(mapper(it));
        }
        arr
    }

    pub fn map_int(&self, mut mapper: impl FnMut(&T) -> i32) -> IntSeq {
        let mut arr = IntSeq::with_capacity(self.size());
        for it in &self.items {
            arr.add(mapper(it));
        }
        arr
    }

    /// `mapInt(Intf mapper, Boolf retain)`
    pub fn map_int_retain(&self, mut mapper: impl FnMut(&T) -> i32, mut retain: impl FnMut(&T) -> bool) -> IntSeq {
        let mut arr = IntSeq::with_capacity(self.size());
        for it in &self.items {
            if retain(it) {
                arr.add(mapper(it));
            }
        }
        arr
    }

    pub fn map_float(&self, mut mapper: impl FnMut(&T) -> f32) -> FloatSeq {
        let mut arr = FloatSeq::with_capacity(self.size());
        for it in &self.items {
            arr.add(mapper(it));
        }
        arr
    }

    pub fn reduce<R>(&self, initial: R, mut reducer: impl FnMut(&T, R) -> R) -> R {
        let mut result = initial;
        for it in &self.items {
            result = reducer(it, result);
        }
        result
    }

    pub fn all_match(&self, mut predicate: impl FnMut(&T) -> bool) -> bool {
        self.items.iter().all(|t| predicate(t))
    }

    /// `contains(Boolf<T> predicate)`
    pub fn contains_by(&self, mut predicate: impl FnMut(&T) -> bool) -> bool {
        self.items.iter().any(|t| predicate(t))
    }

    /// `min(Comparator<T> func)`
    pub fn min_by_cmp(&self, mut func: impl FnMut(&T, &T) -> i32) -> Option<&T> {
        let mut result: Option<&T> = None;
        for t in &self.items {
            if result.is_none() || func(result.unwrap(), t) > 0 {
                result = Some(t);
            }
        }
        result
    }

    /// `max(Comparator<T> func)`
    pub fn max_by_cmp(&self, mut func: impl FnMut(&T, &T) -> i32) -> Option<&T> {
        let mut result: Option<&T> = None;
        for t in &self.items {
            if result.is_none() || func(result.unwrap(), t) < 0 {
                result = Some(t);
            }
        }
        result
    }

    /// `min(Boolf<T> filter, Floatf<T> func)`
    pub fn min_filter(&self, mut filter: impl FnMut(&T) -> bool, mut func: impl FnMut(&T) -> f32) -> Option<&T> {
        let mut result = None;
        let mut min = f32::MAX;
        for t in &self.items {
            if !filter(t) {
                continue;
            }
            let val = func(t);
            if val <= min {
                result = Some(t);
                min = val;
            }
        }
        result
    }

    /// `min(Boolf<T> filter, Comparator<T> func)`
    pub fn min_filter_cmp(&self, mut filter: impl FnMut(&T) -> bool, mut func: impl FnMut(&T, &T) -> i32) -> Option<&T> {
        let mut result: Option<&T> = None;
        for t in &self.items {
            if filter(t) && (result.is_none() || func(result.unwrap(), t) > 0) {
                result = Some(t);
            }
        }
        result
    }

    /// `min(Floatf<T> func)`
    pub fn min(&self, mut func: impl FnMut(&T) -> f32) -> Option<&T> {
        let mut result = None;
        let mut min = f32::MAX;
        for t in &self.items {
            let val = func(t);
            if val <= min {
                result = Some(t);
                min = val;
            }
        }
        result
    }

    /// `max(Floatf<T> func)`
    pub fn max(&self, mut func: impl FnMut(&T) -> f32) -> Option<&T> {
        let mut result = None;
        let mut max = f32::NEG_INFINITY;
        for t in &self.items {
            let val = func(t);
            if val >= max {
                result = Some(t);
                max = val;
            }
        }
        result
    }

    pub fn find(&self, mut predicate: impl FnMut(&T) -> bool) -> Option<&T> {
        self.items.iter().find(|t| predicate(t))
    }

    /// `with(Cons<Seq<T>> cons)`
    pub fn with_self(mut self, cons: impl FnOnce(&mut Seq<T>)) -> Self {
        cons(&mut self);
        self
    }

    pub fn add_unique(&mut self, value: T) -> bool
    where
        T: PartialEq,
    {
        if !self.contains(&value) {
            self.add(value);
            return true;
        }
        false
    }

    #[inline]
    fn reserve_like_java(&mut self, needed: usize, factor: f32, base: usize) {
        if needed > self.items.capacity() {
            let new = grow(base, factor).max(needed);
            self.items.reserve_exact(new - self.items.len());
        }
    }

    pub fn add(&mut self, value: T) -> &mut Self {
        let n = self.items.len();
        self.reserve_like_java(n + 1, 1.75, n);
        self.items.push(value);
        self
    }

    /// `add(T value1, T value2)`
    pub fn add2(&mut self, value1: T, value2: T) -> &mut Self {
        let n = self.items.len();
        self.reserve_like_java(n + 2, 1.75, n);
        self.items.push(value1);
        self.items.push(value2);
        self
    }

    /// `add(T value1, T value2, T value3)`
    pub fn add3(&mut self, value1: T, value2: T, value3: T) -> &mut Self {
        let n = self.items.len();
        self.reserve_like_java(n + 3, 1.75, n);
        self.items.push(value1);
        self.items.push(value2);
        self.items.push(value3);
        self
    }

    /// `add(T value1, T value2, T value3, T value4)`
    pub fn add4(&mut self, value1: T, value2: T, value3: T, value4: T) -> &mut Self {
        let n = self.items.len();
        self.reserve_like_java(n + 4, 1.8, n);
        self.items.push(value1);
        self.items.push(value2);
        self.items.push(value3);
        self.items.push(value4);
        self
    }

    /// `add(Seq)` / `addAll(Seq)`
    pub fn add_all(&mut self, array: &Seq<T>) -> &mut Self
    where
        T: Clone,
    {
        self.add_all_slice(&array.items, 0, array.size())
    }

    /// `addAll(Seq array, int start, int count)`
    pub fn add_all_range(&mut self, array: &Seq<T>, start: i32, count: i32) -> &mut Self
    where
        T: Clone,
    {
        if start + count > array.size() {
            panic!("IllegalArgumentException: start + count must be <= size: {start} + {count} <= {}", array.size());
        }
        self.add_all_slice(&array.items, start, count)
    }

    /// `add(T[])` / `addAll(T...)`
    pub fn add_all_array(&mut self, array: &[T]) -> &mut Self
    where
        T: Clone,
    {
        self.add_all_slice(array, 0, array.len() as i32)
    }

    /// `addAll(T[] array, int start, int count)`
    pub fn add_all_slice(&mut self, array: &[T], start: i32, count: i32) -> &mut Self
    where
        T: Clone,
    {
        let needed = self.items.len() + count as usize;
        self.reserve_like_java(needed, 1.75, needed);
        self.items.extend_from_slice(&array[start as usize..(start + count) as usize]);
        self
    }

    /// `addAll(Iterable<? extends T> items)`
    pub fn add_all_iter(&mut self, items: impl IntoIterator<Item = T>) -> &mut Self {
        for t in items {
            self.add(t);
        }
        self
    }

    /// `set(Seq array)`
    pub fn set_all(&mut self, array: &Seq<T>)
    where
        T: Clone,
    {
        if std::ptr::eq(array, self) {
            return;
        }
        self.clear();
        self.add_all(array);
    }

    /// `set(T[] array)`
    pub fn set_array(&mut self, array: &[T])
    where
        T: Clone,
    {
        self.clear();
        self.add_all_array(array);
    }

    pub fn get_frac(&self, index: f32) -> Option<&T> {
        if self.is_empty() {
            return None;
        }
        Some(self.get(Mathf::clamp_int((index * self.size() as f32) as i32, 0, self.size() - 1)))
    }

    #[inline]
    pub fn get(&self, index: i32) -> &T {
        self.bounds(index, "index");
        &self.items[index as usize]
    }

    #[inline]
    pub fn get_mut(&mut self, index: i32) -> &mut T {
        self.bounds(index, "index");
        &mut self.items[index as usize]
    }

    /// `set(int index, T value)`
    pub fn set(&mut self, index: i32, value: T) {
        self.bounds(index, "index");
        self.items[index as usize] = value;
    }

    pub fn insert(&mut self, index: i32, value: T) {
        if index < 0 || index > self.size() {
            panic!("IndexOutOfBoundsException: index can't be > size: {index} > {}", self.size());
        }
        let n = self.items.len();
        self.reserve_like_java(n + 1, 1.75, n);
        let index = index as usize;
        if self.ordered {
            self.items.insert(index, value);
        } else {
            // items[size] = items[index]; items[index] = value
            self.items.push(value);
            if index != n {
                self.items.swap(index, n);
            }
        }
    }

    pub fn swap(&mut self, first: i32, second: i32) {
        if first >= self.size() {
            panic!("IndexOutOfBoundsException: first can't be >= size: {first} >= {}", self.size());
        }
        if second >= self.size() {
            panic!("IndexOutOfBoundsException: second can't be >= size: {second} >= {}", self.size());
        }
        self.items.swap(first as usize, second as usize);
    }

    /// `replace(T from, T to)`
    pub fn replace(&mut self, from: &T, to: T) -> bool
    where
        T: PartialEq,
    {
        let idx = self.index_of(from);
        if idx != -1 {
            self.items[idx as usize] = to;
            return true;
        }
        false
    }

    pub fn contains_all(&self, seq: &Seq<T>) -> bool
    where
        T: PartialEq,
    {
        seq.items.iter().all(|o| self.contains(o))
    }

    /// `containsAll(Seq<T> seq, boolean identity)`
    pub fn contains_all_identity(&self, seq: &Seq<T>, _identity: bool) -> bool
    where
        T: PartialEq,
    {
        self.contains_all(seq)
    }

    /// Returns true if this array contains the specified value (searched from the end, like Java).
    pub fn contains(&self, value: &T) -> bool
    where
        T: PartialEq,
    {
        self.items.iter().rev().any(|i| i == value)
    }

    /// `contains(T value, boolean identity)`
    pub fn contains_identity(&self, value: &T, _identity: bool) -> bool
    where
        T: PartialEq,
    {
        self.contains(value)
    }

    pub fn index_of(&self, value: &T) -> i32
    where
        T: PartialEq,
    {
        self.items.iter().position(|i| i == value).map_or(-1, |p| p as i32)
    }

    /// `indexOf(T value, boolean identity)`
    pub fn index_of_identity(&self, value: &T, _identity: bool) -> i32
    where
        T: PartialEq,
    {
        self.index_of(value)
    }

    /// `indexOf(Boolf<T> value)`
    pub fn index_of_by(&self, mut value: impl FnMut(&T) -> bool) -> i32 {
        self.items.iter().position(|i| value(i)).map_or(-1, |p| p as i32)
    }

    pub fn last_index_of(&self, value: &T, _identity: bool) -> i32
    where
        T: PartialEq,
    {
        self.items.iter().rposition(|i| i == value).map_or(-1, |p| p as i32)
    }

    /// `remove(T value)`: removes the first instance of the specified value.
    pub fn remove_value(&mut self, value: &T) -> bool
    where
        T: PartialEq,
    {
        let idx = self.index_of(value);
        if idx != -1 {
            self.remove(idx);
            return true;
        }
        false
    }

    /// `remove(T value, boolean identity)`
    pub fn remove_value_identity(&mut self, value: &T, _identity: bool) -> bool
    where
        T: PartialEq,
    {
        self.remove_value(value)
    }

    /// `remove(Boolf<T> value)`: removes the first item matching the predicate.
    pub fn remove_by(&mut self, mut value: impl FnMut(&T) -> bool) -> bool {
        for i in 0..self.items.len() {
            if value(&self.items[i]) {
                self.remove(i as i32);
                return true;
            }
        }
        false
    }

    /// `remove(int index)`: removes and returns the item at the specified index.
    pub fn remove(&mut self, index: i32) -> T {
        self.bounds(index, "index");
        if self.ordered {
            self.items.remove(index as usize)
        } else {
            self.items.swap_remove(index as usize)
        }
    }

    /// Removes the items between the specified indices, inclusive.
    pub fn remove_range(&mut self, start: i32, end: i32) {
        if end >= self.size() {
            panic!("IndexOutOfBoundsException: end can't be >= size: {end} >= {}", self.size());
        }
        if start > end {
            panic!("IndexOutOfBoundsException: start can't be > end: {start} > {end}");
        }
        let count = (end - start + 1) as usize;
        let start = start as usize;
        if self.ordered {
            self.items.drain(start..start + count);
        } else {
            let last_index = self.items.len() - 1;
            for i in 0..count {
                // items[start + i] = items[lastIndex - i]
                self.items.swap(start + i, last_index - i);
            }
            let n = self.items.len() - count;
            self.items.truncate(n);
        }
    }

    /// `removeAll(Boolf<T> pred)`: iterator-based removal; unordered seqs swap the last item in, which is then tested.
    pub fn remove_all_by(&mut self, mut pred: impl FnMut(&T) -> bool) -> &mut Self {
        let mut index = 0i32;
        while index < self.size() {
            let hit = pred(&self.items[index as usize]);
            index += 1;
            if hit {
                index -= 1;
                self.remove(index);
            }
        }
        self
    }

    /// `removeAll(Seq array)`: removes from this array the first instance of each element in the specified array.
    pub fn remove_all(&mut self, array: &Seq<T>) -> bool
    where
        T: PartialEq,
    {
        let start = self.size();
        for item in &array.items {
            if let Some(ii) = self.items.iter().position(|x| x == item) {
                self.remove(ii as i32);
            }
        }
        self.size() != start
    }

    /// `removeAll(Seq array, boolean identity)`
    pub fn remove_all_identity(&mut self, array: &Seq<T>, _identity: bool) -> bool
    where
        T: PartialEq,
    {
        self.remove_all(array)
    }

    /// `pop(Prov<T> constructor)`
    pub fn pop_or(&mut self, constructor: impl FnOnce() -> T) -> T {
        if self.items.is_empty() {
            return constructor();
        }
        self.pop()
    }

    /// Removes and returns the last item. Panics if empty (IllegalStateException).
    pub fn pop(&mut self) -> T {
        self.items.pop().expect("IllegalStateException: Array is empty.")
    }

    pub fn peek(&self) -> &T {
        self.items.last().expect("IllegalStateException: Array is empty.")
    }

    pub fn peek_mut(&mut self) -> &mut T {
        self.items.last_mut().expect("IllegalStateException: Array is empty.")
    }

    pub fn first(&self) -> &T {
        self.items.first().expect("IllegalStateException: Array is empty.")
    }

    pub fn first_opt(&self) -> Option<&T> {
        self.items.first()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    #[inline]
    pub fn any(&self) -> bool {
        !self.items.is_empty()
    }

    pub fn clear(&mut self) -> &mut Self {
        self.items.clear();
        self
    }

    /// Reduces the size of the backing array to the size of the actual items.
    pub fn shrink(&mut self) -> &mut [T] {
        self.items.shrink_to_fit();
        &mut self.items
    }

    pub fn ensure_capacity(&mut self, additional_capacity: i32) -> &mut [T] {
        if additional_capacity < 0 {
            panic!("IllegalArgumentException: additionalCapacity must be >= 0: {additional_capacity}");
        }
        let needed = self.items.len() + additional_capacity as usize;
        if needed > self.items.capacity() {
            self.items.reserve_exact(needed.max(8) - self.items.len());
        }
        &mut self.items
    }

    /// `setSize(int newSize)`: truncates, or grows filling new slots with `fill` (Java fills with null).
    pub fn set_size(&mut self, new_size: i32, fill: impl FnMut() -> T) -> &mut [T] {
        self.truncate(new_size);
        let n = new_size as usize;
        if n > self.items.len() {
            self.items.resize_with(n, fill);
        }
        &mut self.items
    }

    /// Sorts this array. The array elements must implement Comparable (`Ord`).
    pub fn sort(&mut self) -> &mut Self
    where
        T: Ord,
    {
        Sort::instance(|s| s.sort(&mut self.items));
        self
    }

    /// `sort(Comparator<? super T> comparator)`
    pub fn sort_by(&mut self, comparator: impl Fn(&T, &T) -> i32) -> &mut Self {
        Sort::instance(|s| s.sort_by(&mut self.items, comparator));
        self
    }

    /// `sort(Floatf<? super T> comparator)`
    pub fn sort_float(&mut self, comparator: impl Fn(&T) -> f32) -> &mut Self {
        self.sort_by(Structs::comparing_float(comparator))
    }

    /// `sortComparing(Func<? super T, ? extends U> keyExtractor)`
    pub fn sort_comparing<U: Ord>(&mut self, key_extractor: impl Fn(&T) -> U) -> &mut Self {
        self.sort_by(move |a, b| crate::rt::java::int_compare(key_extractor(a), key_extractor(b)))
    }

    pub fn select_from(&mut self, base: &Seq<T>, mut predicate: impl FnMut(&T) -> bool) -> &mut Self
    where
        T: Clone,
    {
        self.clear();
        for t in &base.items {
            if predicate(t) {
                self.add(t.clone());
            }
        }
        self
    }

    /// Removes duplicates, keeping the iteration order of an `ObjectSet` like Java.
    pub fn distinct(&mut self) -> &mut Self
    where
        T: JavaHash + PartialEq + Clone,
    {
        let set = self.as_set();
        self.clear();
        for t in set.iter() {
            self.add(t.clone());
        }
        self
    }

    /// Returns a new array containing the items that match the predicate.
    pub fn select(&self, mut predicate: impl FnMut(&T) -> bool) -> Seq<T>
    where
        T: Clone,
    {
        let mut arr = Seq::new();
        for t in &self.items {
            if predicate(t) {
                arr.add(t.clone());
            }
        }
        arr
    }

    pub fn retain_all(&mut self, mut predicate: impl FnMut(&T) -> bool) -> &mut Self {
        self.remove_all_by(|e| !predicate(e))
    }

    pub fn count(&self, mut predicate: impl FnMut(&T) -> bool) -> i32 {
        self.items.iter().filter(|t| predicate(t)).count() as i32
    }

    /// Selects the nth-lowest element (1 = first). See `Select`.
    pub fn select_ranked(&mut self, comparator: impl Fn(&T, &T) -> i32, kth_lowest: i32) -> &T {
        let idx = self.select_ranked_index(comparator, kth_lowest);
        &self.items[idx as usize]
    }

    pub fn select_ranked_index(&mut self, comparator: impl Fn(&T, &T) -> i32, kth_lowest: i32) -> i32 {
        if kth_lowest < 1 {
            panic!("ArcRuntimeException: nth_lowest must be greater than 0, 1 = first, 2 = second...");
        }
        let n = self.size();
        crate::util::select::Select::instance(|s| s.select_index(&mut self.items, &comparator, kth_lowest, n))
    }

    pub fn reverse(&mut self) -> &mut Self {
        self.items.reverse();
        self
    }

    /// Shuffles using `Mathf.rand` with the Java algorithm.
    pub fn shuffle(&mut self) -> &mut Self {
        let mut i = self.size() - 1;
        while i >= 0 {
            let ii = Mathf::random_int(i);
            self.items.swap(i as usize, ii as usize);
            i -= 1;
        }
        self
    }

    /// Reduces the size of the array to the specified size. No-op if already smaller.
    pub fn truncate(&mut self, new_size: i32) {
        if new_size < 0 {
            panic!("IllegalArgumentException: newSize must be >= 0: {new_size}");
        }
        if self.size() <= new_size {
            return;
        }
        self.items.truncate(new_size as usize);
    }

    /// `random(Rand rand)`
    pub fn random_with(&self, rand: &mut Rand) -> Option<&T> {
        if self.items.is_empty() {
            return None;
        }
        Some(&self.items[rand.random_int_range(0, self.size() - 1) as usize])
    }

    /// Returns a random item from the array, or `None` if empty (uses `Mathf.rand`).
    pub fn random(&self) -> Option<&T> {
        let r = Mathf::rand();
        self.random_with(r)
    }

    /// `random(T exclude)`: a random item that is not `exclude`.
    pub fn random_exclude(&self, exclude: Option<&T>) -> Option<&T>
    where
        T: PartialEq,
    {
        let Some(exclude) = exclude else { return self.random() };
        if self.items.is_empty() {
            return None;
        }
        if self.items.len() == 1 {
            return Some(self.first());
        }
        let eidx = self.index_of(exclude);
        if eidx == -1 {
            return self.random();
        }
        let mut index = Mathf::random_int_range(0, self.size() - 2);
        if index >= eidx {
            index += 1;
        }
        Some(&self.items[index as usize])
    }

    /// `toArray()`
    pub fn to_array(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.items.clone()
    }

    /// `toString(String separator, Func<T, String> stringifier)`
    pub fn to_string_with(&self, separator: &str, mut stringifier: impl FnMut(&T) -> String) -> String {
        let mut buffer = String::with_capacity(32);
        for (i, t) in self.items.iter().enumerate() {
            if i > 0 {
                buffer.push_str(separator);
            }
            buffer.push_str(&stringifier(t));
        }
        buffer
    }

    /// `toString(String separator)`
    pub fn to_string_sep(&self, separator: &str) -> String
    where
        T: fmt::Display,
    {
        self.to_string_with(separator, |t| t.to_string())
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.items.iter_mut()
    }
}

impl<T: Clone> Seq<T> {
    /// `Seq.withArrays(Object... arrays)`: concatenates seqs and single items.
    pub fn with_arrays(parts: impl IntoIterator<Item = SeqPart<T>>) -> Seq<T> {
        let mut result = Seq::new();
        for p in parts {
            match p {
                SeqPart::Seq(s) => {
                    result.add_all(&s);
                }
                SeqPart::Item(t) => {
                    result.add(t);
                }
            }
        }
        result
    }
}

/// Argument of `Seq.withArrays`: either a whole Seq or a single item.
pub enum SeqPart<T> {
    Seq(Seq<T>),
    Item(T),
}

impl<T: Clone> Seq<Seq<T>> {
    /// `flatten()`
    pub fn flatten(&self) -> Seq<T> {
        let mut arr = Seq::new();
        for s in &self.items {
            arr.add_all(s);
        }
        arr
    }
}

impl<T: JavaHash> JavaHash for Seq<T> {
    /// Ordered seqs hash their contents; unordered seqs use identity in Java (here: contents are used too,
    /// since Rust values have no identity hash; only used by unordered seq keys, which Arc never does).
    fn java_hash(&self) -> i32 {
        let mut h: i32 = 1;
        for item in &self.items {
            h = h.wrapping_mul(31);
            h = h.wrapping_add(item.java_hash());
        }
        h
    }
}

impl<T: PartialEq> PartialEq for Seq<T> {
    /// Java: unordered seqs are only equal to themselves; ordered ones compare contents.
    fn eq(&self, other: &Self) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        if !self.ordered || !other.ordered {
            return false;
        }
        self.items == other.items
    }
}

impl<T: fmt::Display> fmt::Display for Seq<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.items.is_empty() {
            return f.write_str("[]");
        }
        f.write_str("[")?;
        f.write_str(&self.to_string_sep(", "))?;
        f.write_str("]")
    }
}

impl<T: fmt::Debug> fmt::Debug for Seq<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.items.iter()).finish()
    }
}

impl<T> std::ops::Index<i32> for Seq<T> {
    type Output = T;
    fn index(&self, i: i32) -> &T {
        self.get(i)
    }
}

impl<T> std::ops::IndexMut<i32> for Seq<T> {
    fn index_mut(&mut self, i: i32) -> &mut T {
        self.get_mut(i)
    }
}

impl<'a, T> IntoIterator for &'a Seq<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Seq<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

impl<T> IntoIterator for Seq<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<T> FromIterator<T> for Seq<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Seq::with(iter)
    }
}

impl<T> From<Vec<T>> for Seq<T> {
    fn from(items: Vec<T>) -> Self {
        Seq { items, ordered: true }
    }
}

/// `Seq.with(a, b, c)`
#[macro_export]
macro_rules! seq {
    () => { $crate::struct_::seq::Seq::new() };
    ($($x:expr),+ $(,)?) => { $crate::struct_::seq::Seq::with([$($x),+]) };
}

impl<T> crate::util::eachable::Eachable<T> for Seq<T> {
    fn each(&self, cons: &mut dyn FnMut(&T)) {
        for it in &self.items {
            cons(it);
        }
    }
}
