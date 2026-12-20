// port of: Arc-160.8/extensions/arcnet/src/arc/net/NetListener.java

//! Used to be notified about connection events.
//!
//! Port notes: listeners are shared (`Arc<dyn NetListener>`) and compared by identity. The `QueuedListener` family is
//! [`QueuedListener`] with a queueing strategy: [`ThreadedListener`] (one worker thread) and [`LagListener`] (delayed on a
//! scheduler thread).

use std::collections::{BinaryHeap, VecDeque};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::connection::Connection;
use super::dc_reason::DcReason;
use super::net_serializer::NetObject;

pub type NetListenerRef = Arc<dyn NetListener>;

pub trait NetListener: Send + Sync {
    /// Called when the remote end has been connected. This will be invoked before any objects are received by
    /// `received(Connection, Object)`. This will be invoked on the same thread as `Client#update(int)` and
    /// `Server#update(int)`. This method should not block for long periods as other network activity will not be
    /// processed until it returns.
    fn connected(&self, _connection: &Arc<Connection>) {}

    /// Called when the remote end is no longer connected. There is no guarantee as to what thread will invoke this
    /// method.
    fn disconnected(&self, _connection: &Arc<Connection>, _reason: DcReason) {}

    /// Called when an object has been received from the remote end of the connection. This will be invoked on the same
    /// thread as `Client#update(int)` and `Server#update(int)`. This method should not block for long periods as other
    /// network activity will not be processed until it returns.
    fn received(&self, _connection: &Arc<Connection>, _object: NetObject) {}

    /// Called when the connection is below the `Connection#setIdleThreshold(float) idle threshold`.
    fn idle(&self, _connection: &Arc<Connection>) {}
}

/// Identity of listeners (`listener == other`).
pub fn same_listener(a: &NetListenerRef, b: &NetListenerRef) -> bool {
    std::ptr::eq(Arc::as_ptr(a) as *const (), Arc::as_ptr(b) as *const ())
}

pub type Runnable = Box<dyn FnOnce() + Send>;

/// The queueing strategy of a `QueuedListener` (`abstract protected void queue(Runnable runnable)`).
pub trait Queue: Send + Sync {
    fn queue(&self, runnable: Runnable);
}

/// Wraps a listener and queues notifications as runnables. This allows the runnables to be processed on a different
/// thread, preventing the connection's update thread from being blocked.
pub struct QueuedListener<Q: Queue> {
    pub listener: NetListenerRef,
    pub queue: Q,
}

impl<Q: Queue> QueuedListener<Q> {
    pub fn new(listener: NetListenerRef, queue: Q) -> Self {
        QueuedListener { listener, queue }
    }
}

impl<Q: Queue> NetListener for QueuedListener<Q> {
    fn connected(&self, connection: &Arc<Connection>) {
        let (l, c) = (self.listener.clone(), connection.clone());
        self.queue.queue(Box::new(move || l.connected(&c)));
    }

    fn disconnected(&self, connection: &Arc<Connection>, reason: DcReason) {
        let (l, c) = (self.listener.clone(), connection.clone());
        self.queue.queue(Box::new(move || l.disconnected(&c, reason)));
    }

    fn received(&self, connection: &Arc<Connection>, object: NetObject) {
        let (l, c) = (self.listener.clone(), connection.clone());
        self.queue.queue(Box::new(move || l.received(&c, object)));
    }

    fn idle(&self, connection: &Arc<Connection>) {
        let (l, c) = (self.listener.clone(), connection.clone());
        self.queue.queue(Box::new(move || l.idle(&c)));
    }
}

/// A single-thread executor (`Executors.newFixedThreadPool(1)`).
pub struct ThreadPool {
    sender: Mutex<Sender<Runnable>>,
}

impl ThreadPool {
    pub fn new_single() -> Self {
        let (tx, rx) = channel::<Runnable>();
        std::thread::Builder::new()
            .name("pool-thread".into())
            .spawn(move || {
                while let Ok(r) = rx.recv() {
                    r();
                }
            })
            .expect("OutOfMemoryError: unable to create native thread");
        ThreadPool { sender: Mutex::new(tx) }
    }
}

impl Queue for ThreadPool {
    fn queue(&self, runnable: Runnable) {
        let _ = self.sender.lock().unwrap().send(runnable);
    }
}

/// Wraps a listener and processes notification events on a separate thread.
pub type ThreadedListener = QueuedListener<ThreadPool>;

impl ThreadedListener {
    /// Creates a single thread to process notification events.
    pub fn threaded(listener: NetListenerRef) -> Self {
        QueuedListener::new(listener, ThreadPool::new_single())
    }
}

struct Scheduled {
    at: Instant,
    seq: u64,
}

impl PartialEq for Scheduled {
    fn eq(&self, o: &Self) -> bool {
        self.at == o.at && self.seq == o.seq
    }
}
impl Eq for Scheduled {}
impl PartialOrd for Scheduled {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Scheduled {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.at.cmp(&self.at).then(o.seq.cmp(&self.seq))
    }
}

/// The lag queue: runnables are added first and, after a random delay, the last one is run (on one scheduler thread,
/// `Executors.newScheduledThreadPool(1)`).
pub struct Lag {
    lag_millis_min: i32,
    lag_millis_max: i32,
    runnables: Arc<Mutex<VecDeque<Runnable>>>,
    scheduler: Mutex<Sender<Duration>>,
}

impl Lag {
    fn new(lag_millis_min: i32, lag_millis_max: i32) -> Self {
        let runnables: Arc<Mutex<VecDeque<Runnable>>> = Arc::new(Mutex::new(VecDeque::new()));
        let (tx, rx) = channel::<Duration>();
        let rs = runnables.clone();
        std::thread::Builder::new()
            .name("pool-scheduler".into())
            .spawn(move || {
                let mut heap: BinaryHeap<Scheduled> = BinaryHeap::new();
                let mut seq = 0u64;
                loop {
                    let next = heap.peek().map(|s| s.at);
                    let msg = match next {
                        None => rx.recv().map_err(|_| ()),
                        Some(at) => match rx.recv_timeout(at.saturating_duration_since(Instant::now())) {
                            Ok(d) => Ok(d),
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                                heap.pop();
                                let r = rs.lock().unwrap().pop_back();
                                if let Some(r) = r {
                                    r();
                                }
                                continue;
                            }
                            Err(_) => Err(()),
                        },
                    };
                    match msg {
                        Ok(delay) => {
                            seq += 1;
                            heap.push(Scheduled { at: Instant::now() + delay, seq });
                        }
                        Err(()) => break,
                    }
                }
            })
            .expect("OutOfMemoryError: unable to create native thread");
        Lag { lag_millis_min, lag_millis_max, runnables, scheduler: Mutex::new(tx) }
    }
}

impl Queue for Lag {
    fn queue(&self, runnable: Runnable) {
        self.runnables.lock().unwrap().push_front(runnable);
        let lag = self.lag_millis_min + (rand_double() * (self.lag_millis_max - self.lag_millis_min) as f64) as i32;
        let _ = self.scheduler.lock().unwrap().send(Duration::from_millis(lag.max(0) as u64));
    }
}

/// `Math.random()`
fn rand_double() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0));
    (h.finish() >> 11) as f64 / (1u64 << 53) as f64
}

/// Delays the notification of the wrapped listener to simulate lag on incoming objects. Notification events are
/// processed on a separate thread after a delay. Note that only incoming objects are delayed. To delay outgoing objects,
/// use a LagListener at the other end of the connection.
pub type LagListener = QueuedListener<Lag>;

impl LagListener {
    pub fn lag(lag_millis_min: i32, lag_millis_max: i32, listener: NetListenerRef) -> Self {
        QueuedListener::new(listener, Lag::new(lag_millis_min, lag_millis_max))
    }
}
