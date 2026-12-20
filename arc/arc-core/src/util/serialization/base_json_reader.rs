// port of: Arc-160.8/arc-core/src/arc/util/serialization/BaseJsonReader.java

use super::json_value::JsonValue;
use super::serialization_exception::SerializationException;
use crate::files::fi::Fi;
use crate::rt::throwable::Throwable;
use std::io::Read;
use std::panic::{AssertUnwindSafe, catch_unwind};

pub trait BaseJsonReader {
    /// `parse(InputStream input)`
    fn try_parse_stream(&mut self, input: &mut dyn Read) -> Result<JsonValue, SerializationException>;

    /// `parse(InputStream input)`, throwing.
    fn parse_stream(&mut self, input: &mut dyn Read) -> JsonValue {
        self.try_parse_stream(input).unwrap_or_else(|e| e.throw())
    }

    /// `parse(Fi file)`: `parse(file.read())`.
    fn try_parse_file(&mut self, file: &Fi) -> Result<JsonValue, SerializationException> {
        self.try_parse_stream(&mut file.read())
    }

    /// `parse(Fi file)`, throwing.
    fn parse_file(&mut self, file: &Fi) -> JsonValue {
        self.try_parse_file(file).unwrap_or_else(|e| e.throw())
    }
}

/// `try{ ... }catch(Exception ex){ throw new SerializationException("Error parsing file: " + file, ex); }`
/// (also catches the `RuntimeException`s that `Fi` raises as panics).
pub(crate) fn wrap_file_errors(
    file: &Fi,
    f: impl FnOnce() -> Result<JsonValue, SerializationException>,
) -> Result<JsonValue, SerializationException> {
    let cause = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(v)) => return Ok(v),
        Ok(Err(e)) => e.to_throwable(),
        Err(p) => Throwable::from_panic(p.as_ref()),
    };
    Err(SerializationException::with_cause(format!("Error parsing file: {file}"), cause))
}
