// port of: Arc-160.8/arc-core/src/arc/util/UnsafeRunnable.java

use crate::rt::throwable::Throwable;

/// A runnable where anything might happen (`void run() throws Throwable`).
pub type UnsafeRunnable = std::rc::Rc<dyn Fn() -> Result<(), Throwable>>;
