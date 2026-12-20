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
        let msg = if let Some(s) = payload.downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = payload.downcast_ref::<String>() {
            s.clone()
        } else {
            return Self::new("java.lang.RuntimeException", None);
        };
        if let Some((name, rest)) = msg.split_once(": ") {
            let is_class_name = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '$');
            if is_class_name && (name.ends_with("Exception") || name.ends_with("Error")) {
                return Self::new(name, Some(rest));
            }
        }
        Self::runtime(msg)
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

impl From<std::io::Error> for Throwable {
    fn from(e: std::io::Error) -> Self {
        Throwable::new("java.io.IOException", Some(&e.to_string()))
    }
}

thread_local! {
    /// Depth of nested [`try_catch`] calls on this thread: panics inside them are not reported by the panic hook.
    static CATCHING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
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
            }
        }));
    });
    CATCHING.with(|c| c.set(c.get() + 1));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    CATCHING.with(|c| c.set(c.get() - 1));
    r.map_err(|p| Throwable::from_panic(&*p))
}
