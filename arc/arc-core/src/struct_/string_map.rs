// port of: Arc-160.8/arc-core/src/arc/struct/StringMap.java

//! An `ObjectMap<String, String>` with typed getters. Reaches the `ObjectMap` API through `Deref`.

use std::fmt;

use super::object_map::ObjectMap;
use crate::util::strings::Strings;

#[derive(Clone, Default, PartialEq)]
pub struct StringMap {
    pub map: ObjectMap<String, String>,
}

impl std::ops::Deref for StringMap {
    type Target = ObjectMap<String, String>;
    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl std::ops::DerefMut for StringMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl StringMap {
    /// `StringMap.of(Object... values)`: values are converted with `String.valueOf`.
    pub fn of(values: &[(&str, &dyn fmt::Display)]) -> Self {
        let mut map = Self::new();
        for (k, v) in values {
            map.map.put(k.to_string(), v.to_string());
        }
        map
    }

    pub fn new() -> Self {
        StringMap { map: ObjectMap::new() }
    }

    /// Copy constructor from any `ObjectMap<String, String>`.
    pub fn from_map(map: &ObjectMap<String, String>) -> Self {
        StringMap { map: ObjectMap::from_map(map) }
    }

    fn get_str(&self, name: &str) -> &str {
        self.map.get(&name.to_string()).map_or("", |s| s.as_str())
    }

    pub fn get_bool(&self, name: &str) -> bool {
        self.get_str(name) == "true"
    }

    pub fn get_int(&self, name: &str) -> i32 {
        self.get_int_or(name, 0)
    }

    pub fn get_float(&self, name: &str) -> f32 {
        self.get_float_or(name, 0.0)
    }

    pub fn get_long(&self, name: &str) -> i64 {
        self.get_long_or(name, 0)
    }

    pub fn get_int_or(&self, name: &str, def: i32) -> i32 {
        Strings::parse_int_or(self.get_str(name), def)
    }

    pub fn get_float_or(&self, name: &str, def: f32) -> f32 {
        Strings::parse_float_or(self.get_str(name), def)
    }

    pub fn get_long_or(&self, name: &str, def: i64) -> i64 {
        Strings::parse_long_or(self.get_str(name), def)
    }
}

impl fmt::Display for StringMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.map, f)
    }
}

impl fmt::Debug for StringMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.map, f)
    }
}
