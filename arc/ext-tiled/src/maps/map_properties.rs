// port of: Arc-160.8/extensions/tiled/src/arc/maps/MapProperties.java

//! Set of string indexed values representing map elements' properties, allowing to retrieve the values in a typesafe
//! way.
//!
//! Port notes: the Java values are `Object`s; the loader stores strings, ints, floats, booleans and colors: the
//! [`MapValue`] enum. `get<T>` casts become the typed getters.

use arc_core::graphics::color::Color;
use arc_core::struct_::object_map::ObjectMap;

/// A property value (`Object`).
#[derive(Clone, Debug, PartialEq)]
pub enum MapValue {
    /// `null` (a property without value)
    Null,
    Str(String),
    Int(i32),
    Float(f32),
    Bool(bool),
    Color(Color),
}

#[derive(Clone, Default)]
pub struct MapProperties {
    properties: ObjectMap<String, MapValue>,
}

impl MapProperties {
    /// Creates an empty properties set
    pub fn new() -> Self {
        Self::default()
    }

    /// @return true if and only if the property exists
    pub fn contains_key(&self, key: &str) -> bool {
        self.properties.contains_key(&key.to_string())
    }

    /// @return the value for that key, null if the key doesn't exist
    pub fn get(&self, key: &str) -> Option<&MapValue> {
        self.properties.get(&key.to_string())
    }

    /// `(Integer)get(key)`; panics like a `ClassCastException` on another type.
    pub fn get_int(&self, key: &str) -> Option<i32> {
        self.get(key).map(|v| match v {
            MapValue::Int(i) => *i,
            other => panic!("ClassCastException: {other:?} cannot be cast to java.lang.Integer"),
        })
    }

    /// `(Float)get(key)`
    pub fn get_float(&self, key: &str) -> Option<f32> {
        self.get(key).map(|v| match v {
            MapValue::Float(f) => *f,
            other => panic!("ClassCastException: {other:?} cannot be cast to java.lang.Float"),
        })
    }

    /// `(String)get(key)`
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key).map(|v| match v {
            MapValue::Str(s) => s.as_str(),
            other => panic!("ClassCastException: {other:?} cannot be cast to java.lang.String"),
        })
    }

    /// `(Boolean)get(key)`
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).map(|v| match v {
            MapValue::Bool(b) => *b,
            other => panic!("ClassCastException: {other:?} cannot be cast to java.lang.Boolean"),
        })
    }

    /// @return the value for the key or the default value if the key doesn't exist (`get(String key, T defaultValue)`)
    pub fn get_or(&self, key: &str, default_value: MapValue) -> MapValue {
        self.get(key).cloned().unwrap_or(default_value)
    }

    pub fn put(&mut self, key: &str, value: MapValue) {
        self.properties.put(key.to_string(), value);
    }

    /// @param properties set of properties to be added
    pub fn put_all(&mut self, properties: &MapProperties) {
        self.properties.put_all(&properties.properties);
    }

    /// @param key property name to be removed
    pub fn remove(&mut self, key: &str) {
        self.properties.remove(&key.to_string());
    }

    /// Removes all properties
    pub fn clear(&mut self) {
        self.properties.clear();
    }

    /// @return iterator for the property names
    pub fn get_keys(&self) -> impl Iterator<Item = &String> {
        self.properties.keys()
    }

    /// @return iterator to properties' values
    pub fn get_values(&self) -> impl Iterator<Item = &MapValue> {
        self.properties.values()
    }
}
