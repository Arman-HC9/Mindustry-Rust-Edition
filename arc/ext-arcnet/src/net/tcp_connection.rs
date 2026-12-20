// port of: Arc-160.8/extensions/arcnet/src/arc/net/TcpConnection.java

//! The TCP side of a connection: length-prefixed objects over a non-blocking socket, with a write buffer flushed when
//! the socket is writable.
//!
//! Port notes: the read state belongs to the update thread, the write state is the Java `writeLock`. The socket is an
//! `Arc<TcpStream>` (`null` once closed). Closing deregisters the socket from the selector (NIO cancels the key).

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use arc_core::rt::java::current_time_millis;
use arc_core::rt::nio::ByteBuffer;
use arc_core::rt::selector::{Selector, OP_READ, OP_WRITE};

use super::arc_net_exception::{socket_exception, ArcNetException, NetError};
use super::net_serializer::{NetObject, NetSerializer};

/// `SocketChannel.read(buffer)`: bytes read into `[position, limit)`, 0 if none are available, -1 at end of stream.
pub(crate) fn channel_read(stream: &TcpStream, buffer: &mut ByteBuffer) -> io::Result<i32> {
    let (pos, lim) = (buffer.position() as usize, buffer.limit() as usize);
    if pos == lim {
        return Ok(0);
    }
    let slice = &mut buffer.as_mut_slice()[pos..lim];
    match (&*stream).read(slice) {
        Ok(0) => Ok(-1),
        Ok(n) => {
            buffer.set_position((pos + n) as i32);
            Ok(n as i32)
        }
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(0),
        Err(e) if e.kind() == io::ErrorKind::Interrupted => Ok(0),
        Err(e) => Err(e),
    }
}

/// `SocketChannel.write(buffer)`: bytes written from `[position, limit)` (0 if the socket is full).
pub(crate) fn channel_write(stream: &TcpStream, buffer: &mut ByteBuffer) -> io::Result<i32> {
    let (pos, lim) = (buffer.position() as usize, buffer.limit() as usize);
    match (&*stream).write(&buffer.as_slice()[pos..lim]) {
        Ok(n) => {
            buffer.set_position((pos + n) as i32);
            Ok(n as i32)
        }
        Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::Interrupted => Ok(0),
        Err(e) => Err(e),
    }
}

/// A type name for error messages (`object.getClass().getName()`).
pub(crate) fn type_name_of(_object: &dyn std::any::Any) -> &'static str {
    "java.lang.Object"
}

pub fn panic_message(e: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "java.lang.Throwable".into()
    }
}

struct ReadState {
    read_buffer: ByteBuffer,
    current_object_length: i32,
}

struct Key {
    selector: Arc<Selector>,
    key: usize,
}

pub struct TcpConnection {
    pub(crate) socket_channel: RwLock<Option<Arc<TcpStream>>>,
    pub keep_alive_millis: AtomicI32,
    pub timeout_millis: AtomicI32,
    idle_threshold: AtomicU32,
    pub(crate) serialization: Arc<dyn NetSerializer>,
    read: Mutex<ReadState>,
    /// `writeBuffer` (its lock is Java's `writeLock`)
    pub(crate) write_buffer: Mutex<ByteBuffer>,
    read_capacity: i32,
    selection_key: Mutex<Option<Key>>,
    last_write_time: AtomicI64,
    last_read_time: AtomicI64,
}

impl TcpConnection {
    pub fn new(serialization: Arc<dyn NetSerializer>, write_buffer_size: i32, object_buffer_size: i32) -> Self {
        let mut read_buffer = ByteBuffer::allocate(object_buffer_size);
        read_buffer.flip();
        TcpConnection {
            socket_channel: RwLock::new(None),
            keep_alive_millis: AtomicI32::new(8000),
            timeout_millis: AtomicI32::new(12000),
            idle_threshold: AtomicU32::new(0.1f32.to_bits()),
            serialization,
            read: Mutex::new(ReadState { read_buffer, current_object_length: 0 }),
            write_buffer: Mutex::new(ByteBuffer::allocate(write_buffer_size)),
            read_capacity: object_buffer_size,
            selection_key: Mutex::new(None),
            last_write_time: AtomicI64::new(0),
            last_read_time: AtomicI64::new(0),
        }
    }

    pub fn idle_threshold(&self) -> f32 {
        f32::from_bits(self.idle_threshold.load(Ordering::Relaxed))
    }

    pub fn set_idle_threshold(&self, v: f32) {
        self.idle_threshold.store(v.to_bits(), Ordering::Relaxed);
    }

    /// The capacity of the read buffer (`readBuffer.capacity()`).
    pub fn read_buffer_capacity(&self) -> i32 {
        self.read_capacity
    }

    fn socket(&self) -> Option<Arc<TcpStream>> {
        self.socket_channel.read().unwrap().clone()
    }

    fn reset_buffers(&self) {
        self.write_buffer.lock().unwrap().clear();
        let mut r = self.read.lock().unwrap();
        r.read_buffer.clear();
        r.read_buffer.flip();
        r.current_object_length = 0;
    }

    /// `accept(Selector selector, SocketChannel socketChannel)`: registers the accepted socket under `key`.
    pub fn accept(&self, selector: &Arc<Selector>, socket_channel: TcpStream, key: usize) -> io::Result<()> {
        self.reset_buffers();
        let result = (|| {
            socket_channel.set_nonblocking(true)?;
            socket_channel.set_nodelay(true)?;
            selector.register(&socket_channel, key, OP_READ)?;
            Ok(())
        })();
        let socket = Arc::new(socket_channel);
        *self.socket_channel.write().unwrap() = Some(socket);
        *self.selection_key.lock().unwrap() = Some(Key { selector: selector.clone(), key });
        match result {
            Ok(()) => {
                let now = current_time_millis();
                self.last_read_time.store(now, Ordering::Relaxed);
                self.last_write_time.store(now, Ordering::Relaxed);
                Ok(())
            }
            Err(ex) => {
                self.close();
                Err(ex)
            }
        }
    }

    /// `connect(Selector selector, SocketAddress remoteAddress, int timeout)`: connects in blocking mode for simplicity,
    /// then registers the socket under `key`.
    pub fn connect(&self, selector: &Arc<Selector>, remote_address: SocketAddr, timeout: i32, key: usize) -> io::Result<()> {
        self.close();
        self.reset_buffers();
        let result: io::Result<TcpStream> = (|| {
            let socket_channel = TcpStream::connect_timeout(&remote_address, Duration::from_millis(timeout.max(1) as u64))?;
            socket_channel.set_nodelay(true)?;
            socket_channel.set_nonblocking(true)?;
            selector.register(&socket_channel, key, OP_READ)?;
            Ok(socket_channel)
        })();
        match result {
            Ok(socket_channel) => {
                *self.socket_channel.write().unwrap() = Some(Arc::new(socket_channel));
                *self.selection_key.lock().unwrap() = Some(Key { selector: selector.clone(), key });
                let now = current_time_millis();
                self.last_read_time.store(now, Ordering::Relaxed);
                self.last_write_time.store(now, Ordering::Relaxed);
                Ok(())
            }
            Err(ex) => {
                self.close();
                Err(io::Error::new(ex.kind(), format!("Unable to connect to: {remote_address}: {ex}")))
            }
        }
    }

    pub fn read_object(&self) -> Result<Option<NetObject>, NetError> {
        let socket_channel = self.socket().ok_or_else(|| socket_exception("Connection is closed."))?;
        let mut guard = self.read.lock().unwrap();
        let state = &mut *guard;
        let read_buffer = &mut state.read_buffer;

        if state.current_object_length == 0 {
            // Read the length of the next object from the socket.
            let length_length = self.serialization.get_length_length();
            if read_buffer.remaining() < length_length {
                read_buffer.compact();
                let bytes_read = channel_read(&socket_channel, read_buffer)?;
                read_buffer.flip();
                if bytes_read == -1 {
                    return Err(socket_exception("Connection is closed.").into());
                }
                self.last_read_time.store(current_time_millis(), Ordering::Relaxed);

                if read_buffer.remaining() < length_length {
                    return Ok(None);
                }
            }
            state.current_object_length = self.serialization.read_length(read_buffer);

            if state.current_object_length <= 0 {
                return Err(ArcNetException::msg(format!("Invalid object length: {}", state.current_object_length)).into());
            }
            if state.current_object_length > read_buffer.capacity() {
                return Err(ArcNetException::msg(format!("Unable to read object larger than read buffer: {}", state.current_object_length)).into());
            }
        }

        let length = state.current_object_length;
        if read_buffer.remaining() < length {
            // Read the bytes for the next object from the socket.
            read_buffer.compact();
            let bytes_read = channel_read(&socket_channel, read_buffer)?;
            read_buffer.flip();
            if bytes_read == -1 {
                return Err(socket_exception("Connection is closed.").into());
            }
            self.last_read_time.store(current_time_millis(), Ordering::Relaxed);

            if read_buffer.remaining() < length {
                return Ok(None);
            }
        }
        state.current_object_length = 0;

        let start_position = read_buffer.position();
        let old_limit = read_buffer.limit();
        read_buffer.set_limit(start_position + length);
        let serialization = self.serialization.clone();
        let object = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| serialization.read(read_buffer))) {
            Ok(o) => o,
            Err(e) => return Err(ArcNetException::with_cause("Error during deserialization.", ArcNetException::msg(panic_message(&*e))).into()),
        };

        read_buffer.set_limit(old_limit);
        if read_buffer.position() - start_position != length {
            return Err(ArcNetException::msg(format!(
                "Incorrect number of bytes ({} remaining) used to deserialize object: {}",
                start_position + length - read_buffer.position(),
                if object.is_some() { "java.lang.Object" } else { "null" }
            ))
            .into());
        }

        Ok(object)
    }

    pub fn write_operation(&self) -> io::Result<()> {
        let mut write_buffer = self.write_buffer.lock().unwrap();
        if self.write_to_socket(&mut write_buffer)? {
            // Write successful, clear OP_WRITE.
            self.set_interest(OP_READ);
        }
        self.last_write_time.store(current_time_millis(), Ordering::Relaxed);
        Ok(())
    }

    fn set_interest(&self, ops: i32) {
        let key = self.selection_key.lock().unwrap();
        if let (Some(k), Some(s)) = (key.as_ref(), self.socket()) {
            let _ = k.selector.set_interest(&*s, k.key, ops);
        }
    }

    fn wakeup(&self) {
        if let Some(k) = self.selection_key.lock().unwrap().as_ref() {
            k.selector.wakeup();
        }
    }

    fn write_to_socket(&self, buffer: &mut ByteBuffer) -> io::Result<bool> {
        let socket_channel = self.socket().ok_or_else(|| socket_exception("Connection is closed."))?;

        buffer.flip();
        while buffer.has_remaining() {
            if channel_write(&socket_channel, buffer)? == 0 {
                break;
            }
        }
        buffer.compact();

        Ok(buffer.position() == 0)
    }

    /// This method is thread safe.
    pub fn send(&self, object: &(dyn std::any::Any + Send + Sync)) -> Result<i32, NetError> {
        if self.socket().is_none() {
            return Err(socket_exception("Connection is closed.").into());
        }
        let mut write_buffer = self.write_buffer.lock().unwrap();
        // Leave room for length.
        let start = write_buffer.position();
        let length_length = self.serialization.get_length_length();
        let serialization = self.serialization.clone();
        let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let p = write_buffer.position();
            write_buffer.set_position(p + length_length);
            // Write data.
            serialization.write(&mut write_buffer, object);
        }));
        if let Err(e) = written {
            return Err(ArcNetException::with_cause(format!("Error serializing object of type: {}", type_name_of(object)), ArcNetException::msg(panic_message(&*e))).into());
        }
        let end = write_buffer.position();

        // Write data length.
        write_buffer.set_position(start);
        self.serialization.write_length(&mut write_buffer, end - length_length - start);
        write_buffer.set_position(end);

        // Write to socket if no data was queued.
        if start == 0 && !self.write_to_socket(&mut write_buffer)? {
            // A partial write, set OP_WRITE to be notified when more writing can occur.
            self.set_interest(OP_READ | OP_WRITE);
        } else {
            // Full write, wake up selector so idle event will be fired.
            self.wakeup();
        }

        self.last_write_time.store(current_time_millis(), Ordering::Relaxed);
        Ok(end - start)
    }

    pub fn send_buffer(&self, buffer: &mut ByteBuffer) -> Result<i32, NetError> {
        if self.socket().is_none() {
            return Err(socket_exception("Connection is closed.").into());
        }
        let mut write_buffer = self.write_buffer.lock().unwrap();
        buffer.rewind();
        let length = buffer.remaining();
        let start = write_buffer.position();

        if length > write_buffer.remaining() {
            return Err(ArcNetException::msg(format!("Bulk buffer too large for write buffer: {length} > {}", write_buffer.remaining())).into());
        }

        write_buffer.put_buffer(buffer);
        let end = write_buffer.position();

        // Write to socket if no data was queued.
        if start == 0 && !self.write_to_socket(&mut write_buffer)? {
            // A partial write, set OP_WRITE to be notified when more writing can occur.
            self.set_interest(OP_READ | OP_WRITE);
        } else {
            // Full write, wake up selector so idle event will be fired.
            self.wakeup();
        }

        self.last_write_time.store(current_time_millis(), Ordering::Relaxed);
        Ok(end - start)
    }

    pub fn close(&self) {
        let socket = self.socket_channel.write().unwrap().take();
        if let Some(socket) = socket {
            let key = self.selection_key.lock().unwrap();
            if let Some(k) = key.as_ref() {
                let _ = k.selector.deregister(&*socket);
            }
            let _ = socket.shutdown(std::net::Shutdown::Both);
            drop(socket);
            if let Some(k) = key.as_ref() {
                k.selector.wakeup();
            }
        }
    }

    pub fn needs_keep_alive(&self, time: i64) -> bool {
        let keep = self.keep_alive_millis.load(Ordering::Relaxed);
        self.socket().is_some() && keep > 0 && time - self.last_write_time.load(Ordering::Relaxed) > keep as i64
    }

    pub fn is_timed_out(&self, time: i64) -> bool {
        let timeout = self.timeout_millis.load(Ordering::Relaxed);
        self.socket().is_some() && timeout > 0 && time - self.last_read_time.load(Ordering::Relaxed) > timeout as i64
    }

    /// The selection key of the socket.
    pub(crate) fn key(&self) -> Option<usize> {
        self.selection_key.lock().unwrap().as_ref().map(|k| k.key)
    }

    /// `socketChannel.socket().getRemoteSocketAddress()`
    pub fn remote_address(&self) -> Option<SocketAddr> {
        self.socket().and_then(|s| s.peer_addr().ok())
    }
}
