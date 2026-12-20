// port of: Arc-160.8/arc-core/src/arc/util/serialization/JsonWriter.java

use super::base_json_writer::{BaseJsonWriter, JsonPrimitive};
use std::io::{self, Write};

/// `IllegalStateException`s are raised as `io::ErrorKind::Other` errors carrying the Java message
/// (Java throws them unchecked; every caller already handles the `IOException` path).
fn illegal_state(msg: &str) -> io::Error {
    io::Error::other(format!("IllegalStateException: {msg}"))
}

/// Builder style API for emitting JSON.
/// @author Nathan Sweet
pub struct JsonWriter<W: Write> {
    writer: W,
    stack: Vec<JsonObject>,
    named: bool,
    output_type: OutputType,
    quote_long_values: bool,
}

impl<W: Write> JsonWriter<W> {
    pub fn new(writer: W) -> Self {
        JsonWriter { writer, stack: Vec::new(), named: false, output_type: OutputType::json, quote_long_values: false }
    }

    pub fn get_writer(&mut self) -> &mut W {
        &mut self.writer
    }

    pub fn into_inner(self) -> W {
        self.writer
    }

    fn current(&mut self) -> Option<&mut JsonObject> {
        self.stack.last_mut()
    }

    fn require_comma_or_name(&mut self) -> io::Result<()> {
        let named = self.named;
        let Some(current) = self.stack.last_mut() else { return Ok(()) };
        if current.array {
            if !current.needs_comma {
                current.needs_comma = true;
            } else {
                self.writer.write_all(b",")?;
            }
        } else {
            if !named {
                return Err(illegal_state("Name must be set."));
            }
            self.named = false;
        }
        Ok(())
    }

    fn push(&mut self, array: bool) -> io::Result<()> {
        self.writer.write_all(if array { b"[" } else { b"{" })?;
        self.stack.push(JsonObject { array, needs_comma: false });
        Ok(())
    }

    /// `Writer.write(char[], int, int)`: raw text, passed through.
    pub fn write_raw(&mut self, s: &str) -> io::Result<()> {
        self.writer.write_all(s.as_bytes())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

impl<W: Write> BaseJsonWriter for JsonWriter<W> {
    /// Sets the type of JSON output. Default is {@link OutputType#minimal}.
    fn set_output_type(&mut self, output_type: OutputType) {
        self.output_type = output_type;
    }

    /// When true, quotes long, double, BigInteger, BigDecimal types to prevent truncation in languages like JavaScript and PHP.
    /// This is not necessary when using arc, which handles these types without truncation. Default is false.
    fn set_quote_long_values(&mut self, quote_long_values: bool) {
        self.quote_long_values = quote_long_values;
    }

    fn name(&mut self, name: &str) -> io::Result<()> {
        let output_type = self.output_type;
        let Some(current) = self.current().filter(|c| !c.array) else {
            return Err(illegal_state("Current item must be an object."));
        };
        if !current.needs_comma {
            current.needs_comma = true;
        } else {
            self.writer.write_all(b",")?;
        }
        self.writer.write_all(output_type.quote_name(name).as_bytes())?;
        self.writer.write_all(b":")?;
        self.named = true;
        Ok(())
    }

    fn object(&mut self) -> io::Result<()> {
        self.require_comma_or_name()?;
        self.push(false)
    }

    fn array(&mut self) -> io::Result<()> {
        self.require_comma_or_name()?;
        self.push(true)
    }

    fn value(&mut self, mut value: JsonPrimitive) -> io::Result<()> {
        if self.quote_long_values && matches!(value, JsonPrimitive::Long(_) | JsonPrimitive::Double(_)) {
            value = JsonPrimitive::Str(value.to_java_string());
        } else if value.is_number() {
            let long_value = value.long_value();
            if value.double_value() == long_value as f64 {
                value = JsonPrimitive::Long(long_value);
            }
        }
        self.require_comma_or_name()?;
        let text = self.output_type.quote_value(&value);
        self.writer.write_all(text.as_bytes())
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

    fn pop(&mut self) -> io::Result<()> {
        if self.named {
            return Err(illegal_state("Expected an object, array, or value since a name was set."));
        }
        // Seq.pop() on an empty Seq throws IllegalStateException("Array is empty.")
        let Some(obj) = self.stack.pop() else { return Err(illegal_state("Array is empty.")) };
        self.writer.write_all(if obj.array { b"]" } else { b"}" })
    }

    fn close(&mut self) -> io::Result<()> {
        while !self.stack.is_empty() {
            self.pop()?;
        }
        self.writer.flush()
    }
}

crate::java_enum! {
    pub enum OutputType {
        /// Normal JSON, with all its double quotes.
        json,
        /// Like JSON, but names are only double quoted if necessary.
        javascript,
        /// Like JSON, but:
        /// - Names only require double quotes if they start with `space` or any of `":,}/` or they contain
        ///   `//` or `/*` or `:`.
        /// - Values only require double quotes if they start with `space` or any of `":,{[]/` or they
        ///   contain `//` or `/*` or any of `}],` or they are equal to `true`, `false`, or `null`.
        /// - Newlines are treated as commas, making commas optional in many cases.
        /// - C style comments may be used: `//...` or `/*...*/`
        minimal,
    }
}

/// `^[a-zA-Z_$][a-zA-Z_$0-9]*$`
fn matches_javascript(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// `^[^":,}/ ][^:]*$`
fn matches_minimal_name(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if !matches!(c, '"' | ':' | ',' | '}' | '/' | ' ') => {}
        _ => return false,
    }
    chars.all(|c| c != ':')
}

/// `^[^":,{\[\]/ ][^}\],]*$`
fn matches_minimal_value(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if !matches!(c, '"' | ':' | ',' | '{' | '[' | ']' | '/' | ' ') => {}
        _ => return false,
    }
    chars.all(|c| !matches!(c, '}' | ']' | ','))
}

fn escape_basic(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\r', "\\r").replace('\n', "\\n").replace('\t', "\\t")
}

impl OutputType {
    pub fn quote_value(self, value: &JsonPrimitive) -> String {
        if *value == JsonPrimitive::Null {
            return "null".into();
        }
        let string = value.to_java_string();
        if value.is_number() || matches!(value, JsonPrimitive::Bool(_)) {
            return string;
        }
        self.quote_string_value(&string)
    }

    /// `quoteValue(Object)` for a `String` argument.
    pub fn quote_string_value(self, string: &str) -> String {
        let buffer = escape_basic(string);
        if self == OutputType::minimal
            && string != "true"
            && string != "false"
            && string != "null"
            && !string.contains("//")
            && !string.contains("/*")
            && !buffer.is_empty()
            && !buffer.ends_with(' ')
            && matches_minimal_value(&buffer)
        {
            return buffer;
        }
        format!("\"{}\"", buffer.replace('"', "\\\""))
    }

    pub fn quote_name(self, value: &str) -> String {
        let buffer = escape_basic(value);
        match self {
            OutputType::minimal => {
                if !value.contains("//") && !value.contains("/*") && matches_minimal_name(&buffer) {
                    return buffer;
                }
                if matches_javascript(&buffer) {
                    return buffer;
                }
            }
            OutputType::javascript => {
                if matches_javascript(&buffer) {
                    return buffer;
                }
            }
            OutputType::json => {}
        }
        format!("\"{}\"", buffer.replace('"', "\\\""))
    }
}

struct JsonObject {
    array: bool,
    needs_comma: bool,
}
