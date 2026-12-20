// port of: Arc-160.8/arc-core/src/arc/util/serialization/UBJsonWriter.java

use super::base_json_writer::{BaseJsonWriter, JsonPrimitive};
use super::json_value::JsonValue;
use super::json_writer::OutputType;
use crate::rt::java::{double_to_long_bits, float_to_int_bits};
use std::io::{self, Write};

fn illegal_state(msg: &str) -> io::Error {
    io::Error::other(format!("IllegalStateException: {msg}"))
}

/// Builder style API for emitting UBJSON.
/// @author Justin Shapcott
pub struct UBJsonWriter<W: Write> {
    out: W,
    /// `true` for arrays.
    stack: Vec<bool>,
    named: bool,
}

impl<W: Write> UBJsonWriter<W> {
    pub fn new(out: W) -> Self {
        UBJsonWriter { out, stack: Vec::new(), named: false }
    }

    pub fn into_inner(self) -> W {
        self.out
    }

    pub fn get_writer(&mut self) -> &mut W {
        &mut self.out
    }

    /// Resets this writer so it can be reused.
    pub fn reset(&mut self) {
        self.stack.clear();
        self.named = false;
    }

    fn byte(&mut self, b: u8) -> io::Result<()> {
        self.out.write_all(&[b])
    }

    fn short(&mut self, v: i16) -> io::Result<()> {
        self.out.write_all(&v.to_be_bytes())
    }

    fn int(&mut self, v: i32) -> io::Result<()> {
        self.out.write_all(&v.to_be_bytes())
    }

    fn long(&mut self, v: i64) -> io::Result<()> {
        self.out.write_all(&v.to_be_bytes())
    }

    fn float(&mut self, v: f32) -> io::Result<()> {
        self.int(float_to_int_bits(v))
    }

    fn double(&mut self, v: f64) -> io::Result<()> {
        self.long(double_to_long_bits(v))
    }

    fn char(&mut self, v: u16) -> io::Result<()> {
        self.out.write_all(&v.to_be_bytes())
    }

    /// Length prefix (`i`/`I`/`l` + length) then the UTF-8 bytes.
    fn sized_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        let len = bytes.len() as i32;
        if len <= i8::MAX as i32 {
            self.byte(b'i')?;
            self.byte(len as u8)?;
        } else if len <= i16::MAX as i32 {
            self.byte(b'I')?;
            self.short(len as i16)?;
        } else {
            self.byte(b'l')?;
            self.int(len)?;
        }
        self.out.write_all(bytes)
    }

    /// Accepts a value or a container where the current item needs one (the "Name must be set." check).
    fn check_name(&mut self) -> io::Result<()> {
        if let Some(&array) = self.stack.last() {
            if !array {
                if !self.named {
                    return Err(illegal_state("Name must be set."));
                }
                self.named = false;
            }
        }
        Ok(())
    }

    fn open(&mut self, array: bool) -> io::Result<()> {
        self.check_name()?;
        self.byte(if array { b'[' } else { b'{' })?;
        self.stack.push(array);
        Ok(())
    }

    /// Appends a `byte` value to the stream. This corresponds to the `int8` value type in the UBJSON specification.
    pub fn value_byte(&mut self, value: i8) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'i')?;
        self.byte(value as u8)
    }

    /// Appends a `short` value to the stream. This corresponds to the `int16` value type in the UBJSON specification.
    pub fn value_short(&mut self, value: i16) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'I')?;
        self.short(value)
    }

    /// Appends an `int` value to the stream. This corresponds to the `int32` value type in the UBJSON specification.
    pub fn value_int(&mut self, value: i32) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'l')?;
        self.int(value)
    }

    /// Appends a `long` value to the stream. This corresponds to the `int64` value type in the UBJSON specification.
    pub fn value_long(&mut self, value: i64) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'L')?;
        self.long(value)
    }

    /// Appends a `float` value to the stream. This corresponds to the `float32` value type in the UBJSON specification.
    pub fn value_float(&mut self, value: f32) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'd')?;
        self.float(value)
    }

    /// Appends a `double` value to the stream. This corresponds to the `float64` value type in the UBJSON specification.
    pub fn value_double(&mut self, value: f64) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'D')?;
        self.double(value)
    }

    /// Appends a `boolean` value to the stream. This corresponds to the `boolean` value type in the UBJSON specification.
    pub fn value_bool(&mut self, value: bool) -> io::Result<()> {
        self.check_name()?;
        self.byte(if value { b'T' } else { b'F' })
    }

    /// Appends a `char` value to the stream. Because, in Java, a `char` is 16 bytes, this corresponds to the `int16`
    /// value type in the UBJSON specification.
    pub fn value_char(&mut self, value: u16) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'I')?;
        self.char(value)
    }

    /// Appends a `String` value to the stream. This corresponds to the `string` value type in the UBJSON specification.
    pub fn value_str(&mut self, value: &str) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'S')?;
        self.sized_bytes(value.as_bytes())
    }

    /// Typed array header: `[` `$` type `#` count (an int value).
    fn typed_array(&mut self, t: u8, len: usize) -> io::Result<()> {
        self.open(true)?;
        self.byte(b'$')?;
        self.byte(t)?;
        self.byte(b'#')?;
        self.value_int(len as i32)
    }

    /// `pop(true)`: the typed array has a count, no `]` is written.
    fn pop_silent(&mut self) -> io::Result<()> {
        self.pop_impl(true)
    }

    /// Appends an optimized `byte array` value to the stream. As an optimized array, the `int8` value type marker and
    /// element count are encoded once at the array marker instead of for each element.
    pub fn value_bytes(&mut self, values: &[i8]) -> io::Result<()> {
        self.typed_array(b'i', values.len())?;
        for &v in values {
            self.byte(v as u8)?;
        }
        self.pop_silent()
    }

    /// Appends an optimized `short array` value to the stream.
    pub fn value_shorts(&mut self, values: &[i16]) -> io::Result<()> {
        self.typed_array(b'I', values.len())?;
        for &v in values {
            self.short(v)?;
        }
        self.pop_silent()
    }

    /// Appends an optimized `int array` value to the stream.
    pub fn value_ints(&mut self, values: &[i32]) -> io::Result<()> {
        self.typed_array(b'l', values.len())?;
        for &v in values {
            self.int(v)?;
        }
        self.pop_silent()
    }

    /// Appends an optimized `long array` value to the stream.
    pub fn value_longs(&mut self, values: &[i64]) -> io::Result<()> {
        self.typed_array(b'L', values.len())?;
        for &v in values {
            self.long(v)?;
        }
        self.pop_silent()
    }

    /// Appends an optimized `float array` value to the stream.
    pub fn value_floats(&mut self, values: &[f32]) -> io::Result<()> {
        self.typed_array(b'd', values.len())?;
        for &v in values {
            self.float(v)?;
        }
        self.pop_silent()
    }

    /// Appends an optimized `double array` value to the stream.
    pub fn value_doubles(&mut self, values: &[f64]) -> io::Result<()> {
        self.typed_array(b'D', values.len())?;
        for &v in values {
            self.double(v)?;
        }
        self.pop_silent()
    }

    /// Appends a `boolean array` value to the stream.
    pub fn value_bools(&mut self, values: &[bool]) -> io::Result<()> {
        self.open(true)?;
        for &v in values {
            self.byte(if v { b'T' } else { b'F' })?;
        }
        self.pop_impl(false)
    }

    /// Appends an optimized `char array` value to the stream.
    pub fn value_chars(&mut self, values: &[u16]) -> io::Result<()> {
        self.typed_array(b'C', values.len())?;
        for &v in values {
            self.char(v)?;
        }
        self.pop_silent()
    }

    /// Appends an optimized `String array` value to the stream.
    pub fn value_strs(&mut self, values: &[&str]) -> io::Result<()> {
        self.typed_array(b'S', values.len())?;
        for v in values {
            self.sized_bytes(v.as_bytes())?;
        }
        self.pop_silent()
    }

    /// Appends the given JsonValue, including all its fields recursively, to the stream.
    pub fn value_json(&mut self, value: &JsonValue) -> io::Result<()> {
        let name = value.name();
        if value.is_object() || value.is_array() {
            if let Some(n) = &name {
                self.name(n)?;
            }
            self.open(value.is_array())?;
            let mut child = value.child();
            while let Some(c) = child {
                self.value_json(&c)?;
                child = c.next();
            }
            return self.pop();
        }
        if let Some(n) = &name {
            self.name(n)?;
        }
        if value.is_boolean() {
            self.value_bool(value.as_boolean())
        } else if value.is_double() {
            self.value_double(value.as_double())
        } else if value.is_long() {
            self.value_long(value.as_long())
        } else if value.is_string() {
            self.value_str(&value.as_string().unwrap_or_default())
        } else {
            // isNull
            self.value_null()
        }
    }

    /// Appends a `null` value to the stream.
    pub fn value_null(&mut self) -> io::Result<()> {
        self.check_name()?;
        self.byte(b'Z')
    }

    /// `set(String name)`: appends a named `null` array value to the stream.
    pub fn set_null(&mut self, name: &str) -> io::Result<()> {
        self.name(name)?;
        self.value_null()
    }

    pub fn set_bytes(&mut self, name: &str, value: &[i8]) -> io::Result<()> {
        self.name(name)?;
        self.value_bytes(value)
    }

    pub fn set_shorts(&mut self, name: &str, value: &[i16]) -> io::Result<()> {
        self.name(name)?;
        self.value_shorts(value)
    }

    pub fn set_ints(&mut self, name: &str, value: &[i32]) -> io::Result<()> {
        self.name(name)?;
        self.value_ints(value)
    }

    pub fn set_longs(&mut self, name: &str, value: &[i64]) -> io::Result<()> {
        self.name(name)?;
        self.value_longs(value)
    }

    pub fn set_floats(&mut self, name: &str, value: &[f32]) -> io::Result<()> {
        self.name(name)?;
        self.value_floats(value)
    }

    pub fn set_doubles(&mut self, name: &str, value: &[f64]) -> io::Result<()> {
        self.name(name)?;
        self.value_doubles(value)
    }

    pub fn set_bools(&mut self, name: &str, value: &[bool]) -> io::Result<()> {
        self.name(name)?;
        self.value_bools(value)
    }

    pub fn set_chars(&mut self, name: &str, value: &[u16]) -> io::Result<()> {
        self.name(name)?;
        self.value_chars(value)
    }

    pub fn set_strs(&mut self, name: &str, value: &[&str]) -> io::Result<()> {
        self.name(name)?;
        self.value_strs(value)
    }

    /// `pop(boolean silent)`: ends the current object or array; `silent` writes no end marker.
    fn pop_impl(&mut self, silent: bool) -> io::Result<()> {
        if self.named {
            return Err(illegal_state("Expected an object, array, or value since a name was set."));
        }
        let Some(array) = self.stack.pop() else { return Err(illegal_state("Array is empty.")) };
        if !silent {
            self.byte(if array { b']' } else { b'}' })?;
        }
        Ok(())
    }

    /// Flushes the underlying stream. This forces any buffered output bytes to be written out to the stream.
    pub fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

impl<W: Write> BaseJsonWriter for UBJsonWriter<W> {
    fn set_output_type(&mut self, _output_type: OutputType) {
        //irrelevant
    }

    fn set_quote_long_values(&mut self, _quote_long_values: bool) {
        //irrelevant
    }

    /// Appends a name for the next object, array, or value.
    fn name(&mut self, name: &str) -> io::Result<()> {
        if !matches!(self.stack.last(), Some(false)) {
            return Err(illegal_state("Current item must be an object."));
        }
        self.sized_bytes(name.as_bytes())?;
        self.named = true;
        Ok(())
    }

    /// Begins a new object container. To finish the object call {@link #pop()}.
    fn object(&mut self) -> io::Result<()> {
        self.open(false)
    }

    /// Begins a new array container. To finish the array call {@link #pop()}.
    fn array(&mut self) -> io::Result<()> {
        self.open(true)
    }

    /// Appends the object to the stream, if it is a known value type. This is a convenience method that calls through to the
    /// appropriate value method.
    fn value(&mut self, value: JsonPrimitive) -> io::Result<()> {
        match value {
            JsonPrimitive::Null => self.value_null(),
            JsonPrimitive::Byte(v) => self.value_byte(v),
            JsonPrimitive::Short(v) => self.value_short(v),
            JsonPrimitive::Int(v) => self.value_int(v),
            JsonPrimitive::Long(v) => self.value_long(v),
            JsonPrimitive::Float(v) => self.value_float(v),
            JsonPrimitive::Double(v) => self.value_double(v),
            JsonPrimitive::Char(v) => self.value_char(v),
            JsonPrimitive::Str(s) => self.value_str(&s),
            JsonPrimitive::Bool(b) => self.value_bool(b),
        }
    }

    fn object_named(&mut self, name: &str) -> io::Result<()> {
        self.name(name)?;
        self.object()
    }

    fn array_named(&mut self, name: &str) -> io::Result<()> {
        self.name(name)?;
        self.array()
    }

    fn set(&mut self, name: &str, value: JsonPrimitive) -> io::Result<()> {
        self.name(name)?;
        self.value(value)
    }

    /// Ends the current object or array and pops it off of the element stack.
    fn pop(&mut self) -> io::Result<()> {
        self.pop_impl(false)
    }

    /// Closes the underlying output stream and releases any system resources associated with the stream.
    fn close(&mut self) -> io::Result<()> {
        while !self.stack.is_empty() {
            self.pop()?;
        }
        self.out.flush()
    }
}
