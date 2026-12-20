// port of: Arc-160.8/arc-core/src/arc/util/serialization/Jval.java

//! An hsjon parser. Can be used as a standard json value.
//! Output can be converted to standard JSON. This class is heavily based upon the Hjson Java implementation.

use crate::rt::java::{d2i, d2l, double_to_long_bits, double_to_string, f2i, f2l, float_to_int_bits, float_to_string, from_utf16, utf16};
use crate::rt::java::{parse_byte, parse_double, parse_float, parse_int, parse_long, parse_short};
use crate::struct_::array_map::ArrayMap;
use crate::struct_::seq::Seq;
use std::cell::{Ref, RefCell, RefMut};
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

/// A boxed `java.lang.Number`: the concrete type decides `toString` and `equals`.
#[derive(Clone, Copy, Debug)]
pub enum Num {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
}

impl Num {
    pub fn int_value(self) -> i32 {
        match self {
            Num::Byte(v) => v as i32,
            Num::Short(v) => v as i32,
            Num::Int(v) => v,
            Num::Long(v) => v as i32,
            Num::Float(v) => f2i(v),
            Num::Double(v) => d2i(v),
        }
    }

    pub fn long_value(self) -> i64 {
        match self {
            Num::Byte(v) => v as i64,
            Num::Short(v) => v as i64,
            Num::Int(v) => v as i64,
            Num::Long(v) => v,
            Num::Float(v) => f2l(v),
            Num::Double(v) => d2l(v),
        }
    }

    pub fn float_value(self) -> f32 {
        match self {
            Num::Byte(v) => v as f32,
            Num::Short(v) => v as f32,
            Num::Int(v) => v as f32,
            Num::Long(v) => v as f32,
            Num::Float(v) => v,
            Num::Double(v) => v as f32,
        }
    }

    pub fn double_value(self) -> f64 {
        match self {
            Num::Byte(v) => v as f64,
            Num::Short(v) => v as f64,
            Num::Int(v) => v as f64,
            Num::Long(v) => v as f64,
            Num::Float(v) => v as f64,
            Num::Double(v) => v,
        }
    }

    /// `byteValue()` (`(byte)` of the int/long value, or of `(int)` for floating types).
    pub fn byte_value(self) -> i8 {
        match self {
            Num::Long(v) => v as i8,
            _ => self.int_value() as i8,
        }
    }

    pub fn short_value(self) -> i16 {
        match self {
            Num::Long(v) => v as i16,
            _ => self.int_value() as i16,
        }
    }
}

impl fmt::Display for Num {
    /// `toString()` of the boxed type.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Num::Byte(v) => write!(f, "{v}"),
            Num::Short(v) => write!(f, "{v}"),
            Num::Int(v) => write!(f, "{v}"),
            Num::Long(v) => write!(f, "{v}"),
            Num::Float(v) => f.write_str(&float_to_string(v)),
            Num::Double(v) => f.write_str(&double_to_string(v)),
        }
    }
}

impl PartialEq for Num {
    /// `equals`: same boxed type, `Float`/`Double` compared by bits (NaN equals NaN, 0.0 != -0.0).
    fn eq(&self, other: &Self) -> bool {
        match (*self, *other) {
            (Num::Byte(a), Num::Byte(b)) => a == b,
            (Num::Short(a), Num::Short(b)) => a == b,
            (Num::Int(a), Num::Int(b)) => a == b,
            (Num::Long(a), Num::Long(b)) => a == b,
            (Num::Float(a), Num::Float(b)) => float_to_int_bits(a) == float_to_int_bits(b),
            (Num::Double(a), Num::Double(b)) => double_to_long_bits(a) == double_to_long_bits(b),
            _ => false,
        }
    }
}

macro_rules! num_from {
    ($($t:ty => $v:ident),*) => {$(
        impl From<$t> for Num {
            fn from(v: $t) -> Self {
                Num::$v(v)
            }
        }
    )*};
}
num_from!(i8 => Byte, i16 => Short, i32 => Int, i64 => Long, f32 => Float, f64 => Double);

/// Internal value. May be a string, number, boolean, JsonArray, JsonMap or null.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Number(Num),
    Str(Rc<str>),
    Bool(bool),
    Object(Rc<RefCell<JsonMap>>),
    Array(Rc<RefCell<JsonArray>>),
}

/// A Hjson/JSON value. Cloning shares objects and arrays, like Java references.
#[derive(Clone, Debug)]
pub struct Jval {
    value: Value,
}

/// Alias class of whatever is used to store json maps (objects).
#[derive(Default, Debug, PartialEq)]
pub struct JsonMap(pub ArrayMap<String, Jval>);

impl JsonMap {
    pub fn new() -> Self {
        JsonMap(ArrayMap::new())
    }

    /// Puts a value without checking if it's in the map first. This is unsafe, but prevents O(n) put.
    pub fn put_add(&mut self, key: String, value: Jval) {
        self.0.keys.push(key);
        self.0.values.push(value);
    }
}

impl Deref for JsonMap {
    type Target = ArrayMap<String, Jval>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for JsonMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Alias class of json arrays.
#[derive(Default, Debug, PartialEq)]
pub struct JsonArray(pub Seq<Jval>);

impl JsonArray {
    pub fn new() -> Self {
        JsonArray(Seq::new())
    }
}

impl Deref for JsonArray {
    type Target = Seq<Jval>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for JsonArray {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

crate::java_enum! {
    /// The ToString format.
    pub enum Jformat {
        /// JSON (no whitespace).
        plain,
        /// Minimal quote-less JSON. Equivalent to libGDX's minimal output type.
        minimal,
        /// Formatted JSON.
        formatted,
        /// Formatted HJSON.
        hjson,
    }
}

crate::java_enum! {
    /// Defines the known json types.
    /// There is no null type as the primitive will be null instead of the JsonValue containing null.
    pub enum Jtype {
        string, number, object, array, bool, nil,
    }
}

/// An unchecked exception to indicate that an input does not qualify as valid JSON.
/// (`class_name` is `JsonParseException`, or the Java exception another failure would raise.)
#[derive(Clone, Debug, PartialEq)]
pub struct JsonParseException {
    pub class_name: &'static str,
    /// `getMessage()`: the message followed by `" at line:column"`.
    pub message: String,
    pub offset: i32,
    pub line: i32,
    pub column: i32,
}

impl JsonParseException {
    fn new(message: &str, offset: i32, line: i32, column: i32) -> Self {
        JsonParseException { class_name: "JsonParseException", message: format!("{message} at {line}:{column}"), offset, line, column }
    }

    fn other(class_name: &'static str, message: String) -> Self {
        JsonParseException { class_name, message, offset: 0, line: 0, column: 0 }
    }

    pub fn get_message(&self) -> &str {
        &self.message
    }

    pub fn throw(&self) -> ! {
        panic!("{}: {}", self.class_name, self.message)
    }
}

impl fmt::Display for JsonParseException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class_name, self.message)
    }
}

impl std::error::Error for JsonParseException {}

fn unsupported(msg: String) -> ! {
    panic!("UnsupportedOperationException: {msg}")
}

fn nfe<T>(r: Result<T, String>) -> T {
    r.unwrap_or_else(|e| panic!("{e}"))
}

impl Jval {
    pub const TRUE: Jval = Jval { value: Value::Bool(true) };
    pub const FALSE: Jval = Jval { value: Value::Bool(false) };
    pub const NULL: Jval = Jval { value: Value::Null };

    pub fn from_value(value: Value) -> Self {
        Jval { value }
    }

    pub fn value(&self) -> &Value {
        &self.value
    }

    pub fn new_object() -> Jval {
        Jval { value: Value::Object(Rc::new(RefCell::new(JsonMap::new()))) }
    }

    pub fn new_array() -> Jval {
        Jval { value: Value::Array(Rc::new(RefCell::new(JsonArray::new()))) }
    }

    fn num(n: Num) -> Jval {
        Jval { value: Value::Number(n) }
    }

    fn string(s: &str) -> Jval {
        Jval { value: Value::Str(Rc::from(s)) }
    }

    /// Reads a Hjson value from the given string.
    /// @param text the string that contains the Hjson value
    /// @return the Hjson value that has been read
    pub fn read(text: &str) -> Jval {
        Self::try_read(text).unwrap_or_else(|e| e.throw())
    }

    pub fn try_read(text: &str) -> Result<Jval, JsonParseException> {
        Hparser::new(utf16(text)).parse()
    }

    /// `read(byte[] bytes)`: decoded with the default charset (UTF-8).
    pub fn read_bytes(bytes: &[u8]) -> Jval {
        Self::read(&String::from_utf8_lossy(bytes))
    }

    /// `read(Reader reader)`: the whole stream is read as UTF-8; I/O errors become `ArcRuntimeException`.
    pub fn read_reader(reader: &mut dyn std::io::Read) -> Jval {
        let mut bytes = Vec::new();
        if let Err(e) = reader.read_to_end(&mut bytes) {
            panic!("ArcRuntimeException: java.io.IOException: {e}");
        }
        Self::read_bytes(&bytes)
    }

    pub fn get_type(&self) -> Jtype {
        match self.value {
            Value::Null => Jtype::nil,
            Value::Number(_) => Jtype::number,
            Value::Str(_) => Jtype::string,
            Value::Bool(_) => Jtype::bool,
            Value::Object(_) => Jtype::object,
            Value::Array(_) => Jtype::array,
        }
    }

    /// `valueOf(int)`
    pub fn value_of_int(value: i32) -> Jval {
        Self::num(Num::Int(value))
    }

    /// `valueOf(long)`
    pub fn value_of_long(value: i64) -> Jval {
        Self::num(Num::Long(value))
    }

    /// `valueOf(float)`
    pub fn value_of_float(value: f32) -> Jval {
        Self::num(Num::Float(value))
    }

    /// `valueOf(double)`
    pub fn value_of_double(value: f64) -> Jval {
        Self::num(Num::Double(value))
    }

    /// `valueOf(String)`
    pub fn value_of_string(string: Option<&str>) -> Jval {
        match string {
            None => Self::NULL,
            Some(s) => Self::string(s),
        }
    }

    /// `valueOf(boolean)`
    pub fn value_of_bool(value: bool) -> Jval {
        if value {
            Self::TRUE
        } else {
            Self::FALSE
        }
    }

    /// `valueOf(Number)`-like constructor for any boxed number.
    pub fn value_of_num(value: impl Into<Num>) -> Jval {
        Self::num(value.into())
    }

    pub fn is_object(&self) -> bool {
        matches!(self.value, Value::Object(_))
    }

    pub fn is_array(&self) -> bool {
        matches!(self.value, Value::Array(_))
    }

    pub fn is_number(&self) -> bool {
        matches!(self.value, Value::Number(_))
    }

    pub fn is_string(&self) -> bool {
        matches!(self.value, Value::Str(_))
    }

    pub fn is_boolean(&self) -> bool {
        matches!(self.value, Value::Bool(_))
    }

    pub fn is_true(&self) -> bool {
        matches!(self.value, Value::Bool(true))
    }

    pub fn is_false(&self) -> bool {
        matches!(self.value, Value::Bool(false))
    }

    pub fn is_null(&self) -> bool {
        matches!(self.value, Value::Null)
    }

    /// The shared map (`asObject()`).
    pub fn as_object_rc(&self) -> Rc<RefCell<JsonMap>> {
        match &self.value {
            Value::Object(m) => m.clone(),
            _ => unsupported(format!("Not an object: {self}")),
        }
    }

    pub fn as_object(&self) -> Ref<'_, JsonMap> {
        match &self.value {
            Value::Object(m) => m.borrow(),
            _ => unsupported(format!("Not an object: {self}")),
        }
    }

    pub fn as_object_mut(&self) -> RefMut<'_, JsonMap> {
        match &self.value {
            Value::Object(m) => m.borrow_mut(),
            _ => unsupported(format!("Not an object: {self}")),
        }
    }

    /// The shared array (`asArray()`).
    pub fn as_array_rc(&self) -> Rc<RefCell<JsonArray>> {
        match &self.value {
            Value::Array(a) => a.clone(),
            _ => unsupported(format!("Not an array: {self}")),
        }
    }

    pub fn as_array(&self) -> Ref<'_, JsonArray> {
        match &self.value {
            Value::Array(a) => a.borrow(),
            _ => unsupported(format!("Not an array: {self}")),
        }
    }

    pub fn as_array_mut(&self) -> RefMut<'_, JsonArray> {
        match &self.value {
            Value::Array(a) => a.borrow_mut(),
            _ => unsupported(format!("Not an array: {self}")),
        }
    }

    fn not_a_number(&self) -> ! {
        unsupported(format!("Not a number: {self}"))
    }

    pub fn as_byte(&self) -> i8 {
        match &self.value {
            Value::Number(n) => n.byte_value(),
            Value::Str(s) => nfe(parse_byte(s)),
            _ => self.not_a_number(),
        }
    }

    pub fn as_short(&self) -> i16 {
        match &self.value {
            Value::Number(n) => n.short_value(),
            Value::Str(s) => nfe(parse_short(s)),
            _ => self.not_a_number(),
        }
    }

    pub fn as_int(&self) -> i32 {
        match &self.value {
            Value::Number(n) => n.int_value(),
            Value::Str(s) => nfe(parse_int(s, 10)),
            _ => self.not_a_number(),
        }
    }

    pub fn as_long(&self) -> i64 {
        match &self.value {
            Value::Number(n) => n.long_value(),
            Value::Str(s) => nfe(parse_long(s, 10)),
            _ => self.not_a_number(),
        }
    }

    pub fn as_float(&self) -> f32 {
        match &self.value {
            Value::Number(n) => n.float_value(),
            Value::Str(s) => nfe(parse_float(s)),
            _ => self.not_a_number(),
        }
    }

    pub fn as_double(&self) -> f64 {
        match &self.value {
            Value::Number(n) => n.double_value(),
            Value::Str(s) => nfe(parse_double(s)),
            _ => self.not_a_number(),
        }
    }

    pub fn as_string(&self) -> String {
        match &self.value {
            Value::Str(s) => s.to_string(),
            Value::Number(n) => n.to_string(),
            _ => unsupported(format!("Not a string: {self}")),
        }
    }

    pub fn as_bool(&self) -> bool {
        match &self.value {
            Value::Bool(b) => *b,
            Value::Str(s) => crate::rt::java::equals_ignore_case(s, "true"),
            _ => unsupported(format!("Not a bool: {self}")),
        }
    }

    pub fn get(&self, name: &str) -> Option<Jval> {
        self.as_object().get(&name.to_string()).cloned()
    }

    /// `add(String name, Jval val)`; a null `val` is stored as [`Jval::NULL`].
    pub fn add_named(&self, name: &str, val: Option<Jval>) {
        self.as_object_mut().put(name.to_string(), val.unwrap_or(Self::NULL));
    }

    /// `add(String name, String val)`
    pub fn add_named_str(&self, name: &str, val: Option<&str>) {
        self.add_named(name, Some(Self::value_of_string(val)));
    }

    /// `add(Jval value)`: appends to this array.
    pub fn add(&self, value: Jval) -> &Self {
        self.as_array_mut().add(value);
        self
    }

    /// `add(String value)`
    pub fn add_str(&self, value: Option<&str>) -> &Self {
        let v = match value {
            Some(s) => Self::string(s),
            None => Self::NULL,
        };
        self.add(v)
    }

    /// `add(Number value)`
    pub fn add_num(&self, value: impl Into<Num>) -> &Self {
        self.add(Self::num(value.into()))
    }

    /// `add(boolean value)`
    pub fn add_bool(&self, value: bool) -> &Self {
        self.add(Self::value_of_bool(value))
    }

    /// `put(String name, Jval val)`: does nothing for a null value.
    pub fn put(&self, name: &str, val: Option<Jval>) -> &Self {
        if let Some(v) = val {
            self.add_named(name, Some(v));
        }
        self
    }

    /// `put(String name, String val)`
    pub fn put_str(&self, name: &str, val: Option<&str>) -> &Self {
        if val.is_some() {
            self.add_named_str(name, val);
        }
        self
    }

    /// `put(String name, Number val)`
    pub fn put_num(&self, name: &str, val: impl Into<Num>) -> &Self {
        self.add_named(name, Some(Self::num(val.into())));
        self
    }

    /// `put(String name, boolean val)`
    pub fn put_bool(&self, name: &str, val: bool) -> &Self {
        self.add_named(name, Some(Self::value_of_bool(val)));
        self
    }

    pub fn remove(&self, name: &str) -> Option<Jval> {
        self.as_object_mut().remove_key(&name.to_string())
    }

    pub fn has(&self, name: &str) -> bool {
        self.as_object().contains_key(&name.to_string())
    }

    pub fn get_int(&self, name: &str, default_value: i32) -> i32 {
        self.get(name).map_or(default_value, |v| v.as_int())
    }

    pub fn get_long(&self, name: &str, default_value: i64) -> i64 {
        self.get(name).map_or(default_value, |v| v.as_long())
    }

    pub fn get_float(&self, name: &str, default_value: f32) -> f32 {
        self.get(name).map_or(default_value, |v| v.as_float())
    }

    pub fn get_double(&self, name: &str, default_value: f64) -> f64 {
        self.get(name).map_or(default_value, |v| v.as_double())
    }

    pub fn get_bool(&self, name: &str, default_value: bool) -> bool {
        self.get(name).map_or(default_value, |v| v.as_bool())
    }

    /// `getString(String name)`: defaults to `""`.
    pub fn get_string(&self, name: &str) -> String {
        self.get_string_or(name, "").unwrap_or_default()
    }

    /// `getString(String name, String defaultValue)`; the default may be null.
    pub fn get_string_or<'a>(&self, name: &str, default_value: impl Into<Option<&'a str>>) -> Option<String> {
        match self.get(name) {
            Some(v) if !v.is_null() => Some(v.as_string()),
            _ => default_value.into().map(str::to_string),
        }
    }

    /// Writes the JSON representation of this value in its minimal form, without any additional whitespace.
    pub fn write_to(&self, writer: &mut String) {
        self.write_to_format(writer, Jformat::plain);
    }

    /// Writes the JSON/Hjson representation of this value using the given formatting.
    pub fn write_to_format(&self, writer: &mut String, format: Jformat) {
        match format {
            Jformat::plain => Jwriter::save(self, false, true, writer, 0),
            Jformat::minimal => Jwriter::save(self, false, false, writer, 0),
            Jformat::formatted => Jwriter::save(self, true, true, writer, 0),
            Jformat::hjson => Hwriter::save(Some(self), writer, -1, "", true),
        }
    }

    /// Returns the JSON/Hjson string for this value using the given formatting.
    /// @param format controls the formatting
    /// @return a JSON/Hjson string that represents this value
    pub fn to_string_format(&self, format: Jformat) -> String {
        let mut s = String::new();
        self.write_to_format(&mut s, format);
        s
    }
}

impl fmt::Display for Jval {
    /// Returns the JSON string for this value in its minimal form, without any additional whitespace.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.value {
            Value::Null => f.write_str("null"),
            Value::Number(n) => {
                let mut s = n.to_string();
                if s.ends_with(".0") {
                    s.truncate(s.len() - 2);
                }
                f.write_str(&s.replace('E', "e"))
            }
            Value::Str(s) => f.write_str(s),
            Value::Bool(b) => write!(f, "{b}"),
            _ => f.write_str(&self.to_string_format(Jformat::plain)),
        }
    }
}

impl PartialEq for Jval {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

struct Hparser {
    buffer: Vec<u16>,
    index: i32,
    buffer_length: i32,
    line: i32,
    line_offset: i32,
    current: i32,
    capture_buffer: Option<Vec<u16>>,
    capture_start: i32,
    raw_start: i32,
    escaped: bool,
    is_array: bool,
}

type PResult<T> = Result<T, JsonParseException>;

fn sioobe(msg: String) -> JsonParseException {
    JsonParseException::other("StringIndexOutOfBoundsException", msg)
}

impl Hparser {
    fn new(buffer: Vec<u16>) -> Self {
        let buffer_length = buffer.len() as i32;
        let mut p = Hparser {
            buffer,
            index: 0,
            buffer_length,
            line: 1,
            line_offset: 0,
            current: 0,
            capture_buffer: None,
            capture_start: 0,
            raw_start: 0,
            escaped: false,
            is_array: false,
        };
        p.reset();
        p
    }

    fn is_white_space_c(ch: i32) -> bool {
        ch == b' ' as i32 || ch == b'\t' as i32 || ch == b'\n' as i32 || ch == b'\r' as i32
    }

    fn reset(&mut self) {
        self.index = 0;
        self.line_offset = 0;
        self.current = 0;
        self.line = 1;
        self.capture_buffer = None;
        self.escaped = false;
    }

    fn parse(&mut self) -> PResult<Jval> {
        //braces for the root object are optional

        self.read();
        self.skip_white_space();

        match self.current {
            0x5B | 0x7B => {
                let v = self.read_value()?;
                self.check_trailing(v)
            }
            _ => {
                // assume we have a root object without braces
                let r = self.read_object(true).and_then(|v| self.check_trailing(v));
                match r {
                    Ok(v) => Ok(v),
                    Err(exception) => {
                        // test if we are dealing with a single JSON value instead (true/false/null/num/"")
                        self.reset();
                        self.read();
                        self.skip_white_space();
                        if let Ok(v) = self.read_value().and_then(|v| self.check_trailing(v)) {
                            return Ok(v);
                        }
                        Err(exception) // throw original error
                    }
                }
            }
        }
    }

    fn check_trailing(&mut self, v: Jval) -> PResult<Jval> {
        self.skip_white_space();
        if !self.is_end_of_text() {
            return Err(self.error(&format!("Extra characters in input: {}", self.current)));
        }
        Ok(v)
    }

    fn read_value(&mut self) -> PResult<Jval> {
        match self.current {
            0x27 | 0x22 => self.read_string(),
            0x5B => self.read_array(),
            0x7B => self.read_object(false),
            _ => self.read_tfnns(),
        }
    }

    fn b(&self, i: i32) -> u16 {
        self.buffer[i as usize]
    }

    fn read_tfnns(&mut self) -> PResult<Jval> {
        let start = self.index - 1;
        let first = self.current;
        if Hwriter::is_punctuator_char(first) {
            return Err(self.error(&format!(
                "Found a punctuator character '{}' when expecting a quoteless string (check your syntax)",
                from_utf16(&[first as u16])
            )));
        }

        loop {
            self.read();
            let c = self.current;
            let is_comment = c == b'#' as i32 || (c == b'/' as i32 && (self.peek() == b'/' as i32 || self.peek() == b'*' as i32));
            let is_eol = c < 0
                || c == b'\r' as i32
                || c == b'\n' as i32
                || (c == b',' as i32 && self.is_array)
                || c == b']' as i32
                || c == b'}' as i32
                || is_comment;
            if is_eol || c == b',' as i32 {
                let stop = if c < 0 { self.index } else { self.index - 1 }; // position of the stopping char, not yet part of the value

                match first as u8 {
                    b'f' | b'n' | b't' => {
                        let (mut s, mut e) = (start, stop);
                        while s < e && Self::is_trim_char(self.b(s)) {
                            s += 1;
                        }
                        while e > s && Self::is_trim_char(self.b(e - 1)) {
                            e -= 1;
                        }
                        let len = e - s;
                        if len == 5 && self.region_matches(s, "false") {
                            return Ok(Jval::FALSE);
                        }
                        if len == 4 && self.region_matches(s, "null") {
                            return Ok(Jval::NULL);
                        }
                        if len == 4 && self.region_matches(s, "true") {
                            return Ok(Jval::TRUE);
                        }
                    }
                    _ => {
                        if first == b'-' as i32 || (first >= b'0' as i32 && first <= b'9' as i32) {
                            if let Some(n) = Self::try_parse_number(&self.buffer, start, stop, false) {
                                return Ok(n);
                            }
                        }
                    }
                }
                if is_eol {
                    let mut end = stop;
                    //remove trailing comma
                    if end > start && self.b(end - 1) == b',' as u16 {
                        end -= 1;
                    }
                    //trim like String.trim() (<= 0x20), matching original .trim() behavior
                    let (mut s, mut e) = (start, end);
                    while s < e && Self::is_trim_char(self.b(s)) {
                        s += 1;
                    }
                    while e > s && Self::is_trim_char(self.b(e - 1)) {
                        e -= 1;
                    }
                    return Ok(Jval::string(&from_utf16(&self.buffer[s as usize..e as usize])));
                }
            }
        }
    }

    fn is_digit(ch: u16) -> bool {
        (b'0' as u16..=b'9' as u16).contains(&ch)
    }

    /// `tryParseNumber(char[] buf, int from, int to, boolean stopAtNext)`
    fn try_parse_number(buf: &[u16], from: i32, to: i32, stop_at_next: bool) -> Option<Jval> {
        let at = |i: i32| buf[i as usize];
        let (mut idx, len) = (from, to);
        if idx < len && at(idx) == b'-' as u16 {
            idx += 1;
        }

        if idx >= len {
            return None;
        }
        let first = at(idx);
        idx += 1;
        if !Self::is_digit(first) {
            return None;
        }

        if first == b'0' as u16 && idx < len && Self::is_digit(at(idx)) {
            return None; // leading zero is not allowed
        }

        while idx < len && Self::is_digit(at(idx)) {
            idx += 1;
        }

        // frac
        if idx < len && at(idx) == b'.' as u16 {
            idx += 1;
            if idx >= len || !Self::is_digit(at(idx)) {
                return None;
            }
            idx += 1;
            while idx < len && Self::is_digit(at(idx)) {
                idx += 1;
            }
        }

        // exp
        if idx < len && crate::rt::java::char_to_lower(at(idx)) == b'e' as u16 {
            idx += 1;
            if idx < len && (at(idx) == b'+' as u16 || at(idx) == b'-' as u16) {
                idx += 1;
            }
            if idx >= len || !Self::is_digit(at(idx)) {
                return None;
            }
            idx += 1;
            while idx < len && Self::is_digit(at(idx)) {
                idx += 1;
            }
        }

        let last = idx;
        while idx < len && Self::is_white_space_c(at(idx) as i32) {
            idx += 1;
        }

        let mut found_stop = false;
        if idx < len && stop_at_next {
            let ch = at(idx);
            if ch == b',' as u16
                || ch == b'}' as u16
                || ch == b']' as u16
                || ch == b'#' as u16
                || (ch == b'/' as u16 && len > idx + 1 && (at(idx + 1) == b'/' as u16 || at(idx + 1) == b'*' as u16))
            {
                found_stop = true;
            }
        }

        if idx < len && !found_stop {
            return None;
        }

        let is_decimal = (from..last).any(|i| {
            let c = at(i);
            c == b'.' as u16 || c == b'e' as u16 || c == b'E' as u16
        });

        let str = from_utf16(&buf[from as usize..last as usize]);

        if !is_decimal {
            if let Ok(l) = parse_long(&str, 10) {
                return Some(Jval::num(Num::Long(l)));
            }
        }

        Some(Jval::num(Num::Double(nfe(parse_double(&str)))))
    }

    /// `tryParseNumber(String value)`
    fn try_parse_number_str(value: &str) -> Option<Jval> {
        let buf = utf16(value);
        Self::try_parse_number(&buf, 0, buf.len() as i32, true)
    }

    fn region_matches(&self, off: i32, kw: &str) -> bool {
        kw.bytes().enumerate().all(|(i, k)| self.b(off + i as i32) == k as u16)
    }

    /// Matches String.trim()'s definition (chars <= 0x20), used where the original relied on .trim().
    fn is_trim_char(c: u16) -> bool {
        c <= b' ' as u16
    }

    fn read_array(&mut self) -> PResult<Jval> {
        self.is_array = true;
        self.read();
        let array = Jval::new_array();
        self.skip_white_space();
        if self.read_if(b']') {
            return Ok(array);
        }
        loop {
            self.skip_white_space();
            let v = self.read_value()?;
            array.add(v);
            self.skip_white_space();
            if self.read_if(b',') {
                self.skip_white_space(); // , is optional
            }
            if self.read_if(b']') {
                break;
            } else if self.is_end_of_text() {
                return Err(self.error("End of input while parsing an array (did you forget a closing ']'?)"));
            }
        }
        self.is_array = false;
        Ok(array)
    }

    fn read_object(&mut self, object_without_braces: bool) -> PResult<Jval> {
        if !object_without_braces {
            self.read();
        }
        let object = Jval::new_object();
        self.skip_white_space();
        loop {
            if object_without_braces {
                if self.is_end_of_text() {
                    break;
                }
            } else {
                if self.is_end_of_text() {
                    return Err(self.error("End of input while parsing an object (did you forget a closing '}'?)"));
                }
                if self.read_if(b'}') {
                    break;
                }
            }
            let name = self.read_name()?;
            self.skip_white_space();
            if !self.read_if(b':') {
                return Err(self.expected("':'"));
            }
            self.skip_white_space();
            let v = self.read_value()?;
            object.as_object_mut().put_add(name, v);
            self.skip_white_space();
            if self.read_if(b',') {
                self.skip_white_space(); // , is optional
            }
        }
        Ok(object)
    }

    fn read_name(&mut self) -> PResult<String> {
        if self.current == b'"' as i32 || self.current == b'\'' as i32 {
            return self.read_string_internal(false);
        }

        let mut name: Vec<u16> = Vec::new();
        let mut space: i32 = -1;
        let start = self.index;
        loop {
            let c = self.current;
            if c == b':' as i32 {
                if name.is_empty() {
                    return Err(self.error("Found ':' but no key name (for an empty key name use quotes)"));
                } else if space >= 0 && space != name.len() as i32 {
                    self.index = start + space;
                    return Err(self.error("Found whitespace in your key name (use quotes to include)"));
                }
                return Ok(from_utf16(&name));
            } else if Self::is_white_space_c(c) {
                if space < 0 {
                    space = name.len() as i32;
                }
            } else if c < b' ' as i32 {
                return Err(self.error("Name is not closed"));
            } else if Hwriter::is_punctuator_char(c) {
                return Err(self.error(&format!(
                    "Found '{}' where a key name was expected (check your syntax or use quotes if the key name includes {{}}[],: or whitespace)",
                    from_utf16(&[c as u16])
                )));
            } else {
                name.push(c as u16);
            }
            self.read();
        }
    }

    fn read_ml_string(&mut self) -> PResult<String> {
        // Parse a multiline string value.
        let mut sb: Vec<u16> = Vec::new();
        let mut triple = 0;

        // we are at '''
        let indent = self.index - self.line_offset - 4;

        // skip white/to (newline)
        while Self::is_white_space_c(self.current) && self.current != b'\n' as i32 {
            self.read();
        }
        if self.current == b'\n' as i32 {
            self.read();
            self.skip_indent(indent);
        }

        // When parsing for string values, we must look for " and \ characters.
        loop {
            if self.current < 0 {
                return Err(self.error("Bad multiline string"));
            } else if self.current == b'\'' as i32 {
                triple += 1;
                self.read();
                if triple == 3 {
                    match sb.last() {
                        Some(&c) => {
                            if c == b'\n' as u16 {
                                sb.pop();
                            }
                        }
                        None => return Err(sioobe("index -1,length 0".into())),
                    }
                    return Ok(from_utf16(&sb));
                } else {
                    continue;
                }
            } else {
                while triple > 0 {
                    sb.push(b'\'' as u16);
                    triple -= 1;
                }
            }
            if self.current == b'\n' as i32 {
                sb.push(b'\n' as u16);
                self.read();
                self.skip_indent(indent);
            } else {
                if self.current != b'\r' as i32 {
                    sb.push(self.current as u16);
                }
                self.read();
            }
        }
    }

    fn skip_indent(&mut self, mut indent: i32) {
        while indent > 0 {
            indent -= 1;
            if Self::is_white_space_c(self.current) && self.current != b'\n' as i32 {
                self.read();
            } else {
                break;
            }
        }
    }

    fn read_string(&mut self) -> PResult<Jval> {
        Ok(Jval::string(&self.read_string_internal(true)?))
    }

    fn read_string_internal(&mut self, allow_ml: bool) -> PResult<String> {
        // callees make sure that (current=='"' || current=='\'')
        let exit_ch = self.current;
        self.read();
        self.start_capture();
        while self.current >= 0 && self.current != exit_ch {
            if self.current == b'\\' as i32 {
                self.read_escape()?;
            } else {
                self.read();
            }
        }
        let string = self.end_capture()?;
        self.read();

        if allow_ml && exit_ch == b'\'' as i32 && self.current == b'\'' as i32 && string.is_empty() {
            // ''' indicates a multiline string
            self.read();
            self.read_ml_string()
        } else {
            Ok(string)
        }
    }

    fn start_capture(&mut self) {
        self.capture_start = self.index - 1; // current already holds buffer[index-1]
        self.raw_start = self.capture_start;
        self.escaped = false;
    }

    fn read_escape(&mut self) -> PResult<()> {
        // flush the raw (unescaped) run seen so far, up to this backslash
        let backslash_pos = self.index - 1;
        let raw = self.buffer[self.raw_start as usize..backslash_pos as usize].to_vec();
        self.capture_buffer.get_or_insert_with(|| Vec::with_capacity(32)).extend_from_slice(&raw);
        self.escaped = true;

        self.read(); // consume '\', current -> escape designator
        let c = self.current;
        let out: u16 = match c {
            0x22 | 0x27 | 0x23 | 0x2F | 0x5C => c as u16,
            0x62 => 0x08,
            0x66 => 0x0C,
            0x6E => 0x0A,
            0x72 => 0x0D,
            0x74 => 0x09,
            0x75 => {
                let mut hex_chars = [0u16; 4];
                for h in &mut hex_chars {
                    self.read();
                    if !self.is_hex_digit() {
                        return Err(self.expected("hexadecimal digit"));
                    }
                    *h = self.current as u16;
                }
                nfe(parse_int(&from_utf16(&hex_chars), 16)) as u16
            }
            _ => return Err(self.expected("valid escape sequence")),
        };
        self.capture_buffer.as_mut().unwrap().push(out);
        self.read(); // advance past the escape sequence
        self.raw_start = self.index - 1; // next raw run starts here
        Ok(())
    }

    fn end_capture(&mut self) -> PResult<String> {
        let end = self.index - 1; // current is exitCh (or -1 on unterminated input, pre-existing edge case)
        let (from, to) = if self.escaped { (self.raw_start, end) } else { (self.capture_start, end) };
        if from < 0 || to < from || to > self.buffer_length {
            return Err(sioobe(format!("offset {from}, count {}, length {}", to - from, self.buffer_length)));
        }
        let run = &self.buffer[from as usize..to as usize];
        if self.escaped {
            let cb = self.capture_buffer.as_mut().unwrap();
            cb.extend_from_slice(run);
            let result = from_utf16(cb);
            cb.clear(); // reuse the builder for the next escaped string, if any
            Ok(result)
        } else {
            Ok(from_utf16(run)) // single copy, common case
        }
    }

    fn read_if(&mut self, ch: u8) -> bool {
        if self.current != ch as i32 {
            return false;
        }
        self.read();
        true
    }

    fn skip_white_space(&mut self) {
        while !self.is_end_of_text() {
            while self.is_white_space() {
                self.read();
            }
            if self.current == b'#' as i32 || (self.current == b'/' as i32 && self.peek() == b'/' as i32) {
                loop {
                    self.read();
                    if !(self.current >= 0 && self.current != b'\n' as i32) {
                        break;
                    }
                }
            } else if self.current == b'/' as i32 && self.peek() == b'*' as i32 {
                self.read();
                loop {
                    self.read();
                    if !(self.current >= 0 && !(self.current == b'*' as i32 && self.peek() == b'/' as i32)) {
                        break;
                    }
                }
                self.read();
                self.read();
            } else {
                break;
            }
        }
    }

    fn read(&mut self) {
        if self.current == b'\n' as i32 {
            self.line += 1;
            self.line_offset = self.index;
        }
        self.current = if self.index < self.buffer_length {
            self.index += 1;
            self.buffer[self.index as usize - 1] as i32
        } else {
            -1
        };
    }

    fn peek(&self) -> i32 {
        let p = self.index;
        if p < self.buffer_length {
            self.buffer[p as usize] as i32
        } else {
            -1
        }
    }

    fn expected(&self, expected: &str) -> JsonParseException {
        if self.is_end_of_text() {
            return self.error("Unexpected end of input");
        }
        self.error(&format!("Expected {expected}"))
    }

    fn error(&self, message: &str) -> JsonParseException {
        let column = self.index - self.line_offset;
        let offset = if self.is_end_of_text() { self.index } else { self.index - 1 };
        JsonParseException::new(message, offset, self.line, column - 1)
    }

    fn is_white_space(&self) -> bool {
        // (char)current: -1 becomes U+FFFF, not whitespace
        Self::is_white_space_c(self.current)
    }

    fn is_hex_digit(&self) -> bool {
        let c = self.current;
        (b'0' as i32..=b'9' as i32).contains(&c) || (b'a' as i32..=b'f' as i32).contains(&c) || (b'A' as i32..=b'F' as i32).contains(&c)
    }

    fn is_end_of_text(&self) -> bool {
        self.current == -1
    }
}

struct Hwriter;

impl Hwriter {
    fn nl(tw: &mut String, level: i32) {
        tw.push('\n');
        for _ in 0..level {
            tw.push_str("  ");
        }
    }

    fn save(value: Option<&Jval>, tw: &mut String, level: i32, separator: &str, no_indent: bool) {
        let Some(value) = value else {
            tw.push_str(separator);
            tw.push_str("null");
            return;
        };

        match value.get_type() {
            Jtype::object => {
                let obj = value.as_object();
                if !no_indent {
                    tw.push(' ');
                }
                if level >= 0 {
                    tw.push('{');
                }
                for (index, (key, val)) in obj.entries().enumerate() {
                    if !(index == 0 && level < 0) {
                        Self::nl(tw, level + 1);
                    }
                    tw.push_str(&Self::escape_name(key));
                    tw.push(':');
                    Self::save(Some(val), tw, level + 1, " ", false);
                }

                if obj.size() > 0 {
                    Self::nl(tw, level);
                }
                if level >= 0 {
                    tw.push('}');
                }
            }
            Jtype::array => {
                let arr = value.as_array();
                let n = arr.size();
                if !no_indent {
                    tw.push(' ');
                }
                tw.push('[');
                for i in 0..n {
                    Self::nl(tw, level + 1);
                    Self::save(Some(arr.get(i)), tw, level + 1, "", true);
                }
                if n > 0 {
                    Self::nl(tw, level);
                }
                tw.push(']');
            }
            Jtype::bool => {
                tw.push_str(separator);
                tw.push_str(if value.is_true() { "true" } else { "false" });
            }
            Jtype::string => Self::write_string(&value.as_string(), tw, level, separator),
            _ => {
                tw.push_str(separator);
                tw.push_str(&value.to_string());
            }
        }
    }

    fn escape_name(name: &str) -> String {
        if name.is_empty() || Self::needs_escape_name(name) {
            format!("\"{}\"", Jwriter::escape_string(name))
        } else {
            name.to_string()
        }
    }

    fn needs_escape_name(name: &str) -> bool {
        let n = utf16(name);
        let len = n.len();
        for i in 0..len {
            let c = n[i];
            if matches!(c, 0x2C | 0x7B | 0x5B | 0x7D | 0x5D | 0x3A | 0x22 | 0x27 | 0x20 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0D) {
                return true;
            }
            if c == b'/' as u16 && i + 1 < len && (n[i + 1] == b'/' as u16 || n[i + 1] == b'*' as u16) {
                return true;
            }
        }
        false
    }

    fn write_string(value: &str, tw: &mut String, level: i32, separator: &str) {
        let v = utf16(value);
        let len = v.len();
        if len == 0 {
            tw.push_str(separator);
            tw.push_str("\"\"");
            return;
        }

        let (left, right) = (v[0], v[len - 1]);
        let left1 = if len > 1 { v[1] } else { 0 };

        let ws = |c: u16| Hparser::is_white_space_c(c as i32);
        if ws(left)
            || ws(right)
            || left == b'"' as u16
            || left == b'\'' as u16
            || left == b'#' as u16
            || (left == b'/' as u16 && (left1 == b'*' as u16 || left1 == b'/' as u16))
            || Self::is_punctuator_char(left as i32)
            || Self::starts_with_keyword(value)
            || Hparser::try_parse_number_str(value).is_some()
            || Self::contains_quote_char(&v)
        {
            let (mut no_escape, mut no_escape_ml, mut all_white) = (true, true, true);
            for &ch in &v {
                if !(no_escape || no_escape_ml || all_white) {
                    break;
                }
                if no_escape && Self::needs_escape(ch) {
                    no_escape = false;
                }
                if no_escape_ml && Self::needs_escape_ml(ch) {
                    no_escape_ml = false;
                }
                if all_white && !ws(ch) {
                    all_white = false;
                }
            }

            if no_escape {
                tw.push_str(separator);
                tw.push('"');
                tw.push_str(value);
                tw.push('"');
                return;
            }

            if no_escape_ml && !all_white && !value.contains("'''") {
                Self::write_ml_string(value, tw, level, separator);
            } else {
                tw.push_str(separator);
                tw.push('"');
                tw.push_str(&Jwriter::escape_string(value));
                tw.push('"');
            }
        } else {
            tw.push_str(separator);
            tw.push_str(value);
        }
    }

    fn contains_quote_char(value: &[u16]) -> bool {
        value.iter().any(|&c| Self::needs_quotes(c))
    }

    fn write_ml_string(value: &str, tw: &mut String, mut level: i32, separator: &str) {
        let replaced = value.replace('\r', "");
        let lines: Vec<&str> = replaced.split('\n').collect();

        if lines.len() == 1 {
            tw.push_str(separator);
            tw.push_str("'''");
            tw.push_str(lines[0]);
            tw.push_str("'''");
        } else {
            level += 1;
            Self::nl(tw, level);
            tw.push_str("'''");

            for line in lines {
                Self::nl(tw, if !line.is_empty() { level } else { 0 });
                tw.push_str(line);
            }
            Self::nl(tw, level);
            tw.push_str("'''");
        }
    }

    fn starts_with_keyword(text: &str) -> bool {
        let t = utf16(text);
        let mut p = if text.starts_with("true") || text.starts_with("null") {
            4
        } else if text.starts_with("false") {
            5
        } else {
            return false;
        };
        while p < t.len() && Hparser::is_white_space_c(t[p] as i32) {
            p += 1;
        }
        if p == t.len() {
            return true;
        }
        let ch = t[p];
        ch == b',' as u16
            || ch == b'}' as u16
            || ch == b']' as u16
            || ch == b'#' as u16
            || (ch == b'/' as u16 && t.len() > p + 1 && (t[p + 1] == b'/' as u16 || t[p + 1] == b'*' as u16))
    }

    fn is_punctuator_char(c: i32) -> bool {
        matches!(c, 0x7B | 0x7D | 0x5B | 0x5D | 0x2C | 0x3A)
    }

    fn needs_quotes(c: u16) -> bool {
        matches!(c, 0x09 | 0x0C | 0x08 | 0x0A | 0x0D | 0x5D | 0x5B | 0x2C)
    }

    fn needs_escape(c: u16) -> bool {
        c == b'"' as u16 || c == b'\\' as u16 || Self::needs_quotes(c)
    }

    fn needs_escape_ml(c: u16) -> bool {
        match c {
            0x0A | 0x0D | 0x09 => false,
            _ => Self::needs_quotes(c),
        }
    }
}

struct Jwriter;

impl Jwriter {
    fn nl(tw: &mut String, level: i32) {
        tw.push('\n');
        for _ in 0..level {
            tw.push_str("  ");
        }
    }

    fn save(value: &Jval, format: bool, include_quotes: bool, tw: &mut String, level: i32) {
        let mut following = false;
        match value.get_type() {
            Jtype::object => {
                let obj = value.as_object();
                tw.push('{');
                for (key, v) in obj.entries() {
                    if following {
                        tw.push(',');
                    }
                    if format {
                        Self::nl(tw, level + 1);
                    }
                    if include_quotes {
                        tw.push('"');
                        tw.push_str(&Self::escape_string(key));
                        tw.push_str("\":");
                    } else {
                        tw.push_str(&Hwriter::escape_name(key));
                        tw.push(':');
                    }

                    let v_type = v.get_type();
                    if format && v_type != Jtype::array && v_type != Jtype::object {
                        tw.push(' ');
                    }
                    Self::save(v, format, include_quotes, tw, level + 1);
                    following = true;
                }
                if following && format {
                    Self::nl(tw, level);
                }
                tw.push('}');
            }
            Jtype::array => {
                let arr = value.as_array();
                tw.push('[');
                for v in arr.iter() {
                    if following {
                        tw.push(',');
                    }
                    if v.get_type() != Jtype::array && format {
                        Self::nl(tw, level + 1);
                    }
                    Self::save(v, format, include_quotes, tw, level + 1);
                    following = true;
                }
                if following && format {
                    Self::nl(tw, level);
                }
                tw.push(']');
            }
            Jtype::bool => tw.push_str(if value.is_true() { "true" } else { "false" }),
            Jtype::string => {
                if include_quotes {
                    tw.push('"');
                    tw.push_str(&Self::escape_string(&value.as_string()));
                    tw.push('"');
                } else {
                    tw.push_str(&Hwriter::escape_name(&value.as_string()));
                }
            }
            _ => tw.push_str(&value.to_string()),
        }
    }

    fn escape_string(src: &str) -> String {
        let mut sb = String::with_capacity(src.len());
        for c in src.chars() {
            match Self::get_escaped_char(c) {
                Some(e) => sb.push_str(e),
                None => sb.push(c),
            }
        }
        sb
    }

    fn get_escaped_char(c: char) -> Option<&'static str> {
        match c {
            '"' => Some("\\\""),
            '\t' => Some("\\t"),
            '\n' => Some("\\n"),
            '\r' => Some("\\r"),
            '\u{c}' => Some("\\f"),
            '\u{8}' => Some("\\b"),
            '\\' => Some("\\\\"),
            _ => None,
        }
    }
}
