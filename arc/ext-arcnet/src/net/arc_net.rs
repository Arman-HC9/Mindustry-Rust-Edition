// port of: Arc-160.8/extensions/arcnet/src/arc/net/ArcNet.java

//! The global network error handler (`ArcNet.errorHandler`), called from the update threads.

use std::sync::{Arc, LazyLock, RwLock};

/// `Cons<Throwable>`
pub type ErrorHandler = Arc<dyn Fn(&dyn std::error::Error) + Send + Sync>;

static ERROR_HANDLER: LazyLock<RwLock<ErrorHandler>> = LazyLock::new(|| RwLock::new(Arc::new(|_| {})));

pub struct ArcNet;

impl ArcNet {
    /// `ArcNet.errorHandler = handler`
    pub fn set_error_handler(handler: ErrorHandler) {
        *ERROR_HANDLER.write().unwrap() = handler;
    }

    pub fn error_handler() -> ErrorHandler {
        ERROR_HANDLER.read().unwrap().clone()
    }

    pub fn handle_error(e: &dyn std::error::Error) {
        let h = Self::error_handler();
        h(e);
    }
}
