//! `java.util.concurrent` stand-ins used by the ported code: [`ExecutorService`] (a `ThreadPoolExecutor` with the
//! configurations Arc creates), [`Future`], and [`ThreadLocal`].
//!
//! - Tasks are `Send` closures. A panicking task completes its future exceptionally (`ExecutionException`): the panic
//!   payload becomes a [`Throwable`] (see `Throwable::from_panic`); `execute` reports it to the thread's uncaught handler
//!   (`Log.err`), like a Java pool thread.
//! - Pool sizing follows `ThreadPoolExecutor`: below `core` threads a new worker is started for each submission; above it,
//!   tasks are queued (`LinkedBlockingQueue`) or handed off to an idle worker, a new one being started when none is idle
//!   (`SynchronousQueue`). Workers above `core` (or all of them with `allowCoreThreadTimeOut`) stop after `keep_alive` idle.
//! - Rust has no daemon/non-daemon distinction: every thread ends with the process.

use std::any::Any;
use std::cell::UnsafeCell;
use std::collections::{HashMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{JoinHandle, ThreadId};
use std::time::{Duration, Instant};

use crate::rt::throwable::Throwable;

type Job = Box<dyn FnOnce() + Send + 'static>;

/// How tasks wait when all core threads exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueKind {
    /// `LinkedBlockingQueue`: unbounded FIFO.
    Unbounded,
    /// `SynchronousQueue`: direct hand-off to an idle worker, or a new worker.
    Synchronous,
}

struct PoolState {
    queue: VecDeque<Job>,
    workers: usize,
    idle: usize,
    shutdown: bool,
}

struct PoolInner {
    state: Mutex<PoolState>,
    work: Condvar,
    terminated: Condvar,
    core: usize,
    max: usize,
    keep_alive: Duration,
    allow_core_timeout: bool,
    queue_kind: QueueKind,
    name: Option<String>,
    thread_counter: AtomicUsize,
}

/// `java.util.concurrent.ExecutorService` (a `ThreadPoolExecutor`). Cloning shares the pool.
#[derive(Clone)]
pub struct ExecutorService {
    inner: Arc<PoolInner>,
}

static POOL_NUMBER: AtomicUsize = AtomicUsize::new(1);

impl ExecutorService {
    /// `new ThreadPoolExecutor(core, max, keepAlive, ..., queue, factory)`; `name` is the thread name given by the factory
    /// (`None`: Java's default `Thread-N` naming is replaced by `pool-N-thread-M`).
    pub fn new(core: i32, max: i32, keep_alive: Duration, queue_kind: QueueKind, name: Option<&str>) -> Self {
        if core < 0 || max <= 0 || max < core {
            panic!("IllegalArgumentException");
        }
        ExecutorService {
            inner: Arc::new(PoolInner {
                state: Mutex::new(PoolState { queue: VecDeque::new(), workers: 0, idle: 0, shutdown: false }),
                work: Condvar::new(),
                terminated: Condvar::new(),
                core: core as usize,
                max: max as usize,
                keep_alive,
                allow_core_timeout: false,
                queue_kind,
                name: name.map(str::to_string).or_else(|| Some(format!("pool-{}", POOL_NUMBER.fetch_add(1, Ordering::Relaxed)))),
                thread_counter: AtomicUsize::new(1),
            }),
        }
    }

    /// `Executors.newFixedThreadPool(threads, factory)`
    pub fn fixed(threads: i32, name: Option<&str>) -> Self {
        Self::new(threads, threads, Duration::ZERO, QueueKind::Unbounded, name)
    }

    /// `allowCoreThreadTimeOut(value)`: must be called before any task is submitted.
    pub fn allow_core_thread_time_out(mut self, value: bool) -> Self {
        if value && self.inner.keep_alive.is_zero() {
            panic!("IllegalArgumentException: Core threads must have nonzero keep alive times");
        }
        Arc::get_mut(&mut self.inner).expect("allowCoreThreadTimeOut on a shared executor").allow_core_timeout = value;
        self
    }

    fn spawn_worker(&self, first: Job, st: &mut PoolState) {
        st.workers += 1;
        let inner = self.inner.clone();
        let base = inner.name.clone().unwrap_or_default();
        // named factories (Threads.newThread) give every thread the same name; the default factory numbers them
        let name = if base.starts_with("pool-") {
            format!("{base}-thread-{}", inner.thread_counter.fetch_add(1, Ordering::Relaxed))
        } else {
            base
        };
        std::thread::Builder::new()
            .name(name)
            .spawn(move || worker_loop(inner, first))
            .expect("OutOfMemoryError: unable to create native thread");
    }

    /// `execute(Runnable)`
    pub fn execute(&self, task: impl FnOnce() + Send + 'static) {
        let job: Job = Box::new(move || {
            if let Err(e) = catch_unwind(AssertUnwindSafe(task)) {
                uncaught(e);
            }
        });
        self.dispatch(job);
    }

    fn dispatch(&self, job: Job) {
        let mut st = self.inner.state.lock().unwrap();
        if st.shutdown {
            panic!("RejectedExecutionException: Task rejected from a terminated executor");
        }
        if st.workers < self.inner.core {
            self.spawn_worker(job, &mut st);
            return;
        }
        match self.inner.queue_kind {
            QueueKind::Unbounded => {
                st.queue.push_back(job);
                self.inner.work.notify_one();
            }
            QueueKind::Synchronous => {
                if st.idle > st.queue.len() {
                    st.queue.push_back(job);
                    self.inner.work.notify_one();
                } else if st.workers < self.inner.max {
                    self.spawn_worker(job, &mut st);
                } else {
                    panic!("RejectedExecutionException: Task rejected");
                }
            }
        }
    }

    /// `submit(Callable<T>)` / `submit(Runnable)`: the future completes with the task's result or its panic.
    pub fn submit<T: Send + 'static>(&self, task: impl FnOnce() -> T + Send + 'static) -> Future<T> {
        let future = Future::new();
        let f = future.clone();
        self.dispatch(Box::new(move || {
            let r = catch_unwind(AssertUnwindSafe(task)).map_err(|e| Throwable::from_panic(&*e));
            f.complete(r);
        }));
        future
    }

    /// `shutdown()`: previously submitted tasks still run, new ones are rejected.
    pub fn shutdown(&self) {
        let mut st = self.inner.state.lock().unwrap();
        st.shutdown = true;
        self.inner.work.notify_all();
        if st.workers == 0 {
            self.inner.terminated.notify_all();
        }
    }

    pub fn is_shutdown(&self) -> bool {
        self.inner.state.lock().unwrap().shutdown
    }

    /// `isTerminated()`
    pub fn is_terminated(&self) -> bool {
        let st = self.inner.state.lock().unwrap();
        st.shutdown && st.workers == 0
    }

    /// `awaitTermination(timeout)`: whether the executor terminated before the timeout.
    pub fn await_termination(&self, timeout: Duration) -> bool {
        let deadline = Instant::now().checked_add(timeout);
        let mut st = self.inner.state.lock().unwrap();
        while !(st.shutdown && st.workers == 0) {
            match deadline {
                None => st = self.inner.terminated.wait(st).unwrap(),
                Some(d) => {
                    let now = Instant::now();
                    if now >= d {
                        return false;
                    }
                    st = self.inner.terminated.wait_timeout(st, d - now).unwrap().0;
                }
            }
        }
        true
    }

    /// Number of live worker threads (`getPoolSize()`).
    pub fn get_pool_size(&self) -> i32 {
        self.inner.state.lock().unwrap().workers as i32
    }
}

fn uncaught(e: Box<dyn Any + Send>) {
    let th = Throwable::from_panic(&*e);
    crate::util::log::Log::err_throwable(&th);
}

fn worker_loop(inner: Arc<PoolInner>, first: Job) {
    first();
    loop {
        let job = {
            let mut st = inner.state.lock().unwrap();
            loop {
                if let Some(j) = st.queue.pop_front() {
                    break Some(j);
                }
                if st.shutdown {
                    break None;
                }
                let timed = inner.allow_core_timeout || st.workers > inner.core;
                st.idle += 1;
                if timed {
                    let (g, res) = inner.work.wait_timeout(st, inner.keep_alive).unwrap();
                    st = g;
                    st.idle -= 1;
                    if res.timed_out() && st.queue.is_empty() {
                        break None;
                    }
                } else {
                    st = inner.work.wait(st).unwrap();
                    st.idle -= 1;
                }
            }
        };
        match job {
            Some(j) => j(),
            None => break,
        }
    }
    let mut st = inner.state.lock().unwrap();
    st.workers -= 1;
    if st.workers == 0 {
        inner.terminated.notify_all();
    }
}

struct FutureState<T> {
    result: Option<Result<T, Throwable>>,
    taken: bool,
}

/// `java.util.concurrent.Future<T>`. Cloning shares the result slot.
pub struct Future<T> {
    inner: Arc<(Mutex<FutureState<T>>, Condvar)>,
}

impl<T> Clone for Future<T> {
    fn clone(&self) -> Self {
        Future { inner: self.inner.clone() }
    }
}

impl<T> Future<T> {
    fn new() -> Self {
        Future { inner: Arc::new((Mutex::new(FutureState { result: None, taken: false }), Condvar::new())) }
    }

    /// A future that is already complete (`CompletableFuture.completedFuture`).
    pub fn completed(value: T) -> Self {
        let f = Self::new();
        f.complete(Ok(value));
        f
    }

    fn complete(&self, r: Result<T, Throwable>) {
        let (m, c) = &*self.inner;
        m.lock().unwrap().result = Some(r);
        c.notify_all();
    }

    /// `isDone()`
    pub fn is_done(&self) -> bool {
        let st = self.inner.0.lock().unwrap();
        st.result.is_some() || st.taken
    }

    fn wait(&self) -> std::sync::MutexGuard<'_, FutureState<T>> {
        let (m, c) = &*self.inner;
        let mut st = m.lock().unwrap();
        while st.result.is_none() && !st.taken {
            st = c.wait(st).unwrap();
        }
        st
    }

    /// `get()` for a value that can be copied out (every caller sees the result).
    /// `Err` is the `ExecutionException` cause.
    pub fn get(&self) -> Result<T, Throwable>
    where
        T: Clone,
    {
        let st = self.wait();
        match &st.result {
            Some(r) => r.clone(),
            None => panic!("IllegalStateException: future result already taken"),
        }
    }

    /// `get()`, moving the result out (a single consumer).
    pub fn take(&self) -> Result<T, Throwable> {
        let mut st = self.wait();
        st.taken = true;
        st.result.take().unwrap_or_else(|| panic!("IllegalStateException: future result already taken"))
    }

    /// Waits for completion without reading the value; `Err` if the task failed.
    pub fn join(&self) -> Result<(), Throwable> {
        let st = self.wait();
        match &st.result {
            Some(Err(e)) => Err(e.clone()),
            _ => Ok(()),
        }
    }
}

/// `java.lang.ThreadLocal<T>` with an initial value supplier (`ThreadLocal.withInitial`).
/// Each thread gets its own value, created on first access by that thread. Values of finished threads are kept until the
/// `ThreadLocal` itself is dropped.
pub struct ThreadLocal<T> {
    init: Box<dyn Fn() -> T + Send + Sync>,
    values: Mutex<HashMap<ThreadId, Box<UnsafeCell<T>>>>,
}

// SAFETY: each value is only ever accessed by the thread whose id keys it (see `with`); values move between threads only
// when the whole ThreadLocal is dropped, which requires `T: Send`.
unsafe impl<T: Send> Sync for ThreadLocal<T> {}
unsafe impl<T: Send> Send for ThreadLocal<T> {}

impl<T> ThreadLocal<T> {
    pub fn new(init: impl Fn() -> T + Send + Sync + 'static) -> Self {
        ThreadLocal { init: Box::new(init), values: Mutex::new(HashMap::new()) }
    }

    /// `get()`: runs `f` with this thread's value. `f` must not re-enter the same `ThreadLocal`'s `with` mutably aliasing
    /// (a nested `with` on the same thread panics).
    pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let id = std::thread::current().id();
        let ptr: *mut T = {
            let map = self.values.lock().unwrap();
            match map.get(&id) {
                Some(b) => b.get(),
                None => {
                    drop(map);
                    let v = (self.init)();
                    let mut map = self.values.lock().unwrap();
                    map.entry(id).or_insert_with(|| Box::new(UnsafeCell::new(v))).get()
                }
            }
        };
        thread_local! {
            static ACTIVE: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
        }
        let key = ptr as usize;
        ACTIVE.with(|a| {
            let mut a = a.borrow_mut();
            if a.contains(&key) {
                panic!("IllegalStateException: re-entrant ThreadLocal access");
            }
            a.push(key);
        });
        struct Guard(usize);
        impl Drop for Guard {
            fn drop(&mut self) {
                let k = self.0;
                ACTIVE.with(|a| a.borrow_mut().retain(|x| *x != k));
            }
        }
        let _g = Guard(key);
        // SAFETY: the box is never removed while `self` lives, only this thread accesses it, and re-entrance is rejected.
        f(unsafe { &mut *ptr })
    }

    /// `set(T)`
    pub fn set(&self, value: T) {
        self.with(|v| *v = value);
    }
}

/// A started thread (`java.lang.Thread`).
pub struct Thread {
    pub handle: JoinHandle<()>,
}

impl Thread {
    pub fn get_name(&self) -> Option<&str> {
        self.handle.thread().name()
    }

    /// `join()`
    pub fn join(self) {
        let _ = self.handle.join();
    }

    pub fn is_alive(&self) -> bool {
        !self.handle.is_finished()
    }
}

static THREAD_NUMBER: AtomicUsize = AtomicUsize::new(0);

/// `new Thread(r, name)` + `setUncaughtExceptionHandler(Log.err)` + `start()`. Unnamed threads are called `Thread-N`.
pub fn start_thread(name: Option<&str>, runnable: impl FnOnce() + Send + 'static) -> Thread {
    let name = match name {
        Some(n) => n.to_string(),
        None => format!("Thread-{}", THREAD_NUMBER.fetch_add(1, Ordering::Relaxed)),
    };
    let handle = std::thread::Builder::new()
        .name(name)
        .spawn(move || {
            if let Err(e) = catch_unwind(AssertUnwindSafe(runnable)) {
                uncaught(e);
            }
        })
        .expect("OutOfMemoryError: unable to create native thread");
    Thread { handle }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pools() {
        let e = ExecutorService::fixed(2, Some("t"));
        let fs: Vec<Future<i32>> = (0..10).map(|i| e.submit(move || i * 2)).collect();
        let sum: i32 = fs.iter().map(|f| f.get().unwrap()).sum();
        assert_eq!(sum, 90);
        assert!(e.get_pool_size() <= 2);
        let bad = e.submit(|| -> i32 { panic!("ArcRuntimeException: boom") });
        let err = bad.get().unwrap_err();
        assert_eq!(err.class_name, "arc.util.ArcRuntimeException");
        e.shutdown();
        assert!(e.await_termination(Duration::from_secs(5)));

        let u = ExecutorService::new(0, i32::MAX, Duration::from_millis(50), QueueKind::Synchronous, None);
        let f = u.submit(|| std::thread::current().name().map(str::to_string));
        assert!(f.get().unwrap().unwrap().starts_with("pool-"));
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(u.get_pool_size(), 0);

        let tl = Arc::new(ThreadLocal::new(|| 5));
        tl.with(|v| *v += 1);
        let t2 = tl.clone();
        let h = start_thread(None, move || t2.with(|v| assert_eq!(*v, 5)));
        h.join();
        assert_eq!(tl.with(|v| *v), 6);
    }
}

/// A `float` field written and read from several threads (Java `volatile float` / unsynchronized shared field).
#[derive(Debug, Default)]
pub struct AtomicF32(std::sync::atomic::AtomicU32);

impl AtomicF32 {
    pub const fn new(value: f32) -> Self {
        AtomicF32(std::sync::atomic::AtomicU32::new(value.to_bits()))
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(std::sync::atomic::Ordering::Relaxed))
    }

    pub fn set(&self, value: f32) {
        self.0.store(value.to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
}
