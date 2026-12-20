// port of: Arc-160.8/arc-core/src/arc/util/ArcRuntimeException.java

//! `ArcRuntimeException`: thrown sites use `panic!("ArcRuntimeException: msg")`; these constructors
//! build the equivalent `Throwable` value where an exception object is needed.

use crate::rt::throwable::Throwable;

pub const CLASS_NAME: &str = "arc.util.ArcRuntimeException";

pub struct ArcRuntimeException;

impl ArcRuntimeException {
    /// `new ArcRuntimeException(String message)`
    #[allow(clippy::new_ret_no_self)]
    pub fn new(message: &str) -> Throwable {
        Throwable::new(CLASS_NAME, Some(message))
    }

    /// `new ArcRuntimeException(Throwable t)`: message is `t.toString()`, like Java.
    pub fn from_cause(t: Throwable) -> Throwable {
        Throwable::new(CLASS_NAME, Some(&t.to_string())).with_cause(t)
    }

    /// `new ArcRuntimeException(String message, Throwable t)`
    pub fn with_cause(message: &str, t: Throwable) -> Throwable {
        Throwable::new(CLASS_NAME, Some(message)).with_cause(t)
    }
}
