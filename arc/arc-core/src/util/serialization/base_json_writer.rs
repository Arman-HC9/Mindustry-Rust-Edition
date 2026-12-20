// port of: Arc-160.8/arc-core/src/arc/util/serialization/BaseJsonWriter.java

use super::json_writer::OutputType;
use std::io;

/// The values `BaseJsonWriter.value(Object)` accepts: `null`, the boxed primitives, `Character` and strings.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonPrimitive {
    Null,
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Char(u16),
    Str(String),
    Bool(bool),
}

impl JsonPrimitive {
    pub fn is_number(&self) -> bool {
        matches!(
            self,
            JsonPrimitive::Byte(_)
                | JsonPrimitive::Short(_)
                | JsonPrimitive::Int(_)
                | JsonPrimitive::Long(_)
                | JsonPrimitive::Float(_)
                | JsonPrimitive::Double(_)
        )
    }

    /// `Number.longValue()`, for numbers.
    pub fn long_value(&self) -> i64 {
        match *self {
            JsonPrimitive::Byte(v) => v as i64,
            JsonPrimitive::Short(v) => v as i64,
            JsonPrimitive::Int(v) => v as i64,
            JsonPrimitive::Long(v) => v,
            JsonPrimitive::Float(v) => crate::rt::java::f2l(v),
            JsonPrimitive::Double(v) => crate::rt::java::d2l(v),
            _ => 0,
        }
    }

    /// `Number.doubleValue()`, for numbers.
    pub fn double_value(&self) -> f64 {
        match *self {
            JsonPrimitive::Byte(v) => v as f64,
            JsonPrimitive::Short(v) => v as f64,
            JsonPrimitive::Int(v) => v as f64,
            JsonPrimitive::Long(v) => v as f64,
            JsonPrimitive::Float(v) => v as f64,
            JsonPrimitive::Double(v) => v,
            _ => 0.0,
        }
    }

    /// `String.valueOf(value)` (`"null"` for null).
    pub fn to_java_string(&self) -> String {
        use crate::rt::java::{double_to_string, float_to_string, from_utf16};
        match self {
            JsonPrimitive::Null => "null".into(),
            JsonPrimitive::Byte(v) => v.to_string(),
            JsonPrimitive::Short(v) => v.to_string(),
            JsonPrimitive::Int(v) => v.to_string(),
            JsonPrimitive::Long(v) => v.to_string(),
            JsonPrimitive::Float(v) => float_to_string(*v),
            JsonPrimitive::Double(v) => double_to_string(*v),
            JsonPrimitive::Char(c) => from_utf16(&[*c]),
            JsonPrimitive::Str(s) => s.clone(),
            JsonPrimitive::Bool(b) => b.to_string(),
        }
    }
}

macro_rules! prim_from {
    ($($t:ty => $v:ident),*) => {$(
        impl From<$t> for JsonPrimitive {
            fn from(v: $t) -> Self {
                JsonPrimitive::$v(v)
            }
        }
    )*};
}
prim_from!(i8 => Byte, i16 => Short, i32 => Int, i64 => Long, f32 => Float, f64 => Double, String => Str, bool => Bool);

impl From<&str> for JsonPrimitive {
    fn from(v: &str) -> Self {
        JsonPrimitive::Str(v.to_string())
    }
}

impl From<&String> for JsonPrimitive {
    fn from(v: &String) -> Self {
        JsonPrimitive::Str(v.clone())
    }
}

impl<T: Into<JsonPrimitive>> From<Option<T>> for JsonPrimitive {
    fn from(v: Option<T>) -> Self {
        match v {
            Some(v) => v.into(),
            None => JsonPrimitive::Null,
        }
    }
}

/// Java's methods return `this` for chaining; here they return `()` so the trait stays object safe.
pub trait BaseJsonWriter {
    fn set_output_type(&mut self, output_type: OutputType);

    fn set_quote_long_values(&mut self, quote_long_values: bool);

    fn name(&mut self, name: &str) -> io::Result<()>;

    fn object(&mut self) -> io::Result<()>;

    fn array(&mut self) -> io::Result<()>;

    fn value(&mut self, value: JsonPrimitive) -> io::Result<()>;

    /// `object(String name)`
    fn object_named(&mut self, name: &str) -> io::Result<()>;

    /// `array(String name)`
    fn array_named(&mut self, name: &str) -> io::Result<()>;

    fn set(&mut self, name: &str, value: JsonPrimitive) -> io::Result<()>;

    fn pop(&mut self) -> io::Result<()>;

    /// `Closeable.close()`
    fn close(&mut self) -> io::Result<()>;
}
