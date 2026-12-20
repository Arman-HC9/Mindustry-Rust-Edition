// port of: Arc-160.8/extensions/profiling/src/arc/profiling/GLErrorListener.java

//! Listener for GL errors detected by `GLProfiler`.
//! @author Jan Polák
//! @see GLProfiler
//!
//! Port notes: the listener is a closure. `getCallName()` walks the Java stack to find the GL method that called
//! `check()`; the interceptors record that name in a thread-local while they check, which gives the same result.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::rt::throwable::Throwable;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;

/// `GLErrorListener.onError(String error)`: put your error logging code here.
/// @see GLInterceptor#resolveErrorNumber(int)
pub type GLErrorListener = Rc<dyn Fn(&str)>;

thread_local! {
    static CALL_NAME: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Listener that will log using Log.error GL error name and GL function.
pub fn logging_listener() -> GLErrorListener {
    Rc::new(|error: &str| {
        let place = get_call_name();

        if let Some(place) = place {
            Log::err_throwable(&Throwable::runtime(Strings::format("[GLProfiler] Error @ from @", &[&error, &place])));
        } else {
            Log::err_throwable(&Throwable::runtime(Strings::format("[GLProfiler] Error @", &[&error])));
        }
    })
}

/// Listener that will throw a ArcRuntimeException with error name.
pub fn throwing_listener() -> GLErrorListener {
    Rc::new(|error: &str| {
        let place = get_call_name();

        if let Some(place) = place {
            panic!("RuntimeException: {}", Strings::format("[GLProfiler] Error @ from @", &[&error, &place]));
        } else {
            panic!("RuntimeException: {}", Strings::format("[GLProfiler] Error @", &[&error]));
        }
    })
}

/// The GL method being checked by an interceptor, if any.
pub fn get_call_name() -> Option<String> {
    CALL_NAME.with(|c| c.borrow().clone())
}

/// Port helper: runs `f` (an interceptor's `check()`) with `name` as the current GL call.
pub(crate) fn with_call_name<R>(name: &str, f: impl FnOnce() -> R) -> R {
    let previous = CALL_NAME.with(|c| c.replace(Some(name.to_string())));
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            CALL_NAME.with(|c| *c.borrow_mut() = previous);
        }
    }
    let _restore = Restore(previous);
    f()
}
