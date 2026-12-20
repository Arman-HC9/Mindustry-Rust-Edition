// port of: Arc-160.8/arc-core/src/arc/util/Threads.java

//! Utilities for threaded programming.
//!
//! Port notes: executors, futures, thread-locals and threads are the `java.util.concurrent` stand-ins of
//! [`crate::rt::concurrent`]. Runnables run on other threads are `Send` closures. Rust threads all end with the process,
//! so `thread` (non-daemon) and `daemon` only differ by intent.
//! `throwAppException` posts through the thread-safe side of `Core.app` (`Core::app_post`).

use std::time::Duration;

use crate::rt::concurrent::{ExecutorService, Future, QueueKind, Thread, ThreadLocal, start_thread};
use crate::rt::throwable::Throwable;
use crate::util::os::OS;

pub struct Threads;

impl Threads {
    /// `local(Prov<T> prov)`
    pub fn local<T>(prov: impl Fn() -> T + Send + Sync + 'static) -> ThreadLocal<T> {
        ThreadLocal::new(prov)
    }

    /// `await(Future<T> future)`: the result, or an `ArcRuntimeException` wrapping the task's failure.
    pub fn await_future<T>(future: &Future<T>) -> T {
        match future.take() {
            Ok(v) => v,
            Err(cause) => panic!("ArcRuntimeException: {}", cause),
        }
    }

    /// `awaitAll(Seq<? extends Future<?>> futures)`
    pub fn await_all<'a, T: 'a>(futures: impl IntoIterator<Item = &'a Future<T>>) {
        for f in futures {
            if let Err(cause) = f.join() {
                panic!("ArcRuntimeException: {}", cause);
            }
        }
    }

    /// `executor(@Nullable String name, int threads)`: an executor with a fixed number of threads which do not expire.
    pub fn executor_named(name: Option<&str>, threads: i32) -> ExecutorService {
        ExecutorService::fixed(threads, name)
    }

    /// `executor(int threads)`
    pub fn executor_threads(threads: i32) -> ExecutorService {
        ExecutorService::fixed(threads, None)
    }

    /// `executor(@Nullable String name)`: one thread per core.
    pub fn executor_name(name: Option<&str>) -> ExecutorService {
        Self::executor_named(name, OS::get().cores)
    }

    /// `executor()`
    pub fn executor() -> ExecutorService {
        Self::executor_name(None)
    }

    /// `unboundedExecutor(@Nullable String name, int min)`: an executor with no max thread count. Threads expire after 1
    /// minute of inactivity; `min` is the number of threads to keep alive at all times after they are first started.
    pub fn unbounded_executor_min(name: Option<&str>, min: i32) -> ExecutorService {
        ExecutorService::new(min, i32::MAX, Duration::from_secs(60), QueueKind::Synchronous, name)
    }

    /// `unboundedExecutor(@Nullable String name)`
    pub fn unbounded_executor_named(name: Option<&str>) -> ExecutorService {
        Self::unbounded_executor_min(name, 0)
    }

    /// `unboundedExecutor()`
    pub fn unbounded_executor() -> ExecutorService {
        Self::unbounded_executor_named(None)
    }

    /// `boundedExecutor(@Nullable String name, int max)`: an executor with a max thread count. Threads expire after 1 minute
    /// of inactivity.
    pub fn bounded_executor(name: Option<&str>, max: i32) -> ExecutorService {
        ExecutorService::new(max, max, Duration::from_secs(60), QueueKind::Unbounded, name).allow_core_thread_time_out(true)
    }

    /// `await(ExecutorService exec)`: shuts down the executor and waits for its termination indefinitely.
    pub fn await_executor(exec: &ExecutorService) {
        exec.shutdown();
        exec.await_termination(Duration::from_secs(i64::MAX as u64));
    }

    /// `sleep(long ms)`
    pub fn sleep(ms: i64) {
        if ms < 0 {
            panic!("IllegalArgumentException: timeout value is negative");
        }
        std::thread::sleep(Duration::from_millis(ms as u64));
    }

    /// `sleep(long ms, int ns)`
    pub fn sleep_nanos(ms: i64, ns: i32) {
        if ms < 0 {
            panic!("IllegalArgumentException: timeout value is negative");
        }
        if !(0..=999999).contains(&ns) {
            panic!("IllegalArgumentException: nanosecond timeout value out of range");
        }
        std::thread::sleep(Duration::from_millis(ms as u64) + Duration::from_nanos(ns as u64));
    }

    /// `throwAppException(Throwable t)`: throws an exception in the main game thread.
    pub fn throw_app_exception(t: Throwable) {
        let posted = crate::core::Core::app_post(Box::new(move || {
            if t.class_name.ends_with("RuntimeException") {
                panic!("{t}");
            } else {
                panic!("java.lang.RuntimeException: {t}");
            }
        }));
        if !posted {
            panic!("NullPointerException: Core.app is null");
        }
    }

    /// `thread(Runnable runnable)`: starts a new non-daemon thread.
    pub fn thread(runnable: impl FnOnce() + Send + 'static) -> Thread {
        Self::thread_named(None, runnable)
    }

    /// `thread(@Nullable String name, Runnable runnable)`
    pub fn thread_named(name: Option<&str>, runnable: impl FnOnce() + Send + 'static) -> Thread {
        start_thread(name, runnable)
    }

    /// `daemon(Runnable runnable)`: starts a new daemon thread.
    pub fn daemon(runnable: impl FnOnce() + Send + 'static) -> Thread {
        Self::daemon_named(None, runnable)
    }

    /// `daemon(@Nullable String name, Runnable runnable)`
    pub fn daemon_named(name: Option<&str>, runnable: impl FnOnce() + Send + 'static) -> Thread {
        start_thread(name, runnable)
    }
}
