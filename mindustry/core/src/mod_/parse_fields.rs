// port of: Arc-160.8/arc-core/src/arc/util/serialization/Json.java (the reflective part used by `ContentParser`)

//! Port notes: Java sets fields by reflection (`Json.readFields`, `Json.readValue(Class, ...)`). The port replaces reflection by
//! generated tables (`tools/gen-fields.py` → `class_tables.rs`): `FieldTable` is the field list of one class (with a link to its
//! superclass), `JsonSlot` assigns a field cell from a JSON value and `FromJson` is `Json.readValue` for one static type.
//! Errors are the Java exceptions ([`Throwable`]): a `SerializationException` collects the fields that lead to it ("Serialization trace").

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::rt::java;
use arc_core::rt::throwable::{try_catch, Throwable};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::JsonValue;

use crate::mod_::content_parser::ContentParser;

/// The context of a parse: the parser (current mod, file, deferred reads).
pub struct ParseCx<'a> {
    pub parser: &'a ContentParser,
}

/// How `readFields` completes a collection instead of replacing it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Extend {
    /// Not a collection.
    Never,
    /// `{add: [...]}`, for a `Seq` or an `ObjectSet`.
    List,
    /// `{add: true, ...}`, for a map.
    Map,
}

/// `Json.readValue(type, ...)` for one static type.
pub trait FromJson: Sized {
    const EXTEND: Extend = Extend::Never;

    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Self, Throwable>;

    /// `addAll(more)`, `putAll(more)`
    fn merge(&mut self, _more: Self) {}
}

/// A field cell that can be assigned from JSON.
pub trait JsonSlot {
    fn set_json(&self, v: &JsonValue, cx: &ParseCx) -> Result<(), Throwable>;
}

impl<T: FromJson + Copy> JsonSlot for Cell<T> {
    fn set_json(&self, v: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
        self.set(T::from_json(v, cx)?);
        Ok(())
    }
}

/// The value to add to a collection for the `add` syntaxes; `None` if `v` replaces the whole value.
fn read_addition<T: FromJson>(v: &JsonValue, cx: &ParseCx) -> Option<Result<T, Throwable>> {
    let add = if v.is_object() { v.get("add")? } else { return None };
    match T::EXTEND {
        Extend::List => Some(T::from_json(&add, cx)),
        Extend::Map if add.is_boolean() && add.as_boolean() => {
            v.remove("add");
            Some(T::from_json(v, cx))
        }
        _ => None,
    }
}

impl<T: FromJson> JsonSlot for RefCell<T> {
    fn set_json(&self, v: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
        if let Some(more) = read_addition::<T>(v, cx) {
            let more = more?;
            self.borrow_mut().merge(more);
        } else {
            let value = T::from_json(v, cx)?;
            *self.borrow_mut() = value;
        }
        Ok(())
    }
}

/// The reflected fields of one class and the link to its superclass (`Json.getFields`).
pub trait FieldTable {
    /// Sets the field `name` declared by this class, or `None` if this class does not declare it.
    fn set_own(&self, name: &str, v: &JsonValue, cx: &ParseCx) -> Option<Result<(), Throwable>>;
    fn parent(&self) -> Option<&dyn FieldTable> {
        None
    }
    /// The JSON text of a primitive field declared by this class (for the script bindings), or `None`.
    fn get_own(&self, _name: &str) -> Option<String> {
        None
    }
    /// `getClass().getSimpleName()`
    fn class_name(&self) -> &'static str;
    /// `getClass().getName()` (Java's anonymous subclasses are named like their superclass)
    fn java_name(&self) -> &'static str;

    /// `toString()`: the default one of `Object`, or the name of a content.
    fn text(&self) -> String {
        default_text(self.java_name(), std::ptr::from_ref(self).addr())
    }

    /// The first field declared by this class that is null although it is not `@Nullable`.
    fn missing_own(&self) -> Option<&'static str> {
        None
    }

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
pub fn set_field(obj: &dyn FieldTable, name: &str, v: &JsonValue, cx: &ParseCx) -> Option<Result<(), Throwable>> {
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
pub fn read_fields(obj: &dyn FieldTable, json_map: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
    if !json_map.is_object() {
        return Err(format!("SerializationException: Expecting an object, but found: '{json_map}'").into());
    }
    json_map.remove("research");
    let null = read_each(json_map, obj.java_name(), |name, v| set_field(obj, name, v, cx), |name| cx.parser.warn_unknown_field(name, obj.class_name()))?;
    reject_null(obj, null)
}

/// What a class parser does with the object it made: `readFields(result, data)`, then the `checkNullFields(result)` of `readValue`.
pub fn read_object(obj: &dyn FieldTable, json_map: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
    read_fields(obj, json_map, cx)?;
    check_null_fields(obj)
}

/// `Json.readValue` of a class without a parser of its own: `Json.readFields`, which ignores the unknown fields, then `checkNullFields`.
pub fn read_object_json(obj: &dyn FieldTable, v: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
    not_an_object(v, obj.java_name())?;
    let null = read_each(v, obj.java_name(), |name, v| set_field(obj, name, v, cx), |_| {})?;
    reject_null(obj, null)?;
    check_null_fields(obj)
}

/// `Json.readValue` of a class that the port keeps by value. `set` assigns a field; `missing` names a field that must not stay null.
pub fn read_struct<T>(mut object: T, v: &JsonValue, class: &str, set: impl Fn(&mut T, &str, &JsonValue) -> Option<Result<(), Throwable>>, missing: impl Fn(&T) -> Option<&'static str>) -> Result<T, Throwable> {
    not_an_object(v, class)?;
    let null = read_each(v, class, |name, v| set(&mut object, name, v), |_| {})?;
    match null.or_else(|| missing(&object).map(String::from)) {
        Some(field) => Err(missing_field(simple_name(class), &default_text(class, std::ptr::from_ref(&object).addr()), &field)),
        None => Ok(object),
    }
}

/// Implements `FromJson` (`Json.readValue`) for a class kept by value: its Java name, a new object, the fields by their Java names (with the
/// class of the elements of an array) and those that must not stay null. `shorthand` is the field of the first part of `"copper/5"`.
macro_rules! struct_from_json {
    ($t:ty, $class:literal, $default:expr, $(shorthand $key:literal,)? { $($java:literal => $field:ident $([$component:literal])?),* $(,)? } $(, required { $($required:literal => $slot:ident),* })?) => {
        impl $crate::mod_::parse_fields::FromJson for $t {
            fn from_json(v: &arc_core::util::serialization::json_value::JsonValue, cx: &$crate::mod_::parse_fields::ParseCx) -> Result<Self, arc_core::rt::throwable::Throwable> {
                $(
                    if let Some((name, amount)) = $crate::mod_::parse_fields::split_amount(v)? {
                        let object = format!("{{{}: {name}, amount: {amount}}}", $key);
                        return Self::from_json(&$crate::mod_::parse_fields::parse_shorthand(&object)?, cx);
                    }
                )?
                $crate::mod_::parse_fields::read_struct(
                    $default,
                    v,
                    $class,
                    |o: &mut $t, name, value| {
                        Some(match name {
                            $($java => struct_from_json!(@read o.$field, value, cx $(, $component)?),)*
                            _ => return None,
                        })
                    },
                    |_o| {
                        $($(
                            if _o.$slot.is_none() {
                                return Some($required);
                            }
                        )*)?
                        None
                    },
                )
            }
        }
    };
    (@read $slot:expr, $value:expr, $cx:expr) => {
        $crate::mod_::parse_fields::FromJson::from_json($value, $cx).map(|x| $slot = x)
    };
    (@read $slot:expr, $value:expr, $cx:expr, $component:literal) => {
        $crate::mod_::parse_fields::array_from_json($value, $cx, $component).map(|x| $slot = x)
    };
}
pub(crate) use struct_from_json;

/// The loop of `readFields`: `set` assigns a field (`None`: the class does not have it). Returns the first field that got a `null` it cannot
/// have.
fn read_each(json_map: &JsonValue, class: &str, mut set: impl FnMut(&str, &JsonValue) -> Option<Result<(), Throwable>>, unknown: impl Fn(&str)) -> Result<Option<String>, Throwable> {
    let mut null_field = None;
    let mut child = json_map.child();
    while let Some(c) = child {
        let json_name = c.name().unwrap_or_default();
        let name = json_name.replace(' ', "_");
        match try_catch(|| set(&name, &c)).unwrap_or_else(|e| Some(Err(e))) {
            None => unknown(&json_name),
            Some(Ok(())) => {}
            Some(Err(e)) if is_null_value(&e) => null_field = null_field.or(Some(name)),
            Some(Err(e)) => return Err(field_error(e, &c, &name, class)),
        }
        child = c.next();
    }
    Ok(null_field)
}

/// The `catch` blocks of `readFields`: a `SerializationException` gets the field in its trace, any other exception becomes the cause of one.
pub fn field_error(e: Throwable, child: &JsonValue, field: &str, class: &str) -> Throwable {
    let mut ex = e;
    if ex.simple_name() != "SerializationException" {
        ex = Throwable::from("SerializationException: ").with_cause(ex);
        ex.add_trace(&child.trace());
    }
    ex.add_trace(&format!("{field} ({class})"));
    ex
}

// ---- `checkNullFields`

/// `Object.toString()`
fn default_text(class: &str, address: usize) -> String {
    format!("{class}@{:x}", address as u32)
}

/// `Class.getSimpleName()`
fn simple_name(class: &str) -> &str {
    class.rsplit(['.', '$']).next().unwrap_or(class)
}

/// `checkNullFields(Object object)`
pub fn check_null_fields(obj: &dyn FieldTable) -> Result<(), Throwable> {
    let mut classes = vec![obj];
    while let Some(parent) = classes[classes.len() - 1].parent() {
        classes.push(parent);
    }
    reject_null(obj, classes.iter().rev().find_map(|class| class.missing_own()).map(String::from))
}

fn reject_null(obj: &dyn FieldTable, null_field: Option<String>) -> Result<(), Throwable> {
    null_field.map_or(Ok(()), |field| Err(missing_field(obj.class_name(), &obj.text(), &field)))
}

/// The exception of `checkNullFields`; `text` is `object.toString()`.
pub fn missing_field(class: &str, text: &str, field: &str) -> Throwable {
    Throwable::wrapping(Throwable::runtime(format!("'{field}' in {class} is missing! {text}.{field} cannot be null.")))
}

// ---- the conversions of `Json.readValue`

/// The "class" of the error of a value that Java reads as `null`: `readFields` reports the field once the object is complete.
const NULL_VALUE: &str = "null";

/// `readValue` returned `null` for a type that the port cannot make null.
pub fn null_value() -> Throwable {
    Throwable::new(NULL_VALUE, None)
}

pub fn is_null_value(e: &Throwable) -> bool {
    e.class_name == NULL_VALUE
}

/// What `readValue` answers to a value that is not an object, for a class with fields.
fn not_an_object(v: &JsonValue, class: &str) -> Result<(), Throwable> {
    if v.is_object() {
        Ok(())
    } else if v.is_array() {
        Err(wrong_type(v, class))
    } else if v.is_null() {
        Err(null_value())
    } else {
        Err(cannot_convert(v, class))
    }
}

/// `new SerializationException("Unable to convert value to required type: ...")`: an array for a type that is not a collection.
pub fn wrong_type(v: &JsonValue, java_type: &str) -> Throwable {
    format!("SerializationException: Unable to convert value to required type: {v} ({java_type})").into()
}

/// `new SerializationException("Unable to convert '...' to ...")`: a text (or a number) that the type does not know.
pub fn cannot_convert(v: &JsonValue, java_type: &str) -> Throwable {
    // (numbers and booleans were turned into nameless strings)
    let shown = if v.is_string() { v.to_string() } else { v.as_string().unwrap_or_default() };
    format!("SerializationException: Unable to convert '{shown}' to {java_type}").into()
}

/// `newInstance(type)` of a type without a constructor: an object for a primitive or an array.
pub fn cannot_construct(java_type: &str) -> Throwable {
    Throwable::from(format!("SerializationException: Error constructing instance of class: {java_type}")).with_cause(format!("NoSuchMethodException: {java_type}.<init>()").into())
}

/// `throw new RuntimeException(e)` of `field(Class<?> type, String name)` for a constant that does not exist.
pub fn no_such_field(name: &str) -> Throwable {
    Throwable::wrapping(format!("NoSuchFieldException: {name}").into())
}

/// Parses the text that a shorthand (`copper/5`) stands for.
pub fn parse_shorthand(text: &str) -> Result<JsonValue, Throwable> {
    try_catch(|| JsonReader::new().parse(text))
}

/// `"name/amount"`: `split("/")` and its first two elements.
pub fn split_amount(v: &JsonValue) -> Result<Option<(String, String)>, Throwable> {
    let text = if v.is_string() { v.as_string().unwrap_or_default() } else { return Ok(None) };
    if !text.contains('/') {
        return Ok(None);
    }
    let mut parts = text.trim_end_matches('/').split('/');
    match (parts.next(), parts.next()) {
        (Some(name), Some(amount)) => Ok(Some((name.to_string(), amount.to_string()))),
        _ => Err("ArrayIndexOutOfBoundsException: Index 1 out of bounds for length 1".into()),
    }
}

/// A primitive: a number, or a text that `parse` accepts.
fn primitive<T>(v: &JsonValue, java_type: &str, of_number: impl Fn(&JsonValue) -> T, parse: impl Fn(&str) -> Option<T>) -> Result<T, Throwable> {
    if v.is_object() {
        Err(cannot_construct(java_type))
    } else if v.is_array() {
        Err(wrong_type(v, java_type))
    } else if v.is_null() {
        Err(format!("IllegalArgumentException: Can not set {java_type} field to null value").into())
    } else if v.is_number() {
        Ok(of_number(v))
    } else {
        parse(&v.as_string().unwrap_or_default()).ok_or_else(|| cannot_convert(v, java_type))
    }
}

impl FromJson for f32 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<f32, Throwable> {
        primitive(v, "float", |v| v.as_float(), |s| java::parse_float(s.strip_suffix("f,").unwrap_or(s)).ok())
    }
}

impl FromJson for f64 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<f64, Throwable> {
        primitive(v, "double", |v| v.as_double(), |s| java::parse_double(s).ok())
    }
}

impl FromJson for i32 {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<i32, Throwable> {
        //try to parse env bits
        if v.is_array() {
            let mut value = 0;
            for s in v.iter() {
                if !s.is_string() {
                    return Err(format!("SerializationException: Integer bitfield values must all be strings. Found: {s}").into());
                }
                value |= cx.parser.env_bit(&s.as_string().unwrap_or_default())?;
            }
            return Ok(value);
        }
        primitive(v, "int", |v| v.as_int(), |s| java::parse_int(s, 10).ok())
    }
}

impl FromJson for i16 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<i16, Throwable> {
        primitive(v, "short", |v| v.as_short(), |s| java::parse_short(s).ok())
    }
}

impl FromJson for i64 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<i64, Throwable> {
        primitive(v, "long", |v| v.as_long(), |s| java::parse_long(s, 10).ok())
    }
}

impl FromJson for i8 {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<i8, Throwable> {
        primitive(v, "byte", |v| v.as_byte(), |s| java::parse_byte(s).ok())
    }
}

impl FromJson for bool {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<bool, Throwable> {
        if v.is_boolean() {
            return Ok(v.as_boolean());
        }
        // (a number becomes a text that is not "true")
        primitive(v, "boolean", |_| false, |s| Some(s.eq_ignore_ascii_case("true")))
    }
}

impl FromJson for String {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<String, Throwable> {
        let mut text = v.clone();
        while text.is_object() {
            // `readValue("value", type, jsonData)`
            text = text.get("value").ok_or_else(null_value)?;
        }
        if text.is_array() {
            return Err(wrong_type(&text, "java.lang.String"));
        }
        text.as_string().ok_or_else(null_value)
    }
}

impl<T: FromJson> FromJson for Option<T> {
    const EXTEND: Extend = T::EXTEND;

    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Option<T>, Throwable> {
        match T::from_json(v, cx) {
            Err(e) if is_null_value(&e) => Ok(None),
            other => other.map(Some),
        }
    }

    fn merge(&mut self, more: Option<T>) {
        match (self, more) {
            (Some(current), Some(more)) => current.merge(more),
            (none, more) => *none = more,
        }
    }
}

/// A `Seq`, or one of the arrays and `ObjectSet`s that the port keeps as lists (see `set_array`, `set_object_set`).
impl<T: FromJson> FromJson for Vec<T> {
    const EXTEND: Extend = Extend::List;

    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Vec<T>, Throwable> {
        list_from_json(v, cx, "arc.struct.Seq")
    }

    fn merge(&mut self, more: Vec<T>) {
        self.extend(more);
    }
}

fn list_from_json<T: FromJson>(v: &JsonValue, cx: &ParseCx, java_type: &str) -> Result<Vec<T>, Throwable> {
    if v.is_array() {
        v.iter().map(|e| T::from_json(&e, cx)).collect()
    } else if v.is_null() {
        Err(null_value())
    } else if v.is_object() {
        // (`readFields` on a new `Seq`: a JSON object has none of its fields)
        Ok(Vec::new())
    } else {
        Err(cannot_convert(v, java_type))
    }
}

/// `Json.readValue` of an array class: neither an object nor the `add` syntax fit. `component` is the class of the elements.
fn read_array<T: FromJson>(v: &JsonValue, cx: &ParseCx, component: &str) -> Result<Option<Vec<T>>, Throwable> {
    let primitive = component.chars().all(|c| c.is_ascii_lowercase());
    if v.is_object() {
        let class = match component {
            "int" => "[I".to_string(),
            "float" => "[F".to_string(),
            "boolean" => "[Z".to_string(),
            _ => {
                let element = component.trim_end_matches("[]");
                format!("{}[L{element};", "[".repeat((component.len() - element.len()) / 2))
            }
        };
        Err(cannot_construct(&class))
    } else if v.is_array() {
        list_from_json(v, cx, "").map(Some)
    } else if v.is_null() {
        Ok(None)
    } else {
        Err(cannot_convert(v, &if primitive { format!("{component}[]") } else { format!("class {component}[]") }))
    }
}

/// A value that can hold an array: the port has `Option` where Java accepts `null`.
pub trait ArrayValue: Sized {
    type Element: FromJson;

    fn of_array(array: Option<Vec<Self::Element>>) -> Result<Self, Throwable>;
}

impl<T: FromJson> ArrayValue for Vec<T> {
    type Element = T;

    fn of_array(array: Option<Vec<T>>) -> Result<Self, Throwable> {
        array.ok_or_else(null_value)
    }
}

impl<T: FromJson> ArrayValue for Option<Vec<T>> {
    type Element = T;

    fn of_array(array: Option<Vec<T>>) -> Result<Self, Throwable> {
        Ok(array)
    }
}

/// `readValue(Component[].class, v)`
pub fn array_from_json<A: ArrayValue>(v: &JsonValue, cx: &ParseCx, component: &str) -> Result<A, Throwable> {
    A::of_array(read_array(v, cx, component)?)
}

/// Assigns an array field.
pub fn set_array<A: ArrayValue>(slot: &RefCell<A>, v: &JsonValue, cx: &ParseCx, component: &str) -> Result<(), Throwable> {
    let value = array_from_json(v, cx, component)?;
    *slot.borrow_mut() = value;
    Ok(())
}

/// `readValue(ObjectSet.class, ...)`: an array, or an object with the array `values`.
pub fn object_set_from_json<T: FromJson>(v: &JsonValue, cx: &ParseCx) -> Result<Vec<T>, Throwable> {
    const TYPE: &str = "arc.struct.ObjectSet";
    if v.is_object() {
        return v.get("values").map_or(Ok(Vec::new()), |values| values.iter().map(|e| T::from_json(&e, cx)).collect());
    }
    list_from_json(v, cx, TYPE)
}

/// An `ObjectSet` field that the port keeps as a list without duplicates.
pub fn set_object_set<T: FromJson + SameValue>(slot: &RefCell<Vec<T>>, v: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
    let add = if v.is_object() { v.get("add") } else { None };
    let read = object_set_from_json::<T>(add.as_ref().unwrap_or(v), cx)?;
    let mut set = if add.is_some() { std::mem::take(&mut *slot.borrow_mut()) } else { Vec::new() };
    for value in read {
        if !set.iter().any(|other| other.same_value(&value)) {
            set.push(value);
        }
    }
    *slot.borrow_mut() = set;
    Ok(())
}

/// The equality of the elements of a set: the identity of a content.
pub trait SameValue {
    fn same_value(&self, other: &Self) -> bool;
}

impl<T: ?Sized> SameValue for &'static T {
    fn same_value(&self, other: &Self) -> bool {
        std::ptr::addr_eq(*self as *const T, *other as *const T)
    }
}

/// `EnumSet<T>`: `Json` has no conversion for this class, only an object (without any of its fields) gives an empty set.
impl<T: FromJson + java::JavaEnum> FromJson for arc_core::struct_::enum_set::EnumSet<T> {
    fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {
        const TYPE: &str = "arc.struct.EnumSet";
        if v.is_object() {
            Ok(arc_core::struct_::enum_set::EnumSet::of(&[]))
        } else if v.is_null() {
            Err(null_value())
        } else if v.is_array() {
            Err(wrong_type(v, TYPE))
        } else {
            Err(cannot_convert(v, TYPE))
        }
    }
}

/// `Json.readValue(ObjectMap...)`: an object whose keys are content names.
pub fn map_from_json<K: FromJson, V: FromJson>(v: &JsonValue, java_type: &str, cx: &ParseCx) -> Result<Vec<(K, V)>, Throwable> {
    not_an_object(v, java_type)?;
    v.iter()
        .map(|e| {
            let key = JsonValue::from_string(Some(&e.name().unwrap_or_default()));
            Ok((K::from_json(&key, cx)?, V::from_json(&e, cx)?))
        })
        .collect()
}

/// Assigns a map field kept as an ordered entry list (`ammoTypes: {copper: {...}}`); `add: true` completes the current entries.
pub fn set_map_entries<K: FromJson + SameValue, V: FromJson>(slot: &RefCell<Vec<(K, V)>>, v: &JsonValue, cx: &ParseCx) -> Result<(), Throwable> {
    let merge = v.is_object() && v.get("add").is_some_and(|add| add.is_boolean() && add.as_boolean());
    if merge {
        v.remove("add");
    }
    let read = map_from_json::<K, V>(v, "arc.struct.ObjectMap", cx)?;
    let mut entries = if merge { std::mem::take(&mut *slot.borrow_mut()) } else { Vec::new() };
    for (key, value) in read {
        match entries.iter_mut().find(|(k, _)| k.same_value(&key)) {
            Some(entry) => entry.1 = value,
            None => entries.push((key, value)),
        }
    }
    *slot.borrow_mut() = entries;
    Ok(())
}

impl<T: FromJson> FromJson for Rc<T> {
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Rc<T>, Throwable> {
        T::from_json(v, cx).map(Rc::new)
    }
}

impl FromJson for Color {
    /// `classParsers.put(Color.class, ...)`
    fn from_json(v: &JsonValue, cx: &ParseCx) -> Result<Color, Throwable> {
        if v.is_number() {
            let len = v.as_string().unwrap_or_default().chars().count();
            if len != 6 && len != 8 {
                cx.parser.warn_in_file(&format!("Colors should strings, not numbers. Make sure you have quotes around the value, or they will not be parsed correctly: '{v}'"));
            }
        }
        try_catch(|| Color::value_of(&v.as_string().unwrap_or_default()))
    }
}

/// `Json.readValue(Enum)`: the constant is looked up by name.
pub fn enum_from_json<T: java::JavaEnum>(v: &JsonValue, java_type: &str) -> Result<T, Throwable> {
    if v.is_object() {
        // `readValue("value", type, jsonData)`
        return v.get("value").map_or_else(|| Err(null_value()), |value| enum_from_json(&value, java_type));
    }
    if v.is_array() {
        return Err(wrong_type(v, java_type));
    }
    let name = v.as_string().ok_or_else(null_value)?;
    T::ALL.iter().copied().find(|e| e.java_name() == name).ok_or_else(|| cannot_convert(v, java_type))
}

/// A freshly constructed object with the field table of its most derived class (`make(type)`).
pub struct Made<T> {
    pub obj: T,
    pub fields: &'static dyn FieldTable,
}
