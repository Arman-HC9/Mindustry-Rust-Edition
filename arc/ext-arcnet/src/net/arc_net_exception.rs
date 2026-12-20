// port of: Arc-160.8/extensions/arcnet/src/arc/net/ArcNetException.java

//! A network protocol error (Java `RuntimeException` subclass). [`NetError`] is what the I/O paths return: Java throws
//! either an `IOException` or an `ArcNetException`, which the callers handle differently.

use std::fmt;
use std::io;

#[derive(Debug)]
pub struct ArcNetException {
    pub message: Option<String>,
    pub cause: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl ArcNetException {
    /// `ArcNetException()`
    pub fn new() -> Self {
        ArcNetException { message: None, cause: None }
    }

    /// `ArcNetException(String message)`
    pub fn msg(message: impl Into<String>) -> Self {
        ArcNetException { message: Some(message.into()), cause: None }
    }

    /// `ArcNetException(String message, Throwable cause)`
    pub fn with_cause(message: impl Into<String>, cause: impl std::error::Error + Send + Sync + 'static) -> Self {
        ArcNetException { message: Some(message.into()), cause: Some(Box::new(cause)) }
    }

    /// `ArcNetException(Throwable cause)` (the message is the cause's `toString()`)
    pub fn from_cause(cause: impl std::error::Error + Send + Sync + 'static) -> Self {
        ArcNetException { message: Some(cause.to_string()), cause: Some(Box::new(cause)) }
    }

    /// `getMessage()`
    pub fn get_message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

impl Default for ArcNetException {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ArcNetException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.message {
            Some(m) => write!(f, "arc.net.ArcNetException: {m}"),
            None => write!(f, "arc.net.ArcNetException"),
        }
    }
}

impl std::error::Error for ArcNetException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause.as_deref().map(|e| e as &(dyn std::error::Error + 'static))
    }
}

/// An `IOException` or an `ArcNetException`.
#[derive(Debug)]
pub enum NetError {
    Io(io::Error),
    Net(ArcNetException),
}

impl NetError {
    /// `getMessage()`
    pub fn message(&self) -> Option<String> {
        match self {
            NetError::Io(e) => Some(e.to_string()),
            NetError::Net(e) => e.message.clone(),
        }
    }
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetError::Io(e) => write!(f, "java.io.IOException: {e}"),
            NetError::Net(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for NetError {}

impl From<io::Error> for NetError {
    fn from(e: io::Error) -> Self {
        NetError::Io(e)
    }
}

impl From<ArcNetException> for NetError {
    fn from(e: ArcNetException) -> Self {
        NetError::Net(e)
    }
}

/// `new SocketException(message)`
pub fn socket_exception(message: &str) -> io::Error {
    io::Error::other(message.to_string())
}
