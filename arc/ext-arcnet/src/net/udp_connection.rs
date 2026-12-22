// port of: Arc-160.8/extensions/arcnet/src/arc/net/UdpConnection.java

//! The UDP side of a connection (on the server, one instance shared by every connection).
//!
//! Port notes: a datagram socket bound to a wildcard address is dual-stack (`::`, like Java's channels); received
//! addresses are kept as received (they are used to reply). The read buffer belongs to the update thread.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use arc_core::rt::java::current_time_millis;
use arc_core::rt::nio::ByteBuffer;
use arc_core::rt::selector::{Selector, OP_READ};

use super::arc_net_exception::{socket_exception, ArcNetException, NetError};
use super::net_serializer::{NetObject, NetSerializer};
use super::tcp_connection::{panic_message, type_name_of};

/// A datagram socket bound to `local` (dual-stack for the IPv6 wildcard).
pub(crate) fn bind_udp(local: SocketAddr) -> io::Result<UdpSocket> {
    bind_datagram(local, false)
}

/// `new MulticastSocket(port)`: several programs can listen to the same port (`SO_REUSEADDR`).
pub(crate) fn bind_multicast(local: SocketAddr) -> io::Result<UdpSocket> {
    bind_datagram(local, true)
}

fn bind_datagram(local: SocketAddr, reuse: bool) -> io::Result<UdpSocket> {
    use socket2::{Domain, Protocol, Socket, Type};
    let domain = if local.is_ipv6() { Domain::IPV6 } else { Domain::IPV4 };
    let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
    if local.is_ipv6() {
        let _ = socket.set_only_v6(false);
    }
    if reuse {
        socket.set_reuse_address(true)?;
    }
    socket.bind(&local.into())?;
    Ok(socket.into())
}

/// `new InetSocketAddress(port)`: the wildcard address (IPv6 dual-stack when available).
pub fn wildcard(port: i32) -> SocketAddr {
    if UdpSocket::bind((Ipv6Addr::UNSPECIFIED, 0)).is_ok() {
        SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), port as u16)
    } else {
        SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port as u16)
    }
}

/// Java's `InetAddress` normalization: an IPv4-mapped IPv6 address is an IPv4 address.
pub fn normalize(addr: SocketAddr) -> SocketAddr {
    match addr {
        SocketAddr::V6(v6) => match v6.ip().to_ipv4_mapped() {
            Some(v4) => SocketAddr::new(IpAddr::V4(v4), v6.port()),
            None => addr,
        },
        _ => addr,
    }
}

struct Key {
    selector: Arc<Selector>,
}

pub struct UdpConnection {
    pub connected_address: RwLock<Option<SocketAddr>>,
    pub(crate) datagram_channel: RwLock<Option<Arc<UdpSocket>>>,
    pub keep_alive_millis: AtomicI32,
    pub(crate) read_buffer: Mutex<ByteBuffer>,
    write_buffer: Mutex<ByteBuffer>,
    serialization: Arc<dyn NetSerializer>,
    selection_key: Mutex<Option<Key>>,
    last_communication_time: AtomicI64,
}

impl UdpConnection {
    pub fn new(serialization: Arc<dyn NetSerializer>, buffer_size: i32) -> Self {
        UdpConnection {
            connected_address: RwLock::new(None),
            datagram_channel: RwLock::new(None),
            keep_alive_millis: AtomicI32::new(19000),
            read_buffer: Mutex::new(ByteBuffer::allocate(buffer_size)),
            write_buffer: Mutex::new(ByteBuffer::allocate_direct(buffer_size)),
            serialization,
            selection_key: Mutex::new(None),
            last_communication_time: AtomicI64::new(0),
        }
    }

    fn channel(&self) -> Option<Arc<UdpSocket>> {
        self.datagram_channel.read().unwrap().clone()
    }

    pub fn bind(&self, selector: &Arc<Selector>, local_port: SocketAddr, key: usize) -> io::Result<()> {
        self.close();
        self.read_buffer.lock().unwrap().clear();
        self.write_buffer.lock().unwrap().clear();
        let result = (|| {
            let socket = bind_udp(local_port)?;
            socket.set_nonblocking(true)?;
            selector.register(&socket, key, OP_READ)?;
            Ok(socket)
        })();
        match result {
            Ok(socket) => {
                *self.datagram_channel.write().unwrap() = Some(Arc::new(socket));
                *self.selection_key.lock().unwrap() = Some(Key { selector: selector.clone() });
                self.last_communication_time.store(current_time_millis(), Ordering::Relaxed);
                Ok(())
            }
            Err(ex) => {
                self.close();
                Err(ex)
            }
        }
    }

    pub fn connect(&self, selector: &Arc<Selector>, remote_address: SocketAddr, key: usize) -> io::Result<()> {
        self.close();
        self.read_buffer.lock().unwrap().clear();
        self.write_buffer.lock().unwrap().clear();
        let result: io::Result<UdpSocket> = (|| {
            let local = if remote_address.is_ipv6() { SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0) } else { SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0) };
            let socket = bind_udp(local)?;
            socket.connect(remote_address)?;
            socket.set_nonblocking(true)?;
            selector.register(&socket, key, OP_READ)?;
            Ok(socket)
        })();
        match result {
            Ok(socket) => {
                *self.datagram_channel.write().unwrap() = Some(Arc::new(socket));
                *self.selection_key.lock().unwrap() = Some(Key { selector: selector.clone() });
                self.last_communication_time.store(current_time_millis(), Ordering::Relaxed);
                *self.connected_address.write().unwrap() = Some(remote_address);
                Ok(())
            }
            Err(ex) => {
                self.close();
                Err(io::Error::new(ex.kind(), format!("Unable to connect to: {remote_address}: {ex}")))
            }
        }
    }

    /// Receives a datagram into the read buffer; returns the sender (null if nothing was available).
    pub fn read_from_address(&self) -> io::Result<Option<SocketAddr>> {
        let datagram_channel = self.channel().ok_or_else(|| socket_exception("Connection is closed."))?;
        self.last_communication_time.store(current_time_millis(), Ordering::Relaxed);
        let mut read_buffer = self.read_buffer.lock().unwrap();
        let (pos, lim) = (read_buffer.position() as usize, read_buffer.limit() as usize);
        let connected = *self.connected_address.read().unwrap();
        if connected.is_none() {
            let slice = &mut read_buffer.as_mut_slice()[pos..lim];
            return match datagram_channel.recv_from(slice) {
                Ok((n, from)) => {
                    read_buffer.set_position((pos + n) as i32);
                    Ok(Some(from))
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::Interrupted => Ok(None),
                Err(e) => Err(e),
            };
        }
        let slice = &mut read_buffer.as_mut_slice()[pos..lim];
        match datagram_channel.recv(slice) {
            Ok(n) => read_buffer.set_position((pos + n) as i32),
            Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::Interrupted => read_buffer.set_position(pos as i32),
            Err(e) => return Err(e),
        };
        Ok(connected)
    }

    pub fn read_object(&self) -> Result<Option<NetObject>, ArcNetException> {
        let mut read_buffer = self.read_buffer.lock().unwrap();
        read_buffer.flip();
        let serialization = self.serialization.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| serialization.read(&mut read_buffer)));
        let out = match result {
            Ok(object) => {
                if read_buffer.has_remaining() {
                    Err(ArcNetException::with_cause(
                        "Error during UDP deserialization.",
                        ArcNetException::msg(format!(
                            "Incorrect number of bytes ({} remaining) used to deserialize object: {}",
                            read_buffer.remaining(),
                            if object.is_some() { "java.lang.Object" } else { "null" }
                        )),
                    ))
                } else {
                    Ok(object)
                }
            }
            Err(e) => Err(ArcNetException::with_cause("Error during UDP deserialization.", ArcNetException::msg(panic_message(&*e)))),
        };
        read_buffer.clear();
        out
    }

    fn send_to(&self, channel: &UdpSocket, buffer: &mut ByteBuffer, address: SocketAddr) -> io::Result<()> {
        let (pos, lim) = (buffer.position() as usize, buffer.limit() as usize);
        let data = &buffer.as_slice()[pos..lim];
        let sent = if self.connected_address.read().unwrap().is_some() { channel.send(data) } else { channel.send_to(data, address) };
        match sent {
            Ok(n) => {
                buffer.set_position((pos + n) as i32);
                Ok(())
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// This method is thread safe.
    pub fn send(&self, object: &(dyn std::any::Any + Send + Sync), address: SocketAddr) -> Result<i32, NetError> {
        let datagram_channel = self.channel().ok_or_else(|| socket_exception("Connection is closed."))?;
        let mut write_buffer = self.write_buffer.lock().unwrap();
        let serialization = self.serialization.clone();
        let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| serialization.write(&mut write_buffer, object)));
        let result = match written {
            Err(e) => Err(ArcNetException::with_cause(format!("Error serializing object of type: {}", type_name_of(object)), ArcNetException::msg(panic_message(&*e))).into()),
            Ok(()) => {
                write_buffer.flip();
                let length = write_buffer.limit();
                match self.send_to(&datagram_channel, &mut write_buffer, address) {
                    Ok(()) => {
                        self.last_communication_time.store(current_time_millis(), Ordering::Relaxed);
                        let has_remaining = write_buffer.has_remaining();
                        Ok(if !has_remaining { length } else { -1 })
                    }
                    Err(e) => Err(NetError::Io(e)),
                }
            }
        };
        write_buffer.clear();
        result
    }

    pub fn send_buffer(&self, buffer: &mut ByteBuffer, address: SocketAddr) -> io::Result<i32> {
        let datagram_channel = self.channel().ok_or_else(|| socket_exception("Connection is closed."))?;
        buffer.rewind();
        let length = buffer.remaining();
        self.send_to(&datagram_channel, buffer, address)?;
        self.last_communication_time.store(current_time_millis(), Ordering::Relaxed);
        Ok(if !buffer.has_remaining() { length } else { -1 })
    }

    /// Sends raw bytes to an address (the server's discovery responses, `datagramChannel.send(buff, address)`).
    pub fn send_raw(&self, buffer: &mut ByteBuffer, address: SocketAddr) -> io::Result<()> {
        let datagram_channel = self.channel().ok_or_else(|| socket_exception("Connection is closed."))?;
        self.send_to(&datagram_channel, buffer, address)
    }

    pub fn close(&self) {
        *self.connected_address.write().unwrap() = None;
        let channel = self.datagram_channel.write().unwrap().take();
        if let Some(channel) = channel {
            let key = self.selection_key.lock().unwrap();
            if let Some(k) = key.as_ref() {
                let _ = k.selector.deregister(&*channel);
                k.selector.wakeup();
            }
        }
    }

    pub fn needs_keep_alive(&self, time: i64) -> bool {
        let keep = self.keep_alive_millis.load(Ordering::Relaxed);
        self.connected_address.read().unwrap().is_some() && keep > 0 && time - self.last_communication_time.load(Ordering::Relaxed) > keep as i64
    }
}
