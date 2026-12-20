// port of: Mindustry-160.8/core/src/mindustry/net/Streamable.java

//! Port notes: `Streamable` is the data part of the stream packets (WorldStream, AssetStream...): they embed it and
//! expose it through [`Packet::as_streamable`]. `IncrementalStream` (an `InputStream` read by a loader thread while
//! the main thread adds chunks) is shared as `Arc<IncrementalStream>` and implements `std::io::Read`; the Java
//! `LinkedBlockingQueue` is a `Mutex<VecDeque>` with a `Condvar`, the closed signal an `Option::None` entry.

use std::collections::VecDeque;
use std::io::{Cursor, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::net::net::Net;
use crate::net::packet::{Packet, PRIORITY_HIGH};
use crate::net::packets::StreamBegin;

/// `Streamable`
#[derive(Default)]
pub struct Streamable {
    /// `stream` (transient)
    pub stream: Option<Cursor<Vec<u8>>>,
}

impl Streamable {
    /// `getPriority()`
    pub fn get_priority() -> i32 {
        PRIORITY_HIGH
    }

    /// `allow(boolean server)`
    pub fn allow(server: bool) -> bool {
        !server
    }

    /// `available()` of the stream
    pub fn available(&self) -> usize {
        self.stream.as_ref().map_or(0, |s| s.get_ref().len().saturating_sub(s.position() as usize))
    }
}

/// Implements the `Packet` methods of a stream packet embedding [`Streamable`] in `$field`; `$incremental` is the
/// value of `incremental()`.
#[macro_export]
macro_rules! streamable_packet {
    ($ty:ident, $field:ident, $incremental:expr) => {
        impl $crate::net::packet::Packet for $ty {
            fn get_priority(&self) -> i32 {
                $crate::net::streamable::Streamable::get_priority()
            }

            fn allow(&self, server: bool) -> bool {
                $crate::net::streamable::Streamable::allow(server)
            }

            fn stream_incremental(&self) -> Option<bool> {
                Some($incremental)
            }

            fn as_streamable(&mut self) -> Option<&mut $crate::net::streamable::Streamable> {
                Some(&mut self.$field)
            }

            $crate::packet_any!();
        }

        impl $ty {
            /// If true, this stream is handled as soon as it is received, instead of all at once.
            /// `incremental()`
            pub fn incremental(&self) -> bool {
                $incremental
            }
        }
    };
}

/// `StreamBuilder`
pub struct StreamBuilder {
    pub id: i32,
    pub type_: i8,
    pub total: i32,
    pub stream: Vec<u8>,
    pub incremental: bool,
    pub incremental_stream: Option<Arc<IncrementalStream>>,
    pub received: i32,
}

impl StreamBuilder {
    /// `StreamBuilder(StreamBegin begin, boolean incremental)`
    pub fn new(begin: &StreamBegin, incremental: bool) -> StreamBuilder {
        StreamBuilder {
            id: begin.id,
            type_: begin.type_,
            total: begin.total,
            stream: Vec::new(),
            incremental,
            incremental_stream: if incremental { Some(Arc::new(IncrementalStream::new())) } else { None },
            received: 0,
        }
    }

    /// `progress()`
    pub fn progress(&self) -> f32 {
        self.received as f32 / self.total as f32
    }

    /// `add(byte[] bytes)`
    pub fn add(&mut self, bytes: &[u8]) {
        self.received += bytes.len() as i32;
        if let Some(s) = &self.incremental_stream {
            s.add(bytes.to_vec());
        } else {
            self.stream.extend_from_slice(bytes);
        }
    }

    /// `build()`: the stream packet of this builder's type, holding the received bytes.
    pub fn build(&self) -> Box<dyn Packet> {
        let mut s = Net::new_packet(self.type_);
        s.as_streamable().unwrap_or_else(|| panic!("ClassCastException: packet {} is not a Streamable", self.type_)).stream = Some(Cursor::new(self.stream.clone()));
        s
    }

    /// `isDone()`
    pub fn is_done(&self) -> bool {
        self.received >= self.total
    }

    /// `close()`
    pub fn close(&self) {
        if let Some(s) = &self.incremental_stream {
            s.close();
        }
    }
}

/// Stream that has one thread write to an internal buffer, and another thread read from it.
pub struct IncrementalStream {
    /// `None` = `closedSignal`
    queue: Mutex<VecDeque<Option<Vec<u8>>>>,
    cond: Condvar,
    is_closed: AtomicBool,
    is_finished: AtomicBool,
    current: Mutex<(Option<Vec<u8>>, usize)>,
}

impl Default for IncrementalStream {
    fn default() -> Self {
        Self::new()
    }
}

impl IncrementalStream {
    pub fn new() -> IncrementalStream {
        IncrementalStream {
            queue: Mutex::new(VecDeque::new()),
            cond: Condvar::new(),
            is_closed: AtomicBool::new(false),
            is_finished: AtomicBool::new(false),
            current: Mutex::new((None, 0)),
        }
    }

    fn push(&self, v: Option<Vec<u8>>) {
        self.queue.lock().unwrap().push_back(v);
        self.cond.notify_all();
    }

    fn take(&self) -> Option<Vec<u8>> {
        let mut q = self.queue.lock().unwrap();
        loop {
            if let Some(v) = q.pop_front() {
                return v;
            }
            q = self.cond.wait(q).unwrap();
        }
    }

    /// `add(byte[] bytes)`
    pub fn add(&self, bytes: Vec<u8>) {
        if self.is_closed.load(Ordering::SeqCst) || self.is_finished.load(Ordering::SeqCst) || bytes.is_empty() {
            return;
        }
        self.push(Some(bytes));
    }

    /// `read(byte[] b, int off, int len)`: `Ok(-1)` at the end of a finished stream; `Err` (ClosedChannelException)
    /// after `close()`.
    pub fn read_into(&self, b: &mut [u8]) -> std::io::Result<i32> {
        if b.is_empty() {
            return Ok(0);
        }

        // after a close(), no reads are allowed
        if self.is_closed.load(Ordering::SeqCst) {
            return Err(std::io::Error::other("ClosedChannelException"));
        }

        let mut cur = self.current.lock().unwrap();
        if cur.0.as_ref().is_none_or(|c| cur.1 >= c.len()) {
            match self.take() {
                Some(buf) => {
                    *cur = (Some(buf), 0);
                }
                None => {
                    // when this stream gets closed, the buffer will only contain the 'signal' bytes; in that case, return EOF
                    self.push(None);
                    // if the queue was finished, and you were trying to read something, you should get a EOF instead (invalid state)
                    if self.is_finished.load(Ordering::SeqCst) {
                        return Ok(-1);
                    }
                    return Err(std::io::Error::other("ClosedChannelException"));
                }
            }
        }

        let (buf, off) = (cur.0.as_ref().unwrap(), cur.1);
        let available = buf.len() - off;
        let bytes_to_copy = b.len().min(available);

        b[..bytes_to_copy].copy_from_slice(&buf[off..off + bytes_to_copy]);
        cur.1 += bytes_to_copy;

        Ok(bytes_to_copy as i32)
    }

    /// unlike close(), this allows the stream to finish reading whatever it's reading, but if it tries to read more,
    /// it will throw EOF
    /// `finish()`
    pub fn finish(&self) {
        self.is_finished.store(true, Ordering::SeqCst);
        self.push(None);
    }

    /// immediately stops all reading and makes subsequent reads throw a special ClosedChannelException
    /// `close()`
    pub fn close(&self) {
        self.is_closed.store(true, Ordering::SeqCst);
        let mut q = self.queue.lock().unwrap();
        q.clear();
        q.push_back(None);
        self.cond.notify_all();
    }
}

impl Read for &IncrementalStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.read_into(buf)?;
        Ok(if n < 0 { 0 } else { n as usize })
    }
}
