//! Common code of the primitive-keyed, primitive-valued maps (IntIntMap, IntFloatMap): a newtype
//! over `PrimKeyMap` whose Java-style accessors return values with defaults instead of `Option`.
//! The generic `PrimKeyMap` API (entries, keys, contains_key, shrink...) is reached through `Deref`.

#[macro_export]
#[doc(hidden)]
macro_rules! prim_val_map_common {
    ($Name:ident, $K:ty, $V:ty, $P:ty, $zero:expr, $vhash:expr, $vfmt:expr) => {
        #[derive(Clone, Default)]
        pub struct $Name {
            pub(crate) map: $crate::rt::prim_key_map::PrimKeyMap<$K, $V, $P>,
        }

        impl std::ops::Deref for $Name {
            type Target = $crate::rt::prim_key_map::PrimKeyMap<$K, $V, $P>;
            fn deref(&self) -> &Self::Target {
                &self.map
            }
        }

        impl std::ops::DerefMut for $Name {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.map
            }
        }

        impl $Name {
            /// Initial capacity 51, load factor 0.8.
            pub fn new() -> Self {
                $Name { map: $crate::rt::prim_key_map::PrimKeyMap::new() }
            }

            pub fn with_capacity(initial_capacity: i32) -> Self {
                $Name { map: $crate::rt::prim_key_map::PrimKeyMap::with_capacity(initial_capacity) }
            }

            pub fn with_capacity_load(initial_capacity: i32, load_factor: f32) -> Self {
                $Name { map: $crate::rt::prim_key_map::PrimKeyMap::with_capacity_load(initial_capacity, load_factor) }
            }

            /// Copy constructor.
            pub fn from_map(map: &$Name) -> Self {
                $Name { map: $crate::rt::prim_key_map::PrimKeyMap::from_map(&map.map) }
            }

            /// `increment(int key, V increment)` (default value 0)
            pub fn increment_by(&mut self, key: $K, increment: $V) -> $V {
                self.increment_full(key, $zero, increment)
            }

            /// Returns the key's current value and increments the stored value. If the key is not in the map,
            /// defaultValue + increment is put into the map and defaultValue is returned.
            pub fn increment_full(&mut self, key: $K, default_value: $V, increment: $V) -> $V {
                match self.map.get(key).copied() {
                    Some(old_value) => {
                        self.map.put(key, old_value + increment);
                        old_value
                    }
                    None => {
                        self.map.put(key, default_value + increment);
                        default_value
                    }
                }
            }

            /// `put(key, value)`
            pub fn put(&mut self, key: $K, value: $V) {
                self.map.put(key, value);
            }

            /// `put(key, value, defaultValue)`: returns the old value, or `default_value` if there was none.
            pub fn put_or(&mut self, key: $K, value: $V, default_value: $V) -> $V {
                self.map.put(key, value).unwrap_or(default_value)
            }

            /// `putMissing(key, value)`: returns the existing value, or `value` if it was inserted.
            pub fn put_missing(&mut self, key: $K, value: $V) -> $V {
                self.put_missing_or(key, value, value)
            }

            /// `putMissing(key, value, defaultValue)`
            pub fn put_missing_or(&mut self, key: $K, value: $V, default_value: $V) -> $V {
                match self.map.put_missing(key, value) {
                    Some(v) => *v,
                    None => default_value,
                }
            }

            pub fn put_all(&mut self, map: &$Name) {
                self.map.put_all(&map.map);
            }

            /// `get(key)`: the value, or 0.
            pub fn get(&self, key: $K) -> $V {
                self.get_or(key, $zero)
            }

            /// `get(key, defaultValue)`
            pub fn get_or(&self, key: $K, default_value: $V) -> $V {
                self.map.get(key).copied().unwrap_or(default_value)
            }

            /// `remove(key)`: the removed value, or 0.
            pub fn remove(&mut self, key: $K) -> $V {
                self.remove_or(key, $zero)
            }

            /// `remove(key, defaultValue)`
            pub fn remove_or(&mut self, key: $K, default_value: $V) -> $V {
                self.map.remove(key).unwrap_or(default_value)
            }

            /// Returns the key for the specified value, or `not_found`.
            pub fn find_key(&self, value: $V, not_found: $K) -> $K {
                self.map.find_key_by(|v| *v == value).unwrap_or(not_found)
            }

            /// `keys().toArray()`
            pub fn keys_seq(&self) -> $crate::struct_::int_seq::IntSeq {
                let mut s = $crate::struct_::int_seq::IntSeq::with_ordered_capacity(true, self.size());
                for k in self.map.keys() {
                    s.add(k);
                }
                s
            }

            /// Java `toString()`.
            pub fn java_to_string(&self) -> String {
                let vfmt: fn($V) -> String = $vfmt;
                self.map.java_to_string_with(|k, v| format!("{}={}", k, vfmt(*v)))
            }
        }

        impl $crate::rt::java::JavaHash for $Name {
            fn java_hash(&self) -> i32 {
                let vhash: fn($V) -> i32 = $vhash;
                let mut h = self.size();
                if let Some(z) = &self.map.zero_value {
                    h = h.wrapping_add(vhash(*z));
                }
                for (k, v) in self.map.table.iter() {
                    h = h.wrapping_add(k.wrapping_mul(31).wrapping_add(vhash(*v)));
                }
                h
            }
        }

        impl PartialEq for $Name {
            fn eq(&self, other: &Self) -> bool {
                self.map.equals_by(&other.map, |a, b| a == b)
            }
        }

        impl std::fmt::Display for $Name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.java_to_string())
            }
        }

        impl std::fmt::Debug for $Name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_map().entries(self.map.entries()).finish()
            }
        }
    };
}
