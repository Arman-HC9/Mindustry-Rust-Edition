// port of: Arc-160.8/arc-core/src/arc/util/serialization/Json.java (the reflective part used by `ContentParser`)

//! Port notes: Java sets fields by reflection (`Json.readFields`, `Json.readValue(Class, ...)`). The port replaces reflection by
//! generated tables (`tools/gen-fields.py` → `class_tables.rs`): `FieldTable` is the field list of one class (with a link to its
//! superclass), `JsonSlot` assigns a field cell from a JSON value and `FromJson` is `Json.readValue` for one static type.
//! Errors are the messages of the Java exceptions (`Result<_, String>`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::util::serialization::json_value::JsonValue;

use crate::mod_::content_parser::ContentParser;

/// The context of a parse: the parser (current mod, file, deferred reads).
pub struct ParseCx<'a> {
    pub parser: &'a ContentParser,
}

/// `Json.readValue(type, ...)` for one static type.
pub trait FromJson: Sized {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String>;

    /// The `{add: [...]}` syntax of `readFields` for collections: appends to the current value. `None` for types that cannot merge.
    fn add_from_json(_current: &mut Self, _v: &JsonValue, _cx: &ParseCx) -> Option<Result<(), String>> {
        None
    }
}

/// A field cell that can be assigned from JSON.
pub trait JsonSlot {
    fn set_json(&self, v: &JsonValue, cx: &ParseCx) -> Result<(), String>;
}

impl<T: FromJson + Copy> JsonSlot for Cell<T> {
    fn set_json(&self, v: &JsonValue, cx: &ParseCx) -> Result<(), String> {
        self.set(T::from_json(v, cx)?);
        Ok(())
    }
}

impl<T: FromJson> JsonSlot for RefCell<T> {
    fn set_json(&self, v: &JsonValue, cx: &ParseCx) -> Result<(), String> {
        if v.is_object() {
            if let Some(add) = v.get("add") {
                // `child.isObject() && child.has("add") && Seq/ObjectSet`: read the added elements and append them
                if let Some(r) = T::add_from_json(&mut self.borrow_mut(), &add, cx) {
                    return r;
                }
            }
        }
        *self.borrow_mut() = T::from_json(v, cx)?;
        Ok(())
    }
}

/// The reflected fields of one class and the link to its superclass (`Json.getFields`).
pub trait FieldTable {
    /// Sets the field `name` declared by this class, or `None` if this class does not declare it.
    fn set_own(&self, name: &str, v: &JsonValue, cx: &ParseCx) -> Option<Result<(), String>>;
    fn parent(&self) -> Option<&dyn FieldTable> {
        None
    }
    /// The JSON text of a primitive field declared by this class (for the script bindings), or `None`.
    fn get_own(&self, _name: &str) -> Option<String> {
        None
    }
    /// `getClass().getSimpleName()`
    fn class_name(&self) -> &'static str;

    /// Calls `f` with the Java name and the value (its cell) of every field declared by this class that the port has.
    fn each_own(&self, _f: &mut dyn FnMut(&'static str, &dyn std::any::Any)) {}

    /// Whether the field `name` declared by this class is annotated with `@NoPatch` (or its class is).
    fn no_patch_own(&self, _name: &str) -> bool {
        false
    }

    /// Applies a data patch to the field `name` declared by this class (see `patch_fields`); `false` if this class does not declare it.
    fn patch_own(&'static self, _name: &str, _at: &str, _path: &[&str], _v: &JsonValue, _cx: &crate::mod_::patch_fields::PatchCx) -> bool {
        false
    }
}

/// `Class.isAssignableFrom(object.getClass())`, by simple name.
pub fn instance_of(obj: &dyn FieldTable, class: &str) -> bool {
    let mut cur = Some(obj);
    while let Some(t) = cur {
        if t.class_name() == class {
            return true;
        }
        cur = t.parent();
    }
    false
}

/// Reads a field of the object or of its superclasses as JSON text.
pub fn get_field(obj: &dyn FieldTable, name: &str) -> Option<String> {
    let mut cur: Option<&dyn FieldTable> = Some(obj);
    while let Some(c) = cur {
        if let Some(r) = c.get_own(name) {
            return Some(r);
        }
        cur = c.parent();
    }
    None
}

/// A field cell that can be read as JSON text.
pub trait JsonGetSlot {
    fn get_json(&self) -> String;
}

macro_rules! json_get_cell {
    ($($t:ty),*) => {$(
        impl JsonGetSlot for Cell<$t> {
            fn get_json(&self) -> String {
                format!("{}", self.get())
            }
        }
    )*};
}
json_get_cell!(i32, i16, i64, i8, bool);

impl JsonGetSlot for Cell<f32> {
    fn get_json(&self) -> String {
        let v = self.get();
        if v.is_finite() { format!("{v}") } else { "null".to_string() }
    }
}

impl JsonGetSlot for RefCell<String> {
    fn get_json(&self) -> String {
        json_quote(&self.borrow())
    }
}

/// A JSON string literal.
pub fn json_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Sets a field of the object or of its superclasses; `None` if no class of the hierarchy has it.
pub fn set_field(obj: &dyn FieldTable, name: &str, v: &JsonValue, cx: &ParseCx) -> Option<Result<(), String>> {
    let mut cur: Option<&dyn FieldTable> = Some(obj);
    while let Some(c) = cur {
        if let Some(r) = c.set_own(name, v, cx) {
            return Some(r);
        }
        cur = c.parent();
    }
    None
}

/// `ContentParser.readFields(Object object, JsonValue jsonMap)` without the research part: unknown fields only warn
/// (`ignoreUnknownFields`).
pub fn read_fields(obj: &dyn FieldTable, json_map: &JsonValue, cx: &ParseCx) -> Result<(), String> {
    read_fields_with(obj, json_map, cx, true)
}

/// `Json.readFields(Object object, JsonValue jsonMap)`: for the classes without a parser of their own; unknown fields are ignored.
pub fn read_fields_json(obj: &dyn FieldTable, json_map: &JsonValue, cx: &ParseCx) -> Result<(), String> {
    read_fields_with(obj, json_map, cx, false)
}

fn read_fields_with(obj: &dyn FieldTable, json_map: &JsonValue, cx: &ParseCx, warn: bool) -> Result<(), String> {
    if !json_map.is_object() {
        return Err(format!("SerializationException: Expecting an object, but found: '{}'", json_map.to_json(arc_core::util::serialization::json_writer::OutputType::json).unwrap_or_default()));
    }
    let mut child = json_map.child();
    while let Some(c) = child {
        let name = c.name().unwrap_or_default().replace(' ', "_");
        match set_field(obj, &name, &c, cx) {
            None if warn => cx.parser.warn_unknown_field(&c.name().unwrap_or_default(), obj.class_name()),
            None | Some(Ok(())) => {}
            Some(Err(e)) => return Err(format!("{e}\n\t({} ({}))", name, obj.class_name())),
        }
        child = c.next();
    }
    Ok(())
}

// ---- primitives

impl FromJson for f32 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<f32, String> {
        number(v).map(|d| d as f32)
    }
}

impl FromJson for f64 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<f64, String> {
        number(v)
    }
}

impl FromJson for i32 {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<i32, String> {
        // `try to parse env bits`: an array of `Env` names
        if v.is_array() {
            let mut value = 0;
            let mut c = v.child();
            while let Some(s) = c {
                if !s.is_string() {
                    return Err(format!("SerializationException: Integer bitfield values must all be strings. Found: {}", s.as_string().unwrap_or_default()));
                }
                value |= cx.parser.env_bit(&s.as_string().unwrap_or_default())?;
                c = s.next();
            }
            return Ok(value);
        }
        number(v).map(|d| d as i64 as i32)
    }
}

impl FromJson for i16 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<i16, String> {
        number(v).map(|d| d as i64 as i16)
    }
}

impl FromJson for i64 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<i64, String> {
        number(v).map(|d| d as i64)
    }
}

impl FromJson for i8 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<i8, String> {
        number(v).map(|d| d as i64 as i8)
    }
}

impl FromJson for bool {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<bool, String> {
        if v.is_boolean() || v.is_string() || v.is_number() {
            Ok(v.as_boolean())
        } else {
            Err(format!("SerializationException: Unable to convert value to required type: {}", describe(v)))
        }
    }
}

impl FromJson for String {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<String, String> {
        if v.is_null() {
            return Err("NullPointerException".to_string());
        }
        Ok(v.as_string().unwrap_or_default())
    }
}

fn describe(v: &JsonValue) -> String {
    v.as_string().unwrap_or_else(|| "null".to_string())
}

fn number(v: &JsonValue) -> Result<f64, String> {
    if v.is_number() {
        Ok(v.as_double())
    } else if v.is_string() {
        v.as_string().unwrap_or_default().trim().parse::<f64>().map_err(|e| format!("NumberFormatException: {e}"))
    } else {
        Err(format!("SerializationException: Unable to convert value to required type: {}", describe(v)))
    }
}

impl<T: FromJson> FromJson for Option<T> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Option<T>, String> {
        if v.is_null() {
            Ok(None)
        } else {
            T::from_json(v, cx).map(Some)
        }
    }
}

impl<T: FromJson> FromJson for Vec<T> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Vec<T>, String> {
        if !v.is_array() {
            return Err(format!("SerializationException: Expected an array: {}", describe(v)));
        }
        let mut out = Vec::new();
        let mut c = v.child();
        while let Some(e) = c {
            out.push(T::from_json(&e, cx)?);
            c = e.next();
        }
        Ok(out)
    }

    fn add_from_json(current: &mut Vec<T>, v: &JsonValue, cx: &ParseCx) -> Option<Result<(), String>> {
        Some(Vec::<T>::from_json(v, cx).map(|more| current.extend(more)))
    }
}

/// `EnumSet<T>`: an array of constant names; `null` is rejected like Java's null-field check.
impl<T: FromJson + arc_core::rt::java::JavaEnum> FromJson for arc_core::struct_::enum_set::EnumSet<T> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        if v.is_null() {
            return Err("RuntimeException: the field is missing! it cannot be null.".to_string());
        }
        Ok(arc_core::struct_::enum_set::EnumSet::of(&Vec::<T>::from_json(v, cx)?))
    }
}

/// A map field kept as an ordered list of entries (`ObjectMap<K, V>`): `{name: value, ...}`, the keys being read like `K`.
pub struct MapEntries<K, V>(pub Vec<(K, V)>);

/// `Json.readValue(ObjectMap...)`: an object whose keys are content names.
pub fn map_from_json<K: FromJson, V: FromJson>(v: &JsonValue, cx: &ParseCx) -> Result<Vec<(K, V)>, String> {
    if !v.is_object() {
        return Err(format!("SerializationException: Expected an object: {}", describe(v)));
    }
    let mut out = Vec::new();
    let mut c = v.child();
    while let Some(e) = c {
        let key = JsonValue::from_string(Some(&e.name().unwrap_or_default()));
        out.push((K::from_json(&key, cx)?, V::from_json(&e, cx)?));
        c = e.next();
    }
    Ok(out)
}

impl<K: FromJson, V: FromJson> FromJson for MapEntries<K, V> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, String> {
        map_from_json(v, cx).map(MapEntries)
    }
}

impl<T: FromJson> FromJson for Rc<T> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Rc<T>, String> {
        T::from_json(v, cx).map(Rc::new)
    }
}

impl FromJson for Color {
    /// `classParsers.put(Color.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Color, String> {
        if v.is_number() {
            let len = v.as_string().unwrap_or_default().chars().count();
            if len != 6 && len != 8 {
                cx.parser.warn_in_file(&format!("Colors should strings, not numbers. Make sure you have quotes around the value, or they will not be parsed correctly: '{v}'"));
            }
        }
        Ok(Color::value_of(&v.as_string().unwrap_or_default()))
    }
}

/// `Json.readValue(Enum)`: the constant is looked up by name.
pub fn enum_from_json<T: arc_core::rt::java::JavaEnum>(v: &JsonValue, type_name: &str) -> Result<T, String> {
    let name = v.as_string().unwrap_or_default();
    T::ALL.iter().copied().find(|e| e.java_name() == name).ok_or_else(|| format!("SerializationException: Unable to find enum constant {name} in {type_name}"))
}

/// A freshly constructed object with the field table of its most derived class (`make(type)`).
pub struct Made<T> {
    pub obj: T,
    pub fields: &'static dyn FieldTable,
}

/// Assigns a map field kept as an ordered entry list (`ammoTypes: {copper: {...}}`).
pub fn set_map_entries<K: FromJson, V: FromJson>(slot: &RefCell<Vec<(K, V)>>, v: &JsonValue, cx: &ParseCx) -> Result<(), String> {
    *slot.borrow_mut() = map_from_json(v, cx)?;
    Ok(())
}
