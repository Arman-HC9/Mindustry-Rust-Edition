// port of: Mindustry-160.8/core/src/mindustry/ui/builder/MenuResult.java

use arc_core::rt::java::float_to_string;
use arc_core::struct_::object_map::ObjectMap;

/// A value in [`MenuResult::values`] (Java `Object`: `Float`, `Boolean` or `String`).
#[derive(Clone, Debug, PartialEq)]
pub enum MenuValue {
    Float(f32),
    Bool(bool),
    Str(String),
}

impl std::fmt::Display for MenuValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MenuValue::Float(v) => f.write_str(&float_to_string(*v)),
            MenuValue::Bool(v) => write!(f, "{v}"),
            MenuValue::Str(v) => f.write_str(v),
        }
    }
}

/// `MenuResult`
#[derive(Clone)]
pub struct MenuResult {
    /// Token passed to MenuBuilder.
    pub token: i64,
    /// Button that was actually clicked, or null if the dialog was closed (back button).
    pub result: Option<String>,
    /// Maps ID to element value (slider: value, text field: text, checkbox: checked)
    pub values: ObjectMap<String, MenuValue>,
}

impl MenuResult {
    /// Maximum length of result string
    pub const maxResultLen: i32 = 500;
    /// Maximum length of a single value in chars.
    pub const maxValueLen: i32 = 1000;
    /// Maximum total length of all string values in chars. This includes IDs of result values.
    pub const maxTotalStringLen: i32 = 6000;
    /// Maximum values count of any type that can be sent.
    pub const maxTotalValues: i32 = 500;

    /// Implies cancelled results.
    /// `MenuResult()`
    pub fn new() -> MenuResult {
        MenuResult { token: 0, result: None, values: ObjectMap::new() }
    }

    /// `MenuResult(String result)`
    pub fn new_result(result: Option<String>) -> MenuResult {
        MenuResult { token: 0, result, values: ObjectMap::new() }
    }

    /// @return if the dialog was closed with no choice being made.
    /// `wasCancelled()`
    pub fn was_cancelled(&self) -> bool {
        self.result.is_none()
    }

    /// @return whether the result ID matches the specified parameter.
    /// `is(String text)`
    pub fn is(&self, text: &str) -> bool {
        self.result.as_deref() == Some(text)
    }

    /// `getString(String id, String defaultValue)`
    pub fn get_string_or(&self, id: &str, default_value: &str) -> String {
        match self.values.get(&id.to_string()) {
            Some(MenuValue::Str(s)) => s.clone(),
            _ => default_value.to_string(),
        }
    }

    /// `getString(String id)`
    pub fn get_string(&self, id: &str) -> Option<String> {
        match self.values.get(&id.to_string()) {
            Some(MenuValue::Str(s)) => Some(s.clone()),
            _ => None,
        }
    }

    /// `getFloat(String id, float def)`
    pub fn get_float_or(&self, id: &str, def: f32) -> f32 {
        match self.values.get(&id.to_string()) {
            Some(MenuValue::Float(f)) => *f,
            _ => def,
        }
    }

    /// `getFloat(String id)`
    pub fn get_float(&self, id: &str) -> f32 {
        self.get_float_or(id, 0.0)
    }

    /// `getBool(String id, boolean def)`
    pub fn get_bool_or(&self, id: &str, def: bool) -> bool {
        match self.values.get(&id.to_string()) {
            Some(MenuValue::Bool(b)) => *b,
            _ => def,
        }
    }

    /// `getBool(String id)`
    pub fn get_bool(&self, id: &str) -> bool {
        self.get_bool_or(id, false)
    }
}

impl Default for MenuResult {
    fn default() -> MenuResult {
        MenuResult::new()
    }
}

impl std::fmt::Display for MenuResult {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MenuResult{{token={}, result='{}', values={}}}", self.token, self.result.as_deref().unwrap_or("null"), self.values)
    }
}
