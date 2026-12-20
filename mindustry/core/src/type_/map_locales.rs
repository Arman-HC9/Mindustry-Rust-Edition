// port of: Mindustry-160.8/core/src/mindustry/type/MapLocales.java

use arc_core::core::Core;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::serialization::json_value::{JsonValue, ValueType};
use arc_core::util::serialization::json_writer::OutputType;

/// Class for storing map-specific locale bundles (`ObjectMap<String, StringMap>`).
#[derive(Clone, Default)]
pub struct MapLocales {
    pub map: ObjectMap<String, StringMap>,
}

impl std::ops::Deref for MapLocales {
    type Target = ObjectMap<String, StringMap>;
    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl std::ops::DerefMut for MapLocales {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl MapLocales {
    /// `MapLocales()`
    pub fn new() -> MapLocales {
        MapLocales { map: ObjectMap::new() }
    }

    /// `write(Json json)` as the JSON text `JsonIO.write(mapLocales)` produces.
    pub fn to_json(&self) -> String {
        let root = JsonValue::new(ValueType::object);
        for (key, value) in self.map.entries() {
            let obj = JsonValue::new(ValueType::object);
            for (k, v) in value.entries() {
                obj.add_child_named(Some(k), JsonValue::from_string(Some(v)));
            }
            root.add_child_named(Some(key), obj);
        }
        root.to_json(OutputType::json).unwrap_or_default()
    }

    /// `read(Json json, JsonValue jsonData)` on the JSON text.
    pub fn from_json(text: &str) -> MapLocales {
        let data = arc_core::util::serialization::json_reader::JsonReader::new().parse(text);
        let mut out = MapLocales::new();
        let mut value = data.child();
        while let Some(v) = value {
            let mut map = StringMap::new();

            let mut child = v.child();
            while let Some(c) = child {
                map.put(c.name().unwrap_or_default(), c.as_string().unwrap_or_default());
                child = c.next();
            }

            out.map.put(v.name().unwrap_or_default(), map);
            value = v.next();
        }
        out
    }

    /// `copy()`
    pub fn copy(&self) -> MapLocales {
        let mut out = MapLocales::new();

        for (k, v) in self.map.entries() {
            let mut map = StringMap::new();
            map.put_all(&v.map);
            out.map.put(k.clone(), map);
        }

        out
    }

    /// `getProperty(String key)`
    pub fn get_property(&self, key: &str) -> String {
        let locale = Self::current_locale();
        if !self.contains_property_in(&locale, key) {
            if self.contains_property_in("en", key) {
                return self.map.get(&"en".to_string()).unwrap().get(&key.to_string()).cloned().unwrap_or_default();
            }
            let bundle = Core::bundle();
            if bundle.has(key) {
                return bundle.get(key);
            }
            return format!("???{key}???");
        }
        self.map.get(&locale).unwrap().get(&key.to_string()).cloned().unwrap_or_default()
    }

    /// `getProperty(String locale, String key)`
    fn get_property_in(&self, locale: &str, key: &str) -> String {
        if !self.contains_property_in(locale, key) {
            if self.contains_property_in("en", key) {
                return self.map.get(&"en".to_string()).unwrap().get(&key.to_string()).cloned().unwrap_or_default();
            }
            return format!("???{key}???");
        }
        self.map.get(&locale.to_string()).unwrap().get(&key.to_string()).cloned().unwrap_or_default()
    }

    /// `containsProperty(String key)`
    pub fn contains_property(&self, key: &str) -> bool {
        self.contains_property_in(&Self::current_locale(), key) || self.contains_property_in("en", key)
    }

    /// `containsProperty(String locale, String key)`
    fn contains_property_in(&self, locale: &str, key: &str) -> bool {
        if !self.map.contains_key(&locale.to_string()) {
            return false;
        }
        self.map.get(&locale.to_string()).unwrap().contains_key(&key.to_string())
    }

    /// `getFormatted(String key, Object... args)`
    pub fn get_formatted(&self, key: &str, args: &[&dyn std::fmt::Display]) -> String {
        let locale = Self::current_locale();
        let mut result: String;
        if !self.contains_property_in(&locale, key) {
            if self.contains_property_in("en", key) {
                result = self.get_property_in("en", key);
            } else {
                return format!("???{key}???");
            }
        } else {
            result = self.get_property_in(&locale, key);
        }

        for arg in args {
            let Some(idx) = result.find('@') else { break };
            result.replace_range(idx..idx + 1, &arg.to_string());
        }

        result
    }

    /// To handle default locale properly
    /// `currentLocale()`
    pub fn current_locale() -> String {
        let locale = Core::settings().get_string("locale").unwrap_or_else(|| panic!("NullPointerException: settings locale"));
        if locale == "default" {
            return arc_core::rt::locale::Locale::get_default().get_language().to_string();
        }
        locale
    }
}
