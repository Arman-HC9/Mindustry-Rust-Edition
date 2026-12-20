// port of: Arc-160.8/arc-core/src/arc/util/Structs.java

//! Static array/collection helpers. Java arrays are Rust slices/`Vec`s; nullable results are `Option`.

use crate::math::mathf::Mathf;
use crate::math::rand::Rand;
use crate::rt::java::{float_compare, int_compare};

pub struct Structs;

impl Structs {
    /// `eq(Object a, Object b)`: null-safe equals.
    pub fn eq<T: PartialEq>(a: Option<&T>, b: Option<&T>) -> bool {
        a == b
    }

    /// `arr(T... array)`: returns the array itself.
    pub fn arr<T>(array: Vec<T>) -> Vec<T> {
        array
    }

    /// `filter(Iterable<T>, Boolf<T> removal)`: removes every element matching `removal`.
    pub fn filter<T>(list: &mut Vec<T>, mut removal: impl FnMut(&T) -> bool) {
        list.retain(|t| !removal(t));
    }

    /// `random(T... array)`
    pub fn random<T>(array: &[T]) -> Option<&T> {
        if array.is_empty() {
            return None;
        }
        Some(&array[Mathf::random_int(array.len() as i32 - 1) as usize])
    }

    /// `random(Rand rand, T... array)`
    pub fn random_with<'a, T>(rand: &mut Rand, array: &'a [T]) -> Option<&'a T> {
        if array.is_empty() {
            return None;
        }
        Some(&array[rand.random_int(array.len() as i32 - 1) as usize])
    }

    pub fn count<T>(array: &[T], mut value: impl FnMut(&T) -> bool) -> i32 {
        array.iter().filter(|t| value(t)).count() as i32
    }

    /// `contains(T[] array, T value)`
    pub fn contains<T: PartialEq>(array: &[T], value: &T) -> bool {
        array.iter().any(|t| t == value)
    }

    /// `contains(T[] array, Boolf<T> value)`
    pub fn contains_by<T>(array: &[T], value: impl FnMut(&T) -> bool) -> bool {
        Self::find(array, value).is_some()
    }

    pub fn find<T>(array: &[T], mut value: impl FnMut(&T) -> bool) -> Option<&T> {
        array.iter().find(|t| value(t))
    }

    /// `indexOf(Iterable<T> array, Boolf<T> value)` / `indexOf(T[] array, Boolf<T> value)`
    pub fn index_of_by<T>(array: &[T], mut value: impl FnMut(&T) -> bool) -> i32 {
        array.iter().position(|t| value(t)).map_or(-1, |p| p as i32)
    }

    /// `indexOf(T[] array, T value)` (identity comparison in Java).
    pub fn index_of<T: PartialEq>(array: &[T], value: &T) -> i32 {
        array.iter().position(|t| t == value).map_or(-1, |p| p as i32)
    }

    /// `remove(T[] array, T value)`: returns a new array without the first occurrence.
    pub fn remove_value<T: PartialEq + Clone>(array: &[T], value: &T) -> Vec<T> {
        Self::remove(array, Self::index_of(array, value))
    }

    /// `remove(T[] array, int index)`: returns a new array without the element at `index` (unchanged if out of range).
    pub fn remove<T: Clone>(array: &[T], index: i32) -> Vec<T> {
        if index < 0 || index as usize >= array.len() {
            return array.to_vec();
        }
        let mut next = array.to_vec();
        next.remove(index as usize);
        next
    }

    /// `add(T[] array, T item)`: returns a new array with `item` appended.
    pub fn add<T: Clone>(array: &[T], item: T) -> Vec<T> {
        let mut next = array.to_vec();
        next.push(item);
        next
    }

    pub fn swap<T>(array: &mut [T], a: i32, b: i32) {
        array.swap(a as usize, b as usize);
    }

    /// `filter(Class<T> type, T[] array, Boolf<T> value)`: returns the elements matching `value`.
    pub fn filter_array<T: Clone>(array: &[T], mut value: impl FnMut(&T) -> bool) -> Vec<T> {
        array.iter().filter(|t| value(t)).cloned().collect()
    }

    /// `comps(Comparator first, Comparator second)`
    pub fn comps<T>(
        first: impl Fn(&T, &T) -> i32,
        second: impl Fn(&T, &T) -> i32,
    ) -> impl Fn(&T, &T) -> i32 {
        move |a, b| {
            let value = first(a, b);
            if value != 0 { value } else { second(a, b) }
        }
    }

    /// `comparing(Func keyExtractor, Comparator keyComparator)`
    pub fn comparing_with<T, U>(
        key_extractor: impl Fn(&T) -> U,
        key_comparator: impl Fn(&U, &U) -> i32,
    ) -> impl Fn(&T, &T) -> i32 {
        move |c1, c2| key_comparator(&key_extractor(c1), &key_extractor(c2))
    }

    /// `comparing(Func keyExtractor)` (natural order)
    pub fn comparing<T, U: Ord>(key_extractor: impl Fn(&T) -> U) -> impl Fn(&T, &T) -> i32 {
        move |c1, c2| int_compare(key_extractor(c1), key_extractor(c2))
    }

    /// `comparingFloat(Floatf keyExtractor)`: `Float.compare` order.
    pub fn comparing_float<T>(key_extractor: impl Fn(&T) -> f32) -> impl Fn(&T, &T) -> i32 {
        move |c1, c2| float_compare(key_extractor(c1), key_extractor(c2))
    }

    pub fn comparing_int<T>(key_extractor: impl Fn(&T) -> i32) -> impl Fn(&T, &T) -> i32 {
        move |c1, c2| int_compare(key_extractor(c1), key_extractor(c2))
    }

    pub fn comparing_long<T>(key_extractor: impl Fn(&T) -> i64) -> impl Fn(&T, &T) -> i32 {
        move |c1, c2| int_compare(key_extractor(c1), key_extractor(c2))
    }

    pub fn comparing_bool<T>(key_extractor: impl Fn(&T) -> bool) -> impl Fn(&T, &T) -> i32 {
        move |c1, c2| int_compare(key_extractor(c1), key_extractor(c2))
    }

    /// `each(Cons<T> cons, T... objects)`
    pub fn each<T>(mut cons: impl FnMut(&T), objects: &[T]) {
        for t in objects {
            cons(t);
        }
    }

    /// `forEach(Iterable<T> i, Cons<T> cons)`
    pub fn for_each<T>(i: impl IntoIterator<Item = T>, mut cons: impl FnMut(T)) {
        for t in i {
            cons(t);
        }
    }

    /// `findMin(T[] arr, Comparator<T> comp)` (note: Java keeps the element for which `compare(result, t) < 0`).
    pub fn find_min<'a, T>(arr: impl IntoIterator<Item = &'a T>, comp: impl Fn(&T, &T) -> i32) -> Option<&'a T> {
        let mut result: Option<&T> = None;
        for t in arr {
            if result.is_none() || comp(result.unwrap(), t) < 0 {
                result = Some(t);
            }
        }
        result
    }

    /// `findMin(T[] arr, Floatf<T> proc)`
    pub fn find_min_float<'a, T>(arr: impl IntoIterator<Item = &'a T>, proc: impl Fn(&T) -> f32) -> Option<&'a T> {
        let mut result = None;
        let mut min = f32::MAX;
        for t in arr {
            let val = proc(t);
            if val <= min {
                result = Some(t);
                min = val;
            }
        }
        result
    }

    /// `findMin(Iterable<T> arr, Boolf<T> allow, Comparator<T> comp)`
    pub fn find_min_allow<'a, T>(
        arr: impl IntoIterator<Item = &'a T>,
        allow: impl Fn(&T) -> bool,
        comp: impl Fn(&T, &T) -> i32,
    ) -> Option<&'a T> {
        let mut result: Option<&T> = None;
        for t in arr {
            if allow(t) && (result.is_none() || comp(result.unwrap(), t) < 0) {
                result = Some(t);
            }
        }
        result
    }

    /// `inBounds(int x, int y, T[][] array)` (also int/float/boolean variants): `w` = array.length, `h` = array[0].length.
    pub fn in_bounds_2d(x: i32, y: i32, w: usize, h: usize) -> bool {
        x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h
    }

    /// `inBounds(int x, int y, int z, T[][][] array)` (also int variant)
    pub fn in_bounds_3d(x: i32, y: i32, z: i32, w: usize, h: usize, d: usize) -> bool {
        x >= 0 && y >= 0 && z >= 0 && (x as usize) < w && (y as usize) < h && (z as usize) < d
    }

    /// `inBounds(int x, int y, int z, int size, int padding)`
    pub fn in_bounds_padded(x: i32, y: i32, z: i32, size: i32, padding: i32) -> bool {
        x >= padding && y >= padding && z >= padding && x < size - padding && y < size - padding && z < size - padding
    }

    /// `inBounds(int x, int y, int width, int height)`
    pub fn in_bounds(x: i32, y: i32, width: i32, height: i32) -> bool {
        x >= 0 && y >= 0 && x < width && y < height
    }
}
