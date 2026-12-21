//! Stand-in for `java.lang.Throwable`, for the ported code that inspects exceptions
//! (`Strings.neatError`, `Log.err`, crash handlers). Rust errors and panic payloads convert into it.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct StackFrame {
    pub class_name: String,
    pub method_name: String,
    pub line_number: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Throwable {
    /// Fully qualified class name, e.g. `java.lang.RuntimeException` or `arc.util.ArcRuntimeException`.
    pub class_name: String,
    pub message: Option<String>,
    pub cause: Option<Box<Throwable>>,
    pub stack_trace: Vec<StackFrame>,
}

impl Throwable {
    pub fn new(class_name: &str, message: Option<&str>) -> Self {
        Throwable { class_name: class_name.into(), message: message.map(Into::into), cause: None, stack_trace: Vec::new() }
    }

    /// A `java.lang.RuntimeException` with the given message.
    pub fn runtime(message: impl Into<String>) -> Self {
        Throwable { class_name: "java.lang.RuntimeException".into(), message: Some(message.into()), cause: None, stack_trace: Vec::new() }
    }

    pub fn with_cause(mut self, cause: Throwable) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    /// `new RuntimeException(cause)`: the message is the text of the cause.
    pub fn wrapping(cause: Throwable) -> Self {
        Self::runtime(cause.to_string()).with_cause(cause)
    }

    /// `SerializationException.addTrace(String info)`: the trace is a part of the message.
    pub fn add_trace(&mut self, info: &str) {
        const TITLE: &str = "Serialization trace:";
        let message = self.message.get_or_insert_with(|| "null".to_string());
        if !message.contains(TITLE) {
            if !message.is_empty() {
                message.push('\n');
            }
            message.push_str(TITLE);
        }
        message.push('\n');
        message.push_str(info);
    }

    /// From a Rust error (its `source()` chain becomes the causes).
    pub fn from_error(e: &(dyn std::error::Error + 'static)) -> Self {
        let mut t = Throwable { class_name: "java.lang.Exception".into(), message: Some(e.to_string()), cause: None, stack_trace: Vec::new() };
        if let Some(src) = e.source() {
            t.cause = Some(Box::new(Self::from_error(src)));
        }
        t
    }

    /// From a panic payload. A message of the form `"ClassName: message"` (as produced by the
    /// ported `throw` sites, e.g. `panic!("ArcRuntimeException: ...")`) restores the class name.
    pub fn from_panic(payload: &(dyn std::any::Any + Send)) -> Self {
        if let Some(t) = payload.downcast_ref::<Throwable>() {
            return t.clone();
        }
        let msg = if let Some(s) = payload.downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else {
            return Self::new("java.lang.RuntimeException", None);
        };
        // the panics of the language itself
        if let Some((length, index)) = msg.strip_prefix("index out of bounds: the len is ").and_then(|rest| rest.split_once(" but the index is ")) {
            return Self::new("java.lang.ArrayIndexOutOfBoundsException", Some(&format!("Index {index} out of bounds for length {length}")));
        }
        match msg.as_str() {
            "called `Option::unwrap()` on a `None` value" => Self::new("java.lang.NullPointerException", None),
            "attempt to divide by zero" | "attempt to calculate the remainder with a divisor of zero" => Self::new("java.lang.ArithmeticException", Some("/ by zero")),
            _ => Self::from(msg.as_str()),
        }
    }

    pub fn get_message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn get_cause(&self) -> Option<&Throwable> {
        self.cause.as_deref()
    }

    /// `getClass().getSimpleName()`
    pub fn simple_name(&self) -> &str {
        match self.class_name.rfind(['.', '$']) {
            Some(i) => &self.class_name[i + 1..],
            None => &self.class_name,
        }
    }

    /// `printStackTrace` output.
    pub fn stack_trace_string(&self) -> String {
        let mut out = String::new();
        let mut cur = Some(self);
        let mut first = true;
        while let Some(t) = cur {
            if !first {
                out.push_str("Caused by: ");
            }
            out.push_str(&t.to_string());
            out.push('\n');
            for f in &t.stack_trace {
                out.push_str(&format!("\tat {}.{}({})\n", f.class_name, f.method_name, f.line_number));
            }
            first = false;
            cur = t.get_cause();
        }
        out
    }
}

impl fmt::Display for Throwable {
    /// `Throwable.toString()`: class name, then ": message" if any.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.message {
            Some(m) => write!(f, "{}: {}", self.class_name, m),
            None => f.write_str(&self.class_name),
        }
    }
}

impl std::error::Error for Throwable {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause.as_deref().map(|c| c as &(dyn std::error::Error + 'static))
    }
}

/// The full name of the exception classes that the ported code calls by their simple names.
fn full_class_name(name: &str) -> String {
    let package = match name {
        "SerializationException" => "arc.util.serialization.",
        "JsonParseException" => "arc.util.serialization.Jval$",
        "ArcRuntimeException" => "arc.util.",
        "IOException" | "EOFException" | "FileNotFoundException" | "UncheckedIOException" => "java.io.",
        "BufferOverflowException" | "BufferUnderflowException" => "java.nio.",
        "ClosedChannelException" | "ClosedSelectorException" => "java.nio.channels.",
        "ArithmeticException"
        | "ArrayIndexOutOfBoundsException"
        | "ClassCastException"
        | "ClassNotFoundException"
        | "IllegalAccessException"
        | "IllegalArgumentException"
        | "IllegalStateException"
        | "IndexOutOfBoundsException"
        | "NegativeArraySizeException"
        | "NoSuchFieldException"
        | "NoSuchMethodException"
        | "NullPointerException"
        | "NumberFormatException"
        | "OutOfMemoryError"
        | "RuntimeException"
        | "StackOverflowError"
        | "StringIndexOutOfBoundsException"
        | "UnsupportedOperationException" => "java.lang.",
        _ => "",
    };
    format!("{package}{name}")
}

/// `"ClassName: message"` (or a class name alone); a text that does not start with the name of an exception is the message of a
/// `RuntimeException`.
impl From<&str> for Throwable {
    fn from(text: &str) -> Self {
        let (name, message) = match text.split_once(": ") {
            Some((name, message)) => (name, Some(message)),
            None => (text, None),
        };
        let is_class_name = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '$') && (name.ends_with("Exception") || name.ends_with("Error"));
        if is_class_name { Self::new(&full_class_name(name), message) } else { Self::runtime(text) }
    }
}

impl From<String> for Throwable {
    fn from(text: String) -> Self {
        Self::from(text.as_str())
    }
}

/// The errors of the operating system as the exceptions of `java.net`; any other error is an `IOException`.
impl From<std::io::Error> for Throwable {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind as K;
        let text = e.to_string();
        // "Connection refused (os error 111)"
        let message = if e.raw_os_error().is_some() { text.split(" (os error ").next().unwrap_or(&text) } else { &text };
        let class_name = match e.kind() {
            K::ConnectionRefused | K::NetworkUnreachable => "java.net.ConnectException",
            K::HostUnreachable => "java.net.NoRouteToHostException",
            K::AddrInUse | K::AddrNotAvailable => "java.net.BindException",
            K::ConnectionReset | K::ConnectionAborted | K::BrokenPipe => "java.net.SocketException",
            // (a read with a timeout fails with `EAGAIN`)
            K::WouldBlock => return Throwable::new("java.net.SocketTimeoutException", Some("Receive timed out")),
            K::TimedOut => "java.net.SocketTimeoutException",
            K::UnexpectedEof => "java.io.EOFException",
            // (the resolver of the system)
            _ if message.starts_with("failed to lookup address information") || message.ends_with("Name or service not known") => "java.net.UnknownHostException",
            _ => "java.io.IOException",
        };
        Throwable::new(class_name, Some(message))
    }
}

thread_local! {
    /// Depth of nested [`try_catch`] calls on this thread: panics inside them are not reported by the panic hook.
    static CATCHING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// Where the last panic inside a [`try_catch`] happened.
    static LAST_FRAME: std::cell::RefCell<Option<StackFrame>> = const { std::cell::RefCell::new(None) };
}

/// The place of a panic as a frame that `neatError` prints as `file.rs: line`.
fn frame_of(location: &std::panic::Location<'_>) -> StackFrame {
    let path = location.file();
    let (path, extension) = path.rsplit_once('.').unwrap_or((path, ""));
    StackFrame { class_name: path.replace("/src/", "/").trim_start_matches('/').replace('/', "."), method_name: extension.to_string(), line_number: location.line() as i32 }
}

static QUIET_HOOK: std::sync::Once = std::sync::Once::new();

/// `try{ f() }catch(Throwable t){ ... }`: runs `f`, turning a Java exception (a panic) into `Err(Throwable)` without the
/// panic being printed (the default hook still reports panics outside `try_catch`).
pub fn try_catch<T>(f: impl FnOnce() -> T) -> Result<T, Throwable> {
    QUIET_HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if CATCHING.with(|c| c.get()) == 0 {
                previous(info);
            } else {
                LAST_FRAME.with(|f| *f.borrow_mut() = info.location().map(frame_of));
            }
        }));
    });
    CATCHING.with(|c| c.set(c.get() + 1));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    CATCHING.with(|c| c.set(c.get() - 1));
    r.map_err(|p| {
        let mut t = Throwable::from_panic(&*p);
        if t.stack_trace.is_empty() {
            t.stack_trace.extend(LAST_FRAME.with(|f| f.borrow_mut().take()));
        }
        t
    })
}
