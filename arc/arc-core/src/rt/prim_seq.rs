//! Shared body of Arc's primitive sequences (IntSeq, FloatSeq, LongSeq, ShortSeq, ByteSeq, BoolSeq).
//!
//! Unlike `Seq<T>`, these keep the exact Java layout: `items` is the whole backing array
//! (`items.len()` == Java `items.length`) and `size` is a public field. Slots past `size` keep their
//! stale values, as in Java (`clear()` only resets `size`, `setSize()` re-exposes old values).

/// Generates the API common to all primitive seqs.
/// `$name`: type name, `$p`: element type, `$zero`: default value, `$hash`: fn(P) -> i32 (element hash).
#[macro_export]
macro_rules! prim_seq_common {
    ($name:ident, $p:ty, $zero:expr, $hash:expr) => {
        #[derive(Clone)]
        pub struct $name {
            pub items: Vec<$p>,
            pub size: i32,
            pub ordered: bool,
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            /// Creates an ordered array with a capacity of 16.
            pub fn new() -> Self {
                Self::with_ordered_capacity(true, 16)
            }

            /// Creates an ordered array with the specified capacity.
            pub fn with_capacity(capacity: i32) -> Self {
                Self::with_ordered_capacity(true, capacity)
            }

            /// `(boolean ordered, int capacity)`
            pub fn with_ordered_capacity(ordered: bool, capacity: i32) -> Self {
                if capacity < 0 {
                    panic!("NegativeArraySizeException: {capacity}");
                }
                $name { items: vec![$zero; capacity as usize], size: 0, ordered }
            }

            /// Copy constructor: the backing array has exactly `size` elements.
            pub fn from_seq(array: &$name) -> Self {
                $name { items: array.items[..array.size as usize].to_vec(), size: array.size, ordered: array.ordered }
            }

            /// `(boolean ordered, P[] array, int startIndex, int count)`
            pub fn from_slice(ordered: bool, array: &[$p], start_index: i32, count: i32) -> Self {
                let mut s = Self::with_ordered_capacity(ordered, count);
                s.size = count;
                s.items[..count as usize].copy_from_slice(&array[start_index as usize..(start_index + count) as usize]);
                s
            }

            /// `with(P... array)`
            pub fn with(array: &[$p]) -> Self {
                Self::from_slice(true, array, 0, array.len() as i32)
            }

            #[inline]
            fn check(&self, index: i32) {
                if index >= self.size || index < 0 {
                    panic!("IndexOutOfBoundsException: index can't be >= size: {index} >= {}", self.size);
                }
            }

            pub fn add(&mut self, value: $p) {
                if self.size as usize == self.items.len() {
                    self.resize(std::cmp::max(8, (self.size as f32 * 1.75) as i32));
                }
                self.items[self.size as usize] = value;
                self.size += 1;
            }

            /// `add(P value1, P value2)`
            pub fn add2(&mut self, value1: $p, value2: $p) {
                if (self.size + 1) as usize >= self.items.len() {
                    self.resize(std::cmp::max(8, (self.size as f32 * 1.75) as i32));
                }
                let s = self.size as usize;
                self.items[s] = value1;
                self.items[s + 1] = value2;
                self.size += 2;
            }

            /// `add(P value1, P value2, P value3)`
            pub fn add3(&mut self, value1: $p, value2: $p, value3: $p) {
                if (self.size + 2) as usize >= self.items.len() {
                    self.resize(std::cmp::max(8, (self.size as f32 * 1.75) as i32));
                }
                let s = self.size as usize;
                self.items[s] = value1;
                self.items[s + 1] = value2;
                self.items[s + 2] = value3;
                self.size += 3;
            }

            /// `add(P value1, P value2, P value3, P value4)`
            pub fn add4(&mut self, value1: $p, value2: $p, value3: $p, value4: $p) {
                if (self.size + 3) as usize >= self.items.len() {
                    // 1.75 isn't enough when size=5.
                    self.resize(std::cmp::max(8, (self.size as f32 * 1.8) as i32));
                }
                let s = self.size as usize;
                self.items[s] = value1;
                self.items[s + 1] = value2;
                self.items[s + 2] = value3;
                self.items[s + 3] = value4;
                self.size += 4;
            }

            /// `addAll(XSeq array)`
            pub fn add_all(&mut self, array: &$name) {
                let n = array.size;
                let src: Vec<$p> = array.items[..n as usize].to_vec();
                self.add_all_slice(&src, 0, n);
            }

            /// `addAll(XSeq array, int offset, int length)`
            pub fn add_all_range(&mut self, array: &$name, offset: i32, length: i32) {
                if offset + length > array.size {
                    panic!(
                        "IllegalArgumentException: offset + length must be <= size: {offset} + {length} <= {}",
                        array.size
                    );
                }
                let src: Vec<$p> = array.items.clone();
                self.add_all_slice(&src, offset, length);
            }

            /// `addAll(P... array)`
            pub fn add_all_array(&mut self, array: &[$p]) {
                self.add_all_slice(array, 0, array.len() as i32);
            }

            /// `addAll(P[] array, int offset, int length)`
            pub fn add_all_slice(&mut self, array: &[$p], offset: i32, length: i32) {
                let size_needed = self.size + length;
                if size_needed as usize > self.items.len() {
                    self.resize(std::cmp::max(8, (size_needed as f32 * 1.75) as i32));
                }
                let s = self.size as usize;
                self.items[s..s + length as usize]
                    .copy_from_slice(&array[offset as usize..(offset + length) as usize]);
                self.size += length;
            }

            #[inline]
            pub fn get(&self, index: i32) -> $p {
                self.check(index);
                self.items[index as usize]
            }

            pub fn set(&mut self, index: i32, value: $p) {
                self.check(index);
                self.items[index as usize] = value;
            }

            pub fn insert(&mut self, index: i32, value: $p) {
                if index > self.size {
                    panic!("IndexOutOfBoundsException: index can't be > size: {index} > {}", self.size);
                }
                if self.size as usize == self.items.len() {
                    self.resize(std::cmp::max(8, (self.size as f32 * 1.75) as i32));
                }
                let (i, s) = (index as usize, self.size as usize);
                if self.ordered {
                    self.items.copy_within(i..s, i + 1);
                } else {
                    self.items[s] = self.items[i];
                }
                self.size += 1;
                self.items[i] = value;
            }

            pub fn swap(&mut self, first: i32, second: i32) {
                if first >= self.size {
                    panic!("IndexOutOfBoundsException: first can't be >= size: {first} >= {}", self.size);
                }
                if second >= self.size {
                    panic!("IndexOutOfBoundsException: second can't be >= size: {second} >= {}", self.size);
                }
                self.items.swap(first as usize, second as usize);
            }

            /// Removes and returns the item at the specified index.
            pub fn remove_index(&mut self, index: i32) -> $p {
                self.check(index);
                let i = index as usize;
                let value = self.items[i];
                self.size -= 1;
                let s = self.size as usize;
                if self.ordered {
                    self.items.copy_within(i + 1..s + 1, i);
                } else {
                    self.items[i] = self.items[s];
                }
                value
            }

            /// Removes the items between the specified indices, inclusive.
            pub fn remove_range(&mut self, start: i32, end: i32) {
                if end >= self.size {
                    panic!("IndexOutOfBoundsException: end can't be >= size: {end} >= {}", self.size);
                }
                if start > end {
                    panic!("IndexOutOfBoundsException: start can't be > end: {start} > {end}");
                }
                let count = end - start + 1;
                if self.ordered {
                    let (st, c, s) = (start as usize, count as usize, self.size as usize);
                    self.items.copy_within(st + c..s, st);
                } else {
                    let last_index = self.size - 1;
                    for i in 0..count {
                        self.items[(start + i) as usize] = self.items[(last_index - i) as usize];
                    }
                }
                self.size -= count;
            }

            /// Removes and returns the last item (no empty check, like Java's array access).
            pub fn pop(&mut self) -> $p {
                self.size -= 1;
                self.items[self.size as usize]
            }

            /// Returns the last item.
            pub fn peek(&self) -> $p {
                self.items[(self.size - 1) as usize]
            }

            /// Returns the first item. Panics if empty (IllegalStateException).
            pub fn first(&self) -> $p {
                if self.size == 0 {
                    panic!("IllegalStateException: Array is empty.");
                }
                self.items[0]
            }

            pub fn is_empty(&self) -> bool {
                self.size == 0
            }

            /// Only resets `size` (the backing values stay, like Java).
            pub fn clear(&mut self) {
                self.size = 0;
            }

            /// Reduces the size of the backing array to the size of the actual items.
            pub fn shrink(&mut self) -> &mut [$p] {
                if self.items.len() != self.size as usize {
                    self.resize(self.size);
                }
                &mut self.items
            }

            pub fn ensure_capacity(&mut self, additional_capacity: i32) -> &mut [$p] {
                if additional_capacity < 0 {
                    panic!("IllegalArgumentException: additionalCapacity must be >= 0: {additional_capacity}");
                }
                let size_needed = self.size + additional_capacity;
                if size_needed as usize > self.items.len() {
                    self.resize(std::cmp::max(8, size_needed));
                }
                &mut self.items
            }

            /// Sets the array size, leaving any values beyond the current size undefined (stale).
            pub fn set_size(&mut self, new_size: i32) -> &mut [$p] {
                if new_size < 0 {
                    panic!("IllegalArgumentException: newSize must be >= 0: {new_size}");
                }
                if new_size as usize > self.items.len() {
                    self.resize(std::cmp::max(8, new_size));
                }
                self.size = new_size;
                &mut self.items
            }

            /// `protected P[] resize(int newSize)`
            pub fn resize(&mut self, new_size: i32) -> &mut [$p] {
                let mut new_items = vec![$zero; new_size as usize];
                let n = std::cmp::min(self.size as usize, new_size as usize);
                new_items[..n].copy_from_slice(&self.items[..n]);
                self.items = new_items;
                &mut self.items
            }

            pub fn reverse(&mut self) {
                let s = self.size as usize;
                self.items[..s].reverse();
            }

            /// Shuffles with `Mathf.random(i)` (== `Mathf.rand.nextInt(i + 1)`).
            pub fn shuffle(&mut self) {
                let mut i = self.size - 1;
                while i >= 0 {
                    let ii = $crate::math::mathf::Mathf::random_int(i);
                    self.items.swap(i as usize, ii as usize);
                    i -= 1;
                }
            }

            /// Reduces the size of the array to the specified size. No-op if already smaller.
            pub fn truncate(&mut self, new_size: i32) {
                if self.size > new_size {
                    self.size = new_size;
                }
            }

            /// Returns a random item (Mathf.random), or the default value if empty.
            pub fn random(&self) -> $p {
                if self.size == 0 {
                    return $zero;
                }
                self.items[$crate::math::mathf::Mathf::random_int_range(0, self.size - 1) as usize]
            }

            pub fn to_array(&self) -> Vec<$p> {
                self.items[..self.size as usize].to_vec()
            }

            /// The live part of the backing array.
            #[inline]
            pub fn as_slice(&self) -> &[$p] {
                &self.items[..self.size as usize]
            }

            #[inline]
            pub fn as_mut_slice(&mut self) -> &mut [$p] {
                let s = self.size as usize;
                &mut self.items[..s]
            }

            /// `toString(String separator)`
            pub fn to_string_sep(&self, separator: &str) -> String {
                let mut buffer = String::with_capacity(32);
                for i in 0..self.size as usize {
                    if i > 0 {
                        buffer.push_str(separator);
                    }
                    buffer.push_str(&$crate::rt::java::JavaToString::java_to_string(&self.items[i]));
                }
                buffer
            }
        }

        impl $crate::rt::java::JavaHash for $name {
            /// Ordered: content hash. Unordered: Java uses identity; contents are used here.
            fn java_hash(&self) -> i32 {
                let mut h: i32 = 1;
                let hf: fn($p) -> i32 = $hash;
                for i in 0..self.size as usize {
                    h = h.wrapping_mul(31).wrapping_add(hf(self.items[i]));
                }
                h
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                if std::ptr::eq(self, other) {
                    return true;
                }
                if !self.ordered || !other.ordered || self.size != other.size {
                    return false;
                }
                (0..self.size as usize).all(|i| self.items[i] == other.items[i])
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if self.size == 0 {
                    return f.write_str("[]");
                }
                write!(f, "[{}]", self.to_string_sep(", "))
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_list().entries(self.as_slice().iter()).finish()
            }
        }
    };
}

/// Search/removal API shared by all primitive seqs except BoolSeq.
#[macro_export]
macro_rules! prim_seq_search {
    ($name:ident, $p:ty) => {
        impl $name {
            pub fn contains(&self, value: $p) -> bool {
                let mut i = self.size - 1;
                while i >= 0 {
                    if self.items[i as usize] == value {
                        return true;
                    }
                    i -= 1;
                }
                false
            }

            pub fn index_of(&self, value: $p) -> i32 {
                (0..self.size).find(|&i| self.items[i as usize] == value).unwrap_or(-1)
            }

            pub fn last_index_of(&self, value: $p) -> i32 {
                (0..self.size).rev().find(|&i| self.items[i as usize] == value).unwrap_or(-1)
            }

            /// Removes the first instance of `value`.
            pub fn remove_value(&mut self, value: $p) -> bool {
                for i in 0..self.size {
                    if self.items[i as usize] == value {
                        self.remove_index(i);
                        return true;
                    }
                }
                false
            }

            /// Removes from this array the first instance of each element in the specified array.
            pub fn remove_all(&mut self, array: &$name) -> bool {
                let mut size = self.size;
                let start_size = size;
                for i in 0..array.size {
                    let item = array.get(i);
                    for ii in 0..size {
                        if item == self.items[ii as usize] {
                            self.remove_index(ii);
                            size -= 1;
                            break;
                        }
                    }
                }
                size != start_size
            }

            /// `mul(int index, P value)`
            pub fn mul(&mut self, index: i32, value: $p) {
                if index >= self.size {
                    panic!("IndexOutOfBoundsException: index can't be >= size: {index} >= {}", self.size);
                }
                self.items[index as usize] = $crate::rt::java::JavaNum::jmul(self.items[index as usize], value);
            }

            /// `incr(int index, P value)`
            pub fn incr(&mut self, index: i32, value: $p) {
                if index >= self.size {
                    panic!("IndexOutOfBoundsException: index can't be >= size: {index} >= {}", self.size);
                }
                self.items[index as usize] = $crate::rt::java::JavaNum::jadd(self.items[index as usize], value);
            }
        }
    };
}
