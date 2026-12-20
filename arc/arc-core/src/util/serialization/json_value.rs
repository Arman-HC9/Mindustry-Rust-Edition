// port of: Arc-160.8/arc-core/src/arc/util/serialization/JsonValue.java

use super::json_writer::OutputType;
use crate::rt::java::{self, d2i, d2l, double_to_string, equals_ignore_case};
use std::cell::{Ref, RefCell, RefMut};
use std::fmt;
use std::io::{self, Write};
use std::rc::{Rc, Weak};

crate::java_enum! {
    pub enum ValueType {
        object, array, stringValue, doubleValue, longValue, booleanValue, nullValue
    }
}

/// Container for a JSON object, array, string, double, long, boolean, or null.
///
/// JsonValue children are a linked list. Iteration of arrays or objects is easily done using a for loop, either with
/// [`JsonValue::iter`] or like the example below. This is much more efficient than accessing children by index when there are
/// many children.
///
/// ```ignore
/// let mut entry = map.child();
/// while let Some(e) = entry { println!("{} = {:?}", e.name().unwrap(), e.as_string()); entry = e.next(); }
/// ```
///
/// A `JsonValue` is a handle (Java reference): `clone()` shares the node, `==` compares identity.
/// `child`/`next` are strong links; `prev` and `parent` are weak, so a value only keeps its parent alive
/// while something else holds the tree (Java would keep the whole tree reachable).
/// @author Nathan Sweet
#[derive(Clone)]
pub struct JsonValue(Rc<RefCell<Node>>);

pub struct Node {
    pub name: Option<String>,
    pub child: Option<JsonValue>,
    pub next: Option<JsonValue>,
    pub prev: Weak<RefCell<Node>>,
    pub parent: Weak<RefCell<Node>>,
    pub size: i32,
    type_: ValueType,
    string_value: Option<String>,
    double_value: f64,
    long_value: i64,
}

impl Drop for Node {
    /// Unlinks the sibling chain iteratively, so long arrays don't overflow the stack.
    fn drop(&mut self) {
        let mut next = self.next.take();
        while let Some(n) = next {
            if Rc::strong_count(&n.0) != 1 {
                break;
            }
            next = n.0.borrow_mut().next.take();
        }
    }
}

impl PartialEq for JsonValue {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for JsonValue {}

#[derive(Clone, Copy, Debug)]
pub struct PrettyPrintSettings {
    pub output_type: OutputType,
    /// If an object on a single line fits this many columns, it won't wrap.
    pub single_line_columns: i32,
    /// Arrays of floats won't wrap.
    pub wrap_numeric_arrays: bool,
}

impl Default for PrettyPrintSettings {
    /// `new PrettyPrintSettings()`: Java leaves `outputType` null; `json` is used here.
    fn default() -> Self {
        PrettyPrintSettings { output_type: OutputType::json, single_line_columns: 0, wrap_numeric_arrays: false }
    }
}

fn illegal_state(msg: String) -> ! {
    panic!("IllegalStateException: {msg}")
}

fn illegal_argument(msg: String) -> ! {
    panic!("IllegalArgumentException: {msg}")
}

fn unwrap_nfe<T>(r: Result<T, String>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

/// `stringValue.equalsIgnoreCase("true")`, `Boolean.parseBoolean`
fn parse_boolean(s: Option<&str>) -> bool {
    s.is_some_and(|s| equals_ignore_case(s, "true"))
}

fn first_char(s: &str) -> u16 {
    s.encode_utf16().next().unwrap_or(0)
}

macro_rules! getters {
    ($($as_fn:ident, $or:ident, $by_name:ident, $by_index:ident, $t:ty);* $(;)?) => {$(
        #[doc = concat!("Finds the child with the specified name and returns it via `", stringify!($as_fn), "`. Returns defaultValue if not found.")]
        pub fn $or(&self, name: &str, default_value: $t) -> $t {
            match self.get(name) {
                Some(c) if c.is_value() && !c.is_null() => c.$as_fn(),
                _ => default_value,
            }
        }

        /// Finds the child with the specified name and converts it.
        /// @throws IllegalArgumentException if the child was not found.
        pub fn $by_name(&self, name: &str) -> $t {
            match self.get(name) {
                Some(c) => c.$as_fn(),
                None => illegal_argument(format!("Named value not found: {name}")),
            }
        }

        /// Finds the child with the specified index and converts it.
        /// @throws IllegalArgumentException if the child was not found.
        pub fn $by_index(&self, index: i32) -> $t {
            match self.get_index(index) {
                Some(c) => c.$as_fn(),
                None => illegal_argument(format!("Indexed value not found: {}", self.name().as_deref().unwrap_or("null"))),
            }
        }
    )*};
}

impl JsonValue {
    fn from_node(type_: ValueType) -> Self {
        JsonValue(Rc::new(RefCell::new(Node {
            name: None,
            child: None,
            next: None,
            prev: Weak::new(),
            parent: Weak::new(),
            size: 0,
            type_,
            string_value: None,
            double_value: 0.0,
            long_value: 0,
        })))
    }

    /// `new JsonValue(ValueType type)`
    pub fn new(type_: ValueType) -> Self {
        Self::from_node(type_)
    }

    /// `new JsonValue(String value)`; `value` may be null.
    pub fn from_string(value: Option<&str>) -> Self {
        let v = Self::from_node(ValueType::nullValue);
        v.set_string(value);
        v
    }

    /// `new JsonValue(double value)`
    pub fn from_double(value: f64) -> Self {
        Self::from_double_str(value, None)
    }

    /// `new JsonValue(long value)`
    pub fn from_long(value: i64) -> Self {
        Self::from_long_str(value, None)
    }

    /// `new JsonValue(double value, String stringValue)`
    pub fn from_double_str(value: f64, string_value: Option<&str>) -> Self {
        let v = Self::from_node(ValueType::doubleValue);
        v.set_double(value, string_value);
        v
    }

    /// `new JsonValue(long value, String stringValue)`
    pub fn from_long_str(value: i64, string_value: Option<&str>) -> Self {
        let v = Self::from_node(ValueType::longValue);
        v.set_long(value, string_value);
        v
    }

    /// `new JsonValue(boolean value)`
    pub fn from_bool(value: bool) -> Self {
        let v = Self::from_node(ValueType::booleanValue);
        v.set_bool(value);
        v
    }

    /// Direct access to the node's fields (Java's public fields).
    pub fn node(&self) -> Ref<'_, Node> {
        self.0.borrow()
    }

    pub fn node_mut(&self) -> RefMut<'_, Node> {
        self.0.borrow_mut()
    }

    fn upgrade(w: &Weak<RefCell<Node>>) -> Option<JsonValue> {
        w.upgrade().map(JsonValue)
    }

    fn is_flat(object: &JsonValue) -> bool {
        let mut child = object.child();
        while let Some(c) = child {
            if c.is_object() || c.is_array() {
                return false;
            }
            child = c.next();
        }
        true
    }

    fn is_numeric(object: &JsonValue) -> bool {
        let mut child = object.child();
        while let Some(c) = child {
            if !c.is_number() {
                return false;
            }
            child = c.next();
        }
        true
    }

    fn indent(count: i32, buffer: &mut String) {
        for _ in 0..count {
            buffer.push('\t');
        }
    }

    /// Returns the child at the specified index. This requires walking the linked list to the specified entry, see
    /// {@link JsonValue} for how to iterate efficiently.
    /// @return May be null.
    pub fn get_index(&self, mut index: i32) -> Option<JsonValue> {
        let mut current = self.child();
        while let Some(c) = &current {
            if index <= 0 {
                break;
            }
            index -= 1;
            current = c.next();
        }
        current
    }

    /// Returns the child with the specified name.
    /// @return May be null.
    pub fn get(&self, name: &str) -> Option<JsonValue> {
        let mut current = self.child();
        while let Some(c) = &current {
            if c.node().name.as_deref().is_some_and(|n| equals_ignore_case(n, name)) {
                break;
            }
            current = c.next();
        }
        current
    }

    /// Returns true if a child with the specified name exists.
    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// Returns the child at the specified index.
    /// @throws IllegalArgumentException if the child was not found.
    pub fn require_index(&self, mut index: i32) -> JsonValue {
        let mut current = self.child();
        while let Some(c) = &current {
            if index <= 0 {
                break;
            }
            index -= 1;
            current = c.next();
        }
        // Java reports the decremented index.
        current.unwrap_or_else(|| illegal_argument(format!("Child not found with index: {index}")))
    }

    /// Returns the child with the specified name.
    /// @throws IllegalArgumentException if the child was not found.
    pub fn require(&self, name: &str) -> JsonValue {
        self.get(name).unwrap_or_else(|| illegal_argument(format!("Child not found with name: {name}")))
    }

    fn unlink(&self, child: &JsonValue) {
        let (prev, next) = {
            let n = child.node();
            (Self::upgrade(&n.prev), n.next.clone())
        };
        match prev {
            None => {
                if let Some(nx) = &next {
                    nx.node_mut().prev = Weak::new();
                }
                self.node_mut().child = next;
            }
            Some(p) => {
                if let Some(nx) = &next {
                    nx.node_mut().prev = Rc::downgrade(&p.0);
                }
                p.node_mut().next = next;
            }
        }
        self.node_mut().size -= 1;
    }

    /// Removes the child with the specified index.
    /// @return May be null.
    pub fn remove_index(&self, index: i32) -> Option<JsonValue> {
        let child = self.get_index(index)?;
        self.unlink(&child);
        Some(child)
    }

    /// Removes the child with the specified name.
    /// @return May be null.
    pub fn remove(&self, name: &str) -> Option<JsonValue> {
        let child = self.get(name)?;
        self.unlink(&child);
        Some(child)
    }

    fn type_mismatch(&self, type_: &str) -> ! {
        let n = self.node();
        illegal_state(format!(
            "\"{}\" should be a {}, but it is a {}.",
            n.name.as_deref().unwrap_or("value"),
            type_,
            n.type_
        ))
    }

    /// Returns this value as a string.
    /// @return May be null if this value is null.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_string(&self) -> Option<String> {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => n.string_value.clone(),
            ValueType::doubleValue => Some(n.string_value.clone().unwrap_or_else(|| double_to_string(n.double_value))),
            ValueType::longValue => Some(n.string_value.clone().unwrap_or_else(|| n.long_value.to_string())),
            ValueType::booleanValue => Some(if n.long_value != 0 { "true" } else { "false" }.into()),
            ValueType::nullValue => None,
            _ => {
                drop(n);
                self.type_mismatch("string")
            }
        }
    }

    /// Returns this value as a float.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_float(&self) -> f32 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => unwrap_nfe(java::parse_float(n.string_value.as_deref().unwrap_or("null"))),
            ValueType::doubleValue => n.double_value as f32,
            ValueType::longValue => n.long_value as f32,
            ValueType::booleanValue => if n.long_value != 0 { 1.0 } else { 0.0 },
            _ => {
                drop(n);
                self.type_mismatch("float")
            }
        }
    }

    /// Returns this value as a double.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_double(&self) -> f64 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => unwrap_nfe(java::parse_double(n.string_value.as_deref().unwrap_or("null"))),
            ValueType::doubleValue => n.double_value,
            ValueType::longValue => n.long_value as f64,
            ValueType::booleanValue => if n.long_value != 0 { 1.0 } else { 0.0 },
            _ => {
                drop(n);
                self.type_mismatch("double")
            }
        }
    }

    /// Returns this value as a long.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_long(&self) -> i64 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => unwrap_nfe(java::parse_long(n.string_value.as_deref().unwrap_or("null"), 10)),
            ValueType::doubleValue => d2l(n.double_value),
            ValueType::longValue => n.long_value,
            ValueType::booleanValue => (n.long_value != 0) as i64,
            _ => {
                drop(n);
                self.type_mismatch("long")
            }
        }
    }

    /// Returns this value as an int.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_int(&self) -> i32 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => unwrap_nfe(java::parse_int(n.string_value.as_deref().unwrap_or("null"), 10)),
            ValueType::doubleValue => d2i(n.double_value),
            ValueType::longValue => n.long_value as i32,
            ValueType::booleanValue => (n.long_value != 0) as i32,
            _ => {
                drop(n);
                self.type_mismatch("int")
            }
        }
    }

    /// Returns this value as a boolean.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_boolean(&self) -> bool {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => parse_boolean(n.string_value.as_deref()),
            ValueType::doubleValue => n.double_value != 0.0,
            ValueType::longValue | ValueType::booleanValue => n.long_value != 0,
            _ => {
                drop(n);
                self.type_mismatch("boolean")
            }
        }
    }

    /// Returns this value as a byte.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_byte(&self) -> i8 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => unwrap_nfe(java::parse_byte(n.string_value.as_deref().unwrap_or("null"))),
            ValueType::doubleValue => d2i(n.double_value) as i8,
            ValueType::longValue => n.long_value as i8,
            ValueType::booleanValue => (n.long_value != 0) as i8,
            _ => {
                drop(n);
                self.type_mismatch("byte")
            }
        }
    }

    /// Returns this value as a short.
    /// @throws IllegalStateException if this an array or object.
    pub fn as_short(&self) -> i16 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => unwrap_nfe(java::parse_short(n.string_value.as_deref().unwrap_or("null"))),
            ValueType::doubleValue => d2i(n.double_value) as i16,
            ValueType::longValue => n.long_value as i16,
            ValueType::booleanValue => (n.long_value != 0) as i16,
            _ => {
                drop(n);
                self.type_mismatch("short")
            }
        }
    }

    /// Returns this value as a char (UTF-16 unit).
    /// @throws IllegalStateException if this an array or object.
    pub fn as_char(&self) -> u16 {
        let n = self.node();
        match n.type_ {
            ValueType::stringValue => first_char(n.string_value.as_deref().unwrap_or_else(|| panic!("NullPointerException"))),
            ValueType::doubleValue => d2i(n.double_value) as u16,
            ValueType::longValue => n.long_value as u16,
            ValueType::booleanValue => (n.long_value != 0) as u16,
            _ => {
                drop(n);
                self.type_mismatch("char")
            }
        }
    }

    fn require_array(&self) {
        let t = self.type_();
        if t != ValueType::array {
            illegal_state(format!("Value is not an array: {t}"));
        }
    }

    fn convert_array<T>(&self, what: &str, f: impl Fn(&Node) -> Option<T>) -> Vec<T> {
        self.require_array();
        let mut out = Vec::with_capacity(self.size().max(0) as usize);
        let mut value = self.child();
        while let Some(v) = value {
            let n = v.node();
            match f(&n) {
                Some(x) => out.push(x),
                None => illegal_state(format!("Value cannot be converted to {what}: {}", n.type_)),
            }
            drop(n);
            value = v.next();
        }
        out
    }

    /// Returns the children of this value as a newly allocated String array.
    /// (Java quirk kept: numbers use *this* array's `stringValue` when it is set.)
    /// @throws IllegalStateException if this is not an array.
    pub fn as_string_array(&self) -> Vec<Option<String>> {
        let own = self.node().string_value.clone();
        self.convert_array("string", |n| match n.type_ {
            ValueType::stringValue => Some(n.string_value.clone()),
            ValueType::doubleValue => Some(Some(own.clone().unwrap_or_else(|| double_to_string(n.double_value)))),
            ValueType::longValue => Some(Some(own.clone().unwrap_or_else(|| n.long_value.to_string()))),
            ValueType::booleanValue => Some(Some(if n.long_value != 0 { "true" } else { "false" }.into())),
            ValueType::nullValue => Some(None),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated float array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_float_array(&self) -> Vec<f32> {
        self.convert_array("float", |n| match n.type_ {
            ValueType::stringValue => Some(unwrap_nfe(java::parse_float(n.string_value.as_deref().unwrap_or("null")))),
            ValueType::doubleValue => Some(n.double_value as f32),
            ValueType::longValue => Some(n.long_value as f32),
            ValueType::booleanValue => Some(if n.long_value != 0 { 1.0 } else { 0.0 }),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated double array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_double_array(&self) -> Vec<f64> {
        self.convert_array("double", |n| match n.type_ {
            ValueType::stringValue => Some(unwrap_nfe(java::parse_double(n.string_value.as_deref().unwrap_or("null")))),
            ValueType::doubleValue => Some(n.double_value),
            ValueType::longValue => Some(n.long_value as f64),
            ValueType::booleanValue => Some(if n.long_value != 0 { 1.0 } else { 0.0 }),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated long array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_long_array(&self) -> Vec<i64> {
        self.convert_array("long", |n| match n.type_ {
            ValueType::stringValue => Some(unwrap_nfe(java::parse_long(n.string_value.as_deref().unwrap_or("null"), 10))),
            ValueType::doubleValue => Some(d2l(n.double_value)),
            ValueType::longValue => Some(n.long_value),
            ValueType::booleanValue => Some((n.long_value != 0) as i64),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated int array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_int_array(&self) -> Vec<i32> {
        self.convert_array("int", |n| match n.type_ {
            ValueType::stringValue => Some(unwrap_nfe(java::parse_int(n.string_value.as_deref().unwrap_or("null"), 10))),
            ValueType::doubleValue => Some(d2i(n.double_value)),
            ValueType::longValue => Some(n.long_value as i32),
            ValueType::booleanValue => Some((n.long_value != 0) as i32),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated boolean array.
    /// (Java quirk kept: numbers convert to `value == 0`.)
    /// @throws IllegalStateException if this is not an array.
    pub fn as_boolean_array(&self) -> Vec<bool> {
        self.convert_array("boolean", |n| match n.type_ {
            ValueType::stringValue => Some(parse_boolean(n.string_value.as_deref())),
            ValueType::doubleValue => Some(n.double_value == 0.0),
            ValueType::longValue => Some(n.long_value == 0),
            ValueType::booleanValue => Some(n.long_value != 0),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated byte array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_byte_array(&self) -> Vec<i8> {
        self.convert_array("byte", |n| match n.type_ {
            ValueType::stringValue => Some(unwrap_nfe(java::parse_byte(n.string_value.as_deref().unwrap_or("null")))),
            ValueType::doubleValue => Some(d2i(n.double_value) as i8),
            ValueType::longValue => Some(n.long_value as i8),
            ValueType::booleanValue => Some((n.long_value != 0) as i8),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated short array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_short_array(&self) -> Vec<i16> {
        self.convert_array("short", |n| match n.type_ {
            ValueType::stringValue => Some(unwrap_nfe(java::parse_short(n.string_value.as_deref().unwrap_or("null")))),
            ValueType::doubleValue => Some(d2i(n.double_value) as i16),
            ValueType::longValue => Some(n.long_value as i16),
            ValueType::booleanValue => Some((n.long_value != 0) as i16),
            _ => None,
        })
    }

    /// Returns the children of this value as a newly allocated char array.
    /// @throws IllegalStateException if this is not an array.
    pub fn as_char_array(&self) -> Vec<u16> {
        self.convert_array("char", |n| match n.type_ {
            ValueType::stringValue => Some(first_char(n.string_value.as_deref().unwrap_or_else(|| panic!("NullPointerException")))),
            ValueType::doubleValue => Some(d2i(n.double_value) as u16),
            ValueType::longValue => Some(n.long_value as u16),
            ValueType::booleanValue => Some((n.long_value != 0) as u16),
            _ => None,
        })
    }

    /// Returns true if a child with the specified name exists and has a child.
    pub fn has_child(&self, name: &str) -> bool {
        self.get_child(name).is_some()
    }

    /// Finds the child with the specified name and returns its first child.
    /// @return May be null.
    pub fn get_child(&self, name: &str) -> Option<JsonValue> {
        self.get(name).and_then(|c| c.child())
    }

    /// Finds the child with the specified name and returns it as a string. Returns defaultValue if not found.
    /// @param defaultValue May be null.
    pub fn get_string_or<'a>(&self, name: &str, default_value: impl Into<Option<&'a str>>) -> Option<String> {
        match self.get(name) {
            Some(c) if c.is_value() && !c.is_null() => c.as_string(),
            _ => default_value.into().map(str::to_string),
        }
    }

    getters! {
        as_float, get_float_or, get_float, get_float_index, f32;
        as_double, get_double_or, get_double, get_double_index, f64;
        as_long, get_long_or, get_long, get_long_index, i64;
        as_int, get_int_or, get_int, get_int_index, i32;
        as_boolean, get_boolean_or, get_boolean, get_boolean_index, bool;
        as_byte, get_byte_or, get_byte, get_byte_index, i8;
        as_short, get_short_or, get_short, get_short_index, i16;
        as_char, get_char_or, get_char, get_char_index, u16;
    }

    /// Finds the child with the specified name and returns it as a string.
    /// @throws IllegalArgumentException if the child was not found.
    pub fn get_string(&self, name: &str) -> Option<String> {
        match self.get(name) {
            Some(c) => c.as_string(),
            None => illegal_argument(format!("Named value not found: {name}")),
        }
    }

    /// Finds the child with the specified index and returns it as a string.
    /// @throws IllegalArgumentException if the child was not found.
    pub fn get_string_index(&self, index: i32) -> Option<String> {
        match self.get_index(index) {
            Some(c) => c.as_string(),
            None => illegal_argument(format!("Indexed value not found: {}", self.name().as_deref().unwrap_or("null"))),
        }
    }

    pub fn type_(&self) -> ValueType {
        self.node().type_
    }

    pub fn set_type(&self, type_: ValueType) {
        self.node_mut().type_ = type_;
    }

    pub fn is_array(&self) -> bool {
        self.type_() == ValueType::array
    }

    pub fn is_object(&self) -> bool {
        self.type_() == ValueType::object
    }

    pub fn is_string(&self) -> bool {
        self.type_() == ValueType::stringValue
    }

    /// Returns true if this is a double or long value.
    pub fn is_number(&self) -> bool {
        matches!(self.type_(), ValueType::doubleValue | ValueType::longValue)
    }

    pub fn is_double(&self) -> bool {
        self.type_() == ValueType::doubleValue
    }

    pub fn is_long(&self) -> bool {
        self.type_() == ValueType::longValue
    }

    pub fn is_boolean(&self) -> bool {
        self.type_() == ValueType::booleanValue
    }

    pub fn is_null(&self) -> bool {
        self.type_() == ValueType::nullValue
    }

    /// Returns true if this is not an array or object.
    pub fn is_value(&self) -> bool {
        !matches!(self.type_(), ValueType::object | ValueType::array)
    }

    /// Returns the name for this object value.
    /// @return May be null.
    pub fn name(&self) -> Option<String> {
        self.node().name.clone()
    }

    pub fn set_name(&self, name: Option<&str>) {
        self.node_mut().name = name.map(str::to_string);
    }

    /// Returns the parent for this value.
    /// @return May be null.
    pub fn parent(&self) -> Option<JsonValue> {
        Self::upgrade(&self.node().parent)
    }

    pub fn set_parent(&self, parent: Option<&JsonValue>) {
        self.node_mut().parent = parent.map_or_else(Weak::new, |p| Rc::downgrade(&p.0));
    }

    /// Returns the first child for this object or array.
    /// @return May be null.
    pub fn child(&self) -> Option<JsonValue> {
        self.node().child.clone()
    }

    pub fn set_child(&self, child: Option<JsonValue>) {
        self.node_mut().child = child;
    }

    pub fn size(&self) -> i32 {
        self.node().size
    }

    pub fn set_size(&self, size: i32) {
        self.node_mut().size = size;
    }

    /// Sets the name of the specified value and adds it after the last child.
    pub fn add_child_named(&self, name: Option<&str>, value: JsonValue) {
        value.set_name(name);
        self.add_child(value);
    }

    /// Adds the specified value after the last child. (Like Java, `size` is not updated.)
    pub fn add_child(&self, value: JsonValue) {
        value.node_mut().parent = Rc::downgrade(&self.0);
        let Some(mut current) = self.child() else {
            self.node_mut().child = Some(value);
            return;
        };
        loop {
            let next = current.next();
            match next {
                None => {
                    value.node_mut().prev = Rc::downgrade(&current.0);
                    current.node_mut().next = Some(value);
                    return;
                }
                Some(n) => current = n,
            }
        }
    }

    /// Returns the next sibling of this value.
    /// @return May be null.
    pub fn next(&self) -> Option<JsonValue> {
        self.node().next.clone()
    }

    pub fn set_next(&self, next: Option<JsonValue>) {
        self.node_mut().next = next;
    }

    /// Returns the previous sibling of this value.
    /// @return May be null.
    pub fn prev(&self) -> Option<JsonValue> {
        Self::upgrade(&self.node().prev)
    }

    pub fn set_prev(&self, prev: Option<&JsonValue>) {
        self.node_mut().prev = prev.map_or_else(Weak::new, |p| Rc::downgrade(&p.0));
    }

    /// `set(String value)`; `value` may be null.
    pub fn set_string(&self, value: Option<&str>) {
        let mut n = self.node_mut();
        n.string_value = value.map(str::to_string);
        n.type_ = if value.is_none() { ValueType::nullValue } else { ValueType::stringValue };
    }

    /// `set(double value, String stringValue)`
    /// @param stringValue May be null if the string representation is the string value of the double (eg, no leading zeros).
    pub fn set_double(&self, value: f64, string_value: Option<&str>) {
        let mut n = self.node_mut();
        n.double_value = value;
        n.long_value = d2l(value);
        n.string_value = string_value.map(str::to_string);
        n.type_ = ValueType::doubleValue;
    }

    /// `set(long value, String stringValue)`
    /// @param stringValue May be null if the string representation is the string value of the long (eg, no leading zeros).
    pub fn set_long(&self, value: i64, string_value: Option<&str>) {
        let mut n = self.node_mut();
        n.long_value = value;
        n.double_value = value as f64;
        n.string_value = string_value.map(str::to_string);
        n.type_ = ValueType::longValue;
    }

    /// `set(boolean value)`
    pub fn set_bool(&self, value: bool) {
        let mut n = self.node_mut();
        n.long_value = value as i64;
        n.type_ = ValueType::booleanValue;
    }

    pub fn to_json(&self, output_type: OutputType) -> Option<String> {
        if self.is_value() {
            return self.as_string();
        }
        let mut buffer = String::with_capacity(512);
        Self::json(self, &mut buffer, output_type);
        Some(buffer)
    }

    fn quote_child_name(output_type: OutputType, child: &JsonValue) -> String {
        let name = child.name().unwrap_or_else(|| panic!("NullPointerException"));
        output_type.quote_name(&name)
    }

    /// Text of a value that is not an object or array (`json`/`prettyPrint` leaf cases).
    fn leaf(object: &JsonValue, output_type: OutputType) -> String {
        match object.type_() {
            ValueType::stringValue => output_type.quote_string_value(object.as_string().as_deref().unwrap_or("null")),
            ValueType::doubleValue => double_to_string(object.as_double()),
            ValueType::longValue => object.as_long().to_string(),
            ValueType::booleanValue => object.as_boolean().to_string(),
            ValueType::nullValue => "null".into(),
            _ => unreachable!(),
        }
    }

    fn json(object: &JsonValue, buffer: &mut String, output_type: OutputType) {
        if object.is_object() {
            match object.child() {
                None => buffer.push_str("{}"),
                Some(first) => {
                    buffer.push('{');
                    let mut child = Some(first);
                    while let Some(c) = child {
                        buffer.push_str(&Self::quote_child_name(output_type, &c));
                        buffer.push(':');
                        Self::json(&c, buffer, output_type);
                        child = c.next();
                        if child.is_some() {
                            buffer.push(',');
                        }
                    }
                    buffer.push('}');
                }
            }
        } else if object.is_array() {
            match object.child() {
                None => buffer.push_str("[]"),
                Some(first) => {
                    buffer.push('[');
                    let mut child = Some(first);
                    while let Some(c) = child {
                        Self::json(&c, buffer, output_type);
                        child = c.next();
                        if child.is_some() {
                            buffer.push(',');
                        }
                    }
                    buffer.push(']');
                }
            }
        } else {
            buffer.push_str(&Self::leaf(object, output_type));
        }
    }

    /// `prettyPrint(OutputType outputType, int singleLineColumns)`
    pub fn pretty_print(&self, output_type: OutputType, single_line_columns: i32) -> String {
        let settings = PrettyPrintSettings { output_type, single_line_columns, wrap_numeric_arrays: false };
        self.pretty_print_settings(&settings)
    }

    /// `prettyPrint(PrettyPrintSettings settings)`
    pub fn pretty_print_settings(&self, settings: &PrettyPrintSettings) -> String {
        let mut buffer = String::with_capacity(512);
        Self::pretty_print_impl(self, &mut buffer, 0, settings);
        buffer
    }

    /// `buffer.length()` in UTF-16 units, as Java counts columns.
    fn jlen(s: &str) -> i32 {
        s.encode_utf16().count() as i32
    }

    fn pretty_print_impl(object: &JsonValue, buffer: &mut String, indent: i32, settings: &PrettyPrintSettings) {
        let output_type = settings.output_type;
        let (open, close, is_obj) = if object.is_object() {
            ("{", '}', true)
        } else if object.is_array() {
            ("[", ']', false)
        } else {
            buffer.push_str(&Self::leaf(object, output_type));
            return;
        };
        let Some(first) = object.child() else {
            buffer.push_str(if is_obj { "{}" } else { "[]" });
            return;
        };
        let mut new_lines = !Self::is_flat(object);
        let wrap = is_obj || settings.wrap_numeric_arrays || !Self::is_numeric(object);
        let start = buffer.len();
        let start_units = Self::jlen(buffer);
        'outer: loop {
            buffer.push_str(open);
            buffer.push_str(if new_lines { "\n" } else { " " });
            let mut child = Some(first.clone());
            while let Some(c) = child {
                if new_lines {
                    Self::indent(indent, buffer);
                }
                if is_obj {
                    buffer.push_str(&Self::quote_child_name(output_type, &c));
                    buffer.push_str(": ");
                }
                Self::pretty_print_impl(&c, buffer, indent + 1, settings);
                child = c.next();
                if (!new_lines || output_type != OutputType::minimal) && child.is_some() {
                    buffer.push(',');
                }
                buffer.push(if new_lines { '\n' } else { ' ' });
                if wrap && !new_lines && Self::jlen(buffer) - start_units > settings.single_line_columns {
                    buffer.truncate(start);
                    new_lines = true;
                    continue 'outer;
                }
            }
            break;
        }
        if new_lines {
            Self::indent(indent - 1, buffer);
        }
        buffer.push(close);
    }

    /// `prettyPrint(OutputType outputType, Writer writer)`: more efficient than [`Self::pretty_print_settings`] but
    /// `singleLineColumns` and `wrapNumericArrays` are not supported. Text is written as UTF-8.
    pub fn pretty_print_to(&self, output_type: OutputType, writer: &mut dyn Write) -> io::Result<()> {
        let settings = PrettyPrintSettings { output_type, ..Default::default() };
        Self::pretty_print_writer(self, writer, 0, &settings)
    }

    fn indent_w(count: i32, writer: &mut dyn Write) -> io::Result<()> {
        for _ in 0..count {
            writer.write_all(b"\t")?;
        }
        Ok(())
    }

    fn pretty_print_writer(object: &JsonValue, writer: &mut dyn Write, indent: i32, settings: &PrettyPrintSettings) -> io::Result<()> {
        let output_type = settings.output_type;
        let (open, close, is_obj) = if object.is_object() {
            ("{", "}", true)
        } else if object.is_array() {
            ("[", "]", false)
        } else {
            return writer.write_all(Self::leaf(object, output_type).as_bytes());
        };
        let Some(first) = object.child() else {
            return writer.write_all(if is_obj { b"{}" } else { b"[]" });
        };
        let new_lines = !Self::is_flat(object) || (is_obj && object.size() > 6);
        writer.write_all(open.as_bytes())?;
        writer.write_all(if new_lines { b"\n" } else { b" " })?;
        let mut child = Some(first);
        while let Some(c) = child {
            if new_lines {
                Self::indent_w(indent, writer)?;
            }
            if is_obj {
                writer.write_all(Self::quote_child_name(output_type, &c).as_bytes())?;
                writer.write_all(b": ")?;
            }
            Self::pretty_print_writer(&c, writer, indent + 1, settings)?;
            child = c.next();
            if (!new_lines || output_type != OutputType::minimal) && child.is_some() {
                writer.write_all(b",")?;
            }
            writer.write_all(if new_lines { b"\n" } else { b" " })?;
        }
        if new_lines {
            Self::indent_w(indent - 1, writer)?;
        }
        writer.write_all(close.as_bytes())
    }

    /// `iterator()`
    pub fn iter(&self) -> JsonIterator {
        JsonIterator { parent: self.clone(), entry: self.child(), current: None }
    }

    /// Returns a human readable string representing the path from the root of the JSON object graph to this value.
    pub fn trace(&self) -> String {
        let Some(parent) = self.parent() else {
            return match self.type_() {
                ValueType::array => "[]".into(),
                ValueType::object => "{}".into(),
                _ => String::new(),
            };
        };
        let trace = if parent.type_() == ValueType::array {
            let mut trace = "[]".to_string();
            let mut i = 0;
            let mut child = parent.child();
            while let Some(c) = child {
                if c == *self {
                    trace = format!("[{i}]");
                    break;
                }
                child = c.next();
                i += 1;
            }
            trace
        } else {
            let name = self.name().unwrap_or_else(|| panic!("NullPointerException"));
            if name.contains('.') {
                format!(".\"{}\"", name.replace('"', "\\\""))
            } else {
                format!(".{name}")
            }
        };
        parent.trace() + &trace
    }
}

impl fmt::Display for JsonValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self.name();
        if self.is_value() {
            let s = self.as_string();
            let s = s.as_deref().unwrap_or("null");
            return match name {
                None => f.write_str(s),
                Some(n) => write!(f, "{n}: {s}"),
            };
        }
        if let Some(n) = name {
            write!(f, "{n}: ")?;
        }
        f.write_str(&self.pretty_print(OutputType::minimal, 0))
    }
}

impl fmt::Debug for JsonValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// `JsonValue.JsonIterator`
pub struct JsonIterator {
    parent: JsonValue,
    entry: Option<JsonValue>,
    current: Option<JsonValue>,
}

impl JsonIterator {
    pub fn has_next(&self) -> bool {
        self.entry.is_some()
    }

    /// Removes the last returned child from the parent.
    pub fn remove(&mut self) {
        let current = self.current.clone().unwrap_or_else(|| panic!("NullPointerException"));
        self.parent.unlink(&current);
    }
}

impl Iterator for JsonIterator {
    type Item = JsonValue;

    fn next(&mut self) -> Option<JsonValue> {
        let current = self.entry.take()?;
        self.entry = current.next();
        self.current = Some(current.clone());
        Some(current)
    }
}

impl IntoIterator for &JsonValue {
    type Item = JsonValue;
    type IntoIter = JsonIterator;

    fn into_iter(self) -> JsonIterator {
        self.iter()
    }
}
