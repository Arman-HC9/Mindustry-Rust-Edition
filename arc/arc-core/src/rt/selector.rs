//! `java.nio.channels.Selector` for non-blocking std sockets, over `polling` in **level-triggered** mode (NIO `select`
//! reports a channel as long as it is ready, unlike edge-triggered pollers).
//!
//! A registered channel is identified by a key chosen by the caller ([`Selector::new_key`]); its interest set is
//! changed with [`Selector::set_interest`] (`SelectionKey.interestOps`). Closing a channel requires deregistering it
//! first (NIO cancels the key when the channel closes). `wakeup()` makes a blocked `select` return 0.

use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

pub use polling::{AsRawSource, AsSource, Events};
use polling::{Event, PollMode, Poller};

/// `SelectionKey.OP_READ`
pub const OP_READ: i32 = 1;
/// `SelectionKey.OP_WRITE`
pub const OP_WRITE: i32 = 4;
/// `SelectionKey.OP_ACCEPT`
pub const OP_ACCEPT: i32 = 16;

pub struct Selector {
    poller: Poller,
    next_key: AtomicUsize,
}

fn event(key: usize, ops: i32) -> Event {
    let read = ops & (OP_READ | OP_ACCEPT) != 0;
    let write = ops & OP_WRITE != 0;
    match (read, write) {
        (true, true) => Event::all(key),
        (true, false) => Event::readable(key),
        (false, true) => Event::writable(key),
        (false, false) => Event::none(key),
    }
}

impl Selector {
    /// `Selector.open()`
    pub fn open() -> io::Result<Selector> {
        Ok(Selector { poller: Poller::new()?, next_key: AtomicUsize::new(1) })
    }

    /// A fresh key for a channel to register.
    pub fn new_key(&self) -> usize {
        self.next_key.fetch_add(1, Ordering::Relaxed)
    }

    /// `channel.register(selector, ops)`
    pub fn register(&self, source: impl AsRawSource, key: usize, ops: i32) -> io::Result<()> {
        // SAFETY: callers deregister a source before closing it (see `deregister`).
        unsafe { self.poller.add_with_mode(source, event(key, ops), PollMode::Level) }
    }

    /// `selectionKey.interestOps(ops)`
    pub fn set_interest(&self, source: impl AsSource, key: usize, ops: i32) -> io::Result<()> {
        self.poller.modify_with_mode(source, event(key, ops), PollMode::Level)
    }

    /// Cancels the key of a channel (before closing it).
    pub fn deregister(&self, source: impl AsSource) -> io::Result<()> {
        self.poller.delete(source)
    }

    /// `select(timeout)` (`None`: `selectNow()`; the events are the selected keys).
    pub fn select(&self, events: &mut Events, timeout_millis: Option<i64>) -> io::Result<usize> {
        events.clear();
        let timeout = match timeout_millis {
            Some(ms) => Some(Duration::from_millis(ms.max(0) as u64)),
            None => Some(Duration::ZERO),
        };
        self.poller.wait(events, timeout)
    }

    /// `wakeup()`
    pub fn wakeup(&self) {
        let _ = self.poller.notify();
    }
}

/// `SelectionKey.readyOps()` of a selected event.
pub fn ready_ops(e: &polling::Event, accept: bool) -> i32 {
    let mut ops = 0;
    if e.readable {
        ops |= if accept { OP_ACCEPT } else { OP_READ };
    }
    if e.writable {
        ops |= OP_WRITE;
    }
    ops
}

/// The key of a selected event.
pub fn key_of(e: &polling::Event) -> usize {
    e.key
}
