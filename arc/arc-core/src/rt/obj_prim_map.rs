//! Shared body of ObjectIntMap / ObjectFloatMap: object keys, primitive values with Java defaults.

/// `$name`: map type, `$p`: value type, `$vhash`: fn(P) -> i32 used by hashCode.
#[macro_export]
macro_rules! obj_prim_map_common {
    ($name:ident, $entry:ident, $p:ty, $vhash:expr) => {
        pub struct $name<K> {
            pub(crate) table: $crate::rt::hash_table::HashTable<K, $p, $crate::rt::hash_table::ObjPlacer>,
        }

        impl<K: Clone> Clone for $name<K> {
            fn clone(&self) -> Self {
                $name { table: self.table.clone() }
            }
        }

        impl<K: $crate::rt::java::JavaHash + PartialEq> Default for $name<K> {
            fn default() -> Self {
                Self::new()
            }
        }

        /// Map entry.
        #[derive(Clone, Debug, PartialEq)]
        pub struct $entry<K> {
            pub key: K,
            pub value: $p,
        }

        impl<K: std::fmt::Display> std::fmt::Display for $entry<K> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}={}", self.key, $crate::rt::java::JavaToString::java_to_string(&self.value))
            }
        }

        impl<K: $crate::rt::java::JavaHash + PartialEq> $name<K> {
            /// Initial capacity 51, load factor 0.8.
            pub fn new() -> Self {
                Self::with_capacity_load(51, 0.8)
            }

            pub fn with_capacity(initial_capacity: i32) -> Self {
                Self::with_capacity_load(initial_capacity, 0.8)
            }

            pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
                $name { table: $crate::rt::hash_table::HashTable::new(initial_capacity, load_factor) }
            }

            /// Copy constructor (same table layout).
            pub fn from_map(map: &$name<K>) -> Self
            where
                K: Clone,
            {
                $name { table: $crate::rt::hash_table::HashTable::copy_from(&map.table) }
            }

            #[inline]
            pub fn size(&self) -> i32 {
                self.table.size
            }

            pub fn put(&mut self, key: K, value: $p) {
                self.table.put(key, value);
            }

            /// `put(K key, P value, P defaultValue)`: returns the old value or `default_value`.
            pub fn put_default(&mut self, key: K, value: $p, default_value: $p) -> $p {
                self.table.put(key, value).unwrap_or(default_value)
            }

            pub fn put_missing(&mut self, key: K, value: $p) {
                self.table.put_missing(key, value);
            }

            /// `putMissing(K key, P value, P defaultValue)`
            pub fn put_missing_default(&mut self, key: K, value: $p, default_value: $p) -> $p {
                match self.table.put_missing(key, value) {
                    Some(v) => *v,
                    None => default_value,
                }
            }

            /// `putAll(XMap map)`
            pub fn put_all(&mut self, map: &$name<K>)
            where
                K: Clone,
            {
                self.ensure_capacity(map.size());
                for (k, v) in map.table.iter() {
                    self.put(k.clone(), *v);
                }
            }

            /// `putAll(Object... values)`
            pub fn put_all_pairs(&mut self, values: impl IntoIterator<Item = (K, $p)>) -> &mut Self {
                for (k, v) in values {
                    self.put(k, v);
                }
                self
            }

            pub fn copy(&self) -> Self
            where
                K: Clone,
            {
                Self::from_map(self)
            }

            pub fn set(&mut self, value: &$name<K>)
            where
                K: Clone,
            {
                self.clear();
                self.put_all(value);
            }

            /// `get(K key, P defaultValue)`
            pub fn get_or(&self, key: &K, default_value: $p) -> $p {
                self.table.get(key).copied().unwrap_or(default_value)
            }

            /// `increment(K key, P defaultValue, P increment)`: returns the old value (or defaultValue).
            pub fn increment_full(&mut self, key: K, default_value: $p, increment: $p) -> $p {
                let i = self.table.locate_key(&key);
                if i >= 0 {
                    let v = &mut self.table.slots[i as usize].as_mut().unwrap().1;
                    let old = *v;
                    *v = $crate::rt::java::JavaNum::jadd(*v, increment);
                    return old;
                }
                self.table.put(key, $crate::rt::java::JavaNum::jadd(default_value, increment));
                default_value
            }

            /// `remove(K key, P defaultValue)`
            pub fn remove_or(&mut self, key: &K, default_value: $p) -> $p {
                self.table.remove(key).unwrap_or(default_value)
            }

            pub fn not_empty(&self) -> bool {
                self.table.size > 0
            }

            pub fn is_empty(&self) -> bool {
                self.table.size == 0
            }

            pub fn shrink(&mut self, maximum_capacity: i32) {
                self.table.shrink(maximum_capacity);
            }

            pub fn clear_to(&mut self, maximum_capacity: i32) {
                self.table.clear_to(maximum_capacity);
            }

            pub fn clear(&mut self) {
                self.table.clear();
            }

            pub fn contains_key(&self, key: &K) -> bool {
                self.table.contains_key(key)
            }

            pub fn ensure_capacity(&mut self, additional_capacity: i32) {
                self.table.ensure_capacity(additional_capacity);
            }

            /// Entries in Java iteration order.
            pub fn entries(&self) -> impl Iterator<Item = $entry<K>> + '_
            where
                K: Clone,
            {
                self.table.iter().map(|(k, v)| $entry { key: k.clone(), value: *v })
            }

            /// Borrowing entry iteration.
            pub fn iter(&self) -> impl Iterator<Item = (&K, $p)> {
                self.table.iter().map(|(k, v)| (k, *v))
            }

            pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut $p)> {
                self.table.iter_mut()
            }

            pub fn keys(&self) -> impl Iterator<Item = &K> {
                self.table.iter().map(|(k, _)| k)
            }

            pub fn values(&self) -> impl Iterator<Item = $p> + '_ {
                self.table.iter().map(|(_, v)| *v)
            }

            /// `keys().toSeq()`
            pub fn keys_seq(&self) -> $crate::struct_::seq::Seq<K>
            where
                K: Clone,
            {
                let mut s = $crate::struct_::seq::Seq::with_ordered_capacity(true, self.size());
                for k in self.keys() {
                    s.add(k.clone());
                }
                s
            }

            /// Iterates like Java's `entries()` and calls `remove()` whenever `f` returns true.
            pub fn iterate_remove(&mut self, f: impl FnMut(&K, &mut $p) -> bool) {
                self.table.iterate_remove(f);
            }

            /// `toString(String separator)`: Java prints from the end of the table.
            pub fn to_string_sep(&self, separator: &str) -> String
            where
                K: std::fmt::Display,
            {
                self.to_string_with(separator, false)
            }

            fn to_string_with(&self, separator: &str, braces: bool) -> String
            where
                K: std::fmt::Display,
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
                    buffer.push_str(&$crate::rt::java::JavaToString::java_to_string(v));
                }
                if braces {
                    buffer.push('}');
                }
                buffer
            }
        }

        impl<K: $crate::rt::java::JavaHash + PartialEq> $crate::rt::java::JavaHash for $name<K> {
            fn java_hash(&self) -> i32 {
                let vh: fn($p) -> i32 = $vhash;
                let mut h = self.table.size;
                for (k, v) in self.table.iter() {
                    h = h.wrapping_add(k.java_hash().wrapping_add(vh(*v)));
                }
                h
            }
        }

        impl<K: $crate::rt::java::JavaHash + PartialEq> PartialEq for $name<K> {
            fn eq(&self, other: &Self) -> bool {
                if other.size() != self.size() {
                    return false;
                }
                self.table.iter().all(|(k, v)| other.contains_key(k) && other.table.get(k) == Some(v))
            }
        }

        impl<K: $crate::rt::java::JavaHash + PartialEq + std::fmt::Display> std::fmt::Display for $name<K> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.to_string_with(", ", true))
            }
        }

        impl<K: std::fmt::Debug> std::fmt::Debug for $name<K> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_map().entries(self.table.slots.iter().flatten().map(|(k, v)| (k, v))).finish()
            }
        }
    };
}
