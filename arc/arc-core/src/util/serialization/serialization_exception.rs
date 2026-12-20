// port of: Arc-160.8/arc-core/src/arc/util/serialization/SerializationException.java

use crate::rt::throwable::Throwable;
use std::fmt;

/// Indicates an error during serialization due to misconfiguration or during deserialization due to invalid input data.
///
/// Thrown in Java; here it is returned through `Result` by the `try_*` entry points, and the panicking
/// entry points panic with `"SerializationException: " + get_message()`.
/// @author Nathan Sweet
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SerializationException {
    /// `super.getMessage()`; `None` for the no-argument constructor.
    message: Option<String>,
    cause: Option<Box<Throwable>>,
    trace: Option<String>,
}

pub const CLASS_NAME: &str = "arc.util.serialization.SerializationException";

impl SerializationException {
    /// `new SerializationException()`
    pub fn empty() -> Self {
        Self::default()
    }

    /// `new SerializationException(String message)`
    pub fn new(message: impl Into<String>) -> Self {
        SerializationException { message: Some(message.into()), cause: None, trace: None }
    }

    /// `new SerializationException(String message, Throwable cause)`
    pub fn with_cause(message: impl Into<String>, cause: Throwable) -> Self {
        SerializationException { message: Some(message.into()), cause: Some(Box::new(cause)), trace: None }
    }

    /// `new SerializationException(Throwable cause)`: the message is `""`.
    pub fn from_cause(cause: Throwable) -> Self {
        SerializationException { message: Some(String::new()), cause: Some(Box::new(cause)), trace: None }
    }

    /// Returns true if any of the exceptions that caused this exception are of the specified type
    /// (`class_name` is a fully qualified or simple class name; exact match, no subclass check).
    pub fn caused_by(&self, class_name: &str) -> bool {
        let mut cause = self.cause.as_deref();
        while let Some(c) = cause {
            if c.class_name == class_name || c.simple_name() == class_name {
                return true;
            }
            cause = c.get_cause();
        }
        false
    }

    pub fn get_cause(&self) -> Option<&Throwable> {
        self.cause.as_deref()
    }

    pub fn get_message(&self) -> Option<String> {
        let Some(trace) = &self.trace else {
            return self.message.clone();
        };
        let mut sb = String::with_capacity(512);
        // StringBuilder.append(null) appends "null"
        sb.push_str(self.message.as_deref().unwrap_or("null"));
        if !sb.is_empty() {
            sb.push('\n');
        }
        sb.push_str("Serialization trace:");
        sb.push_str(trace);
        Some(sb)
    }

    /// Adds information to the exception message about where in the the object graph serialization failure occurred. Serializers
    /// can catch {@link SerializationException}, add trace information, and rethrow the exception.
    pub fn add_trace(&mut self, info: &str) {
        let trace = self.trace.get_or_insert_with(|| String::with_capacity(512));
        trace.push('\n');
        trace.push_str(info);
    }

    /// The equivalent `Throwable` (for `Log.err`, `Strings.neatError`…).
    pub fn to_throwable(&self) -> Throwable {
        let mut t = Throwable::new(CLASS_NAME, self.get_message().as_deref());
        if let Some(c) = &self.cause {
            t = t.with_cause((**c).clone());
        }
        t
    }

    /// `throw this`: panics with `"SerializationException: <message>"`.
    pub fn throw(&self) -> ! {
        panic!("SerializationException: {}", self.get_message().unwrap_or_default())
    }
}

impl fmt::Display for SerializationException {
    /// `Throwable.toString()`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.get_message() {
            Some(m) => write!(f, "{CLASS_NAME}: {m}"),
            None => f.write_str(CLASS_NAME),
        }
    }
}

impl std::error::Error for SerializationException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause.as_deref().map(|c| c as &(dyn std::error::Error + 'static))
    }
}

impl From<SerializationException> for Throwable {
    fn from(e: SerializationException) -> Self {
        e.to_throwable()
    }
}

impl From<std::io::Error> for SerializationException {
    /// `new SerializationException(IOException)`
    fn from(e: std::io::Error) -> Self {
        SerializationException::from_cause(Throwable::from(e))
    }
}
