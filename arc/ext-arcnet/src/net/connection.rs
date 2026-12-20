// port of: Arc-160.8/extensions/arcnet/src/arc/net/Connection.java

//! Represents a TCP and optionally a UDP connection between a `Client` and a `Server`. If either underlying connection is
//! closed or errors, both connections are closed.
//! @author Nathan Sweet <misc@n4te.com>
//!
//! Port notes: a connection is shared (`Arc<Connection>`) between its end point's update thread and the threads that
//! send; mutable fields are atomics or locks. The listener array is copy-on-write as in Java.

use std::any::Any;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};

use arc_core::rt::java::current_time_millis;
use arc_core::rt::nio::ByteBuffer;

use super::arc_net::ArcNet;
use super::arc_net_exception::{socket_exception, NetError};
use super::dc_reason::DcReason;
use super::end_point::EndPoint;
use super::framework_message::Ping;
use super::net_listener::{same_listener, NetListenerRef};
use super::net_serializer::{NetObject, NetSerializer};
use super::tcp_connection::TcpConnection;
use super::udp_connection::{normalize, UdpConnection};

pub struct Connection {
    me: Weak<Connection>,
    pub(crate) id: AtomicI32,
    name: Mutex<Option<String>>,
    pub(crate) end_point: Mutex<Option<Weak<dyn EndPoint>>>,
    pub(crate) tcp: TcpConnection,
    pub(crate) udp: RwLock<Option<Arc<UdpConnection>>>,
    pub(crate) udp_remote_address: RwLock<Option<SocketAddr>>,
    listeners: RwLock<Arc<Vec<NetListenerRef>>>,
    listener_lock: Mutex<()>,
    last_ping_id: AtomicI32,
    last_ping_send_time: AtomicI64,
    return_trip_time: AtomicI32,
    pub(crate) is_connected: AtomicBool,
    pub(crate) last_protocol_error: Mutex<Option<String>>,
    arbitrary_data: Mutex<Option<Arc<dyn Any + Send + Sync>>>,
}

impl Connection {
    /// `new Connection()` + `initialize(serialization, writeBufferSize, objectBufferSize)`
    pub fn new(serialization: Arc<dyn NetSerializer>, write_buffer_size: i32, object_buffer_size: i32) -> Arc<Connection> {
        Arc::new_cyclic(|me| Connection {
            me: me.clone(),
            id: AtomicI32::new(-1),
            name: Mutex::new(None),
            end_point: Mutex::new(None),
            tcp: TcpConnection::new(serialization, write_buffer_size, object_buffer_size),
            udp: RwLock::new(None),
            udp_remote_address: RwLock::new(None),
            listeners: RwLock::new(Arc::new(Vec::new())),
            listener_lock: Mutex::new(()),
            last_ping_id: AtomicI32::new(0),
            last_ping_send_time: AtomicI64::new(0),
            return_trip_time: AtomicI32::new(0),
            is_connected: AtomicBool::new(false),
            last_protocol_error: Mutex::new(None),
            arbitrary_data: Mutex::new(None),
        })
    }

    fn this(&self) -> Arc<Connection> {
        self.me.upgrade().expect("connection dropped")
    }

    /// Returns the server assigned ID. Will return -1 if this connection has never been connected or the last assigned ID
    /// if this connection has been disconnected.
    pub fn get_id(&self) -> i32 {
        self.id.load(Ordering::Relaxed)
    }

    /// Returns true if this connection is connected to the remote end. Note that a connection can become disconnected at
    /// any time.
    pub fn is_connected(&self) -> bool {
        self.is_connected.load(Ordering::SeqCst)
    }

    /// Returns the last protocol error that occured on the connection.
    pub fn get_last_protocol_error(&self) -> Option<String> {
        self.last_protocol_error.lock().unwrap().clone()
    }

    fn fail(&self, ex: NetError) -> i32 {
        self.close(DcReason::error);
        ArcNet::handle_error(&ex);
        0
    }

    /// Sends the object over the network using TCP.
    /// @return The number of bytes sent.
    pub fn send_tcp(&self, object: &(dyn Any + Send + Sync)) -> i32 {
        match self.tcp.send(object) {
            Ok(n) => n,
            Err(ex) => self.fail(ex),
        }
    }

    pub fn send_tcp_buffer(&self, buffer: &mut ByteBuffer) -> i32 {
        match self.tcp.send_buffer(buffer) {
            Ok(n) => n,
            Err(ex) => self.fail(ex),
        }
    }

    fn udp_target(&self) -> Result<(Arc<UdpConnection>, SocketAddr), NetError> {
        let udp = self.udp.read().unwrap().clone();
        let mut address = *self.udp_remote_address.read().unwrap();
        if address.is_none() {
            if let Some(u) = &udp {
                address = *u.connected_address.read().unwrap();
            }
        }
        if address.is_none() && self.is_connected() {
            panic!("IllegalStateException: Connection is not connected via UDP.");
        }
        match (udp, address) {
            (Some(u), Some(a)) => Ok((u, a)),
            _ => Err(socket_exception("Connection is closed.").into()),
        }
    }

    /// Sends the object over the network using UDP.
    /// @return The number of bytes sent.
    /// @throws IllegalStateException if this connection was not opened with both TCP and UDP.
    pub fn send_udp(&self, object: &(dyn Any + Send + Sync)) -> i32 {
        let result = self.udp_target().and_then(|(udp, address)| udp.send(object, address));
        match result {
            Ok(n) => n,
            Err(ex) => self.fail(ex),
        }
    }

    pub fn send_udp_buffer(&self, buffer: &mut ByteBuffer) -> i32 {
        let result = self.udp_target().and_then(|(udp, address)| udp.send_buffer(buffer, address).map_err(NetError::Io));
        match result {
            Ok(n) => n,
            Err(ex) => self.fail(ex),
        }
    }

    pub fn close(&self, reason: DcReason) {
        let was_connected = self.is_connected.swap(false, Ordering::SeqCst);
        self.tcp.close();
        let udp = self.udp.read().unwrap().clone();
        if let Some(udp) = udp {
            if udp.connected_address.read().unwrap().is_some() {
                udp.close();
            }
        }
        if was_connected {
            self.notify_disconnected(reason);
        }
        self.set_connected(false);
    }

    /// Requests the connection to communicate with the remote computer to determine a new value for the
    /// `getReturnTripTime() return trip time`. When the connection receives a `FrameworkMessage.Ping` object with
    /// `Ping#isReply isReply` set to true, the new return trip time is available.
    pub fn update_return_trip_time(&self) {
        let ping = Ping::new(self.last_ping_id.fetch_add(1, Ordering::SeqCst), false);
        self.last_ping_send_time.store(current_time_millis(), Ordering::SeqCst);
        self.send_tcp(&ping);
    }

    /// Returns the last calculated TCP return trip time, or -1 if `updateReturnTripTime()` has never been called or the
    /// `FrameworkMessage.Ping` response has not yet been received.
    pub fn get_return_trip_time(&self) -> i32 {
        self.return_trip_time.load(Ordering::Relaxed)
    }

    /// An empty object will be sent if the TCP connection has not sent an object within the specified milliseconds.
    /// Periodically sending a keep alive ensures that an abnormal close is detected in a reasonable amount of time (see
    /// `setTimeout(int)` ). Also, some network hardware will close a TCP connection that ceases to transmit for a period of
    /// time (typically 1+ minutes). Set to zero to disable. Defaults to 8000.
    pub fn set_keep_alive_tcp(&self, keep_alive_millis: i32) {
        self.tcp.keep_alive_millis.store(keep_alive_millis, Ordering::Relaxed);
    }

    /// If the specified amount of time passes without receiving an object over TCP, the connection is considered closed.
    /// When a TCP socket is closed normally, the remote end is notified immediately and this timeout is not needed.
    /// However, if a socket is closed abnormally (eg, power loss), the remote end isn't notified and could otherwise wait
    /// forever. Set to zero to disable. Defaults to 12000.
    pub fn set_timeout(&self, timeout_millis: i32) {
        self.tcp.timeout_millis.store(timeout_millis, Ordering::Relaxed);
    }

    fn listeners(&self) -> Arc<Vec<NetListenerRef>> {
        self.listeners.read().unwrap().clone()
    }

    /// If the listener already exists, it is not added again.
    pub fn add_listener(&self, listener: NetListenerRef) {
        let _lock = self.listener_lock.lock().unwrap();
        let listeners = self.listeners();
        if listeners.iter().any(|l| same_listener(l, &listener)) {
            return;
        }
        let mut new_listeners = Vec::with_capacity(listeners.len() + 1);
        new_listeners.extend(listeners.iter().cloned());
        new_listeners.push(listener);
        *self.listeners.write().unwrap() = Arc::new(new_listeners);
    }

    pub fn remove_listener(&self, listener: &NetListenerRef) {
        let _lock = self.listener_lock.lock().unwrap();
        let listeners = self.listeners();
        let n = listeners.len();
        if n == 0 {
            return;
        }
        let mut new_listeners = Vec::with_capacity(n - 1);
        for copy_listener in listeners.iter() {
            if same_listener(listener, copy_listener) {
                continue;
            }
            if new_listeners.len() == n - 1 {
                return;
            }
            new_listeners.push(copy_listener.clone());
        }
        *self.listeners.write().unwrap() = Arc::new(new_listeners);
    }

    pub(crate) fn notify_connected(&self) {
        let this = self.this();
        for listener in self.listeners().iter() {
            listener.connected(&this);
        }
    }

    pub(crate) fn notify_disconnected(&self, reason: DcReason) {
        let this = self.this();
        for listener in self.listeners().iter() {
            listener.disconnected(&this, reason);
        }
    }

    pub(crate) fn notify_idle(&self) {
        let this = self.this();
        for listener in self.listeners().iter() {
            listener.idle(&this);
            if !self.is_idle() {
                break;
            }
        }
    }

    pub(crate) fn notify_received(&self, object: NetObject) {
        if let Some(ping) = object.downcast_ref::<Ping>() {
            if ping.is_reply() {
                if ping.id() == self.last_ping_id.load(Ordering::SeqCst) - 1 {
                    self.return_trip_time.store((current_time_millis() - self.last_ping_send_time.load(Ordering::SeqCst)) as i32, Ordering::SeqCst);
                }
            } else {
                ping.is_reply.store(true, Ordering::SeqCst);
                self.send_tcp(ping);
            }
        }
        let this = self.this();
        for listener in self.listeners().iter() {
            listener.received(&this, object.clone());
        }
    }

    /// Returns the local `Client` or `Server` to which this connection belongs.
    pub fn get_end_point(&self) -> Option<Arc<dyn EndPoint>> {
        self.end_point.lock().unwrap().as_ref().and_then(|w| w.upgrade())
    }

    /// Returns the IP address and port of the remote end of the TCP connection, or null if this connection is not
    /// connected.
    pub fn get_remote_address_tcp(&self) -> Option<SocketAddr> {
        self.tcp.remote_address().map(normalize)
    }

    /// Returns the IP address and port of the remote end of the UDP connection, or null if this connection is not
    /// connected.
    pub fn get_remote_address_udp(&self) -> Option<SocketAddr> {
        let udp = self.udp.read().unwrap().clone();
        let connected = udp.and_then(|u| *u.connected_address.read().unwrap());
        connected.or(*self.udp_remote_address.read().unwrap()).map(normalize)
    }

    /// Sets the friendly name of this connection. This is returned by `toString()` and is useful for providing
    /// application specific identifying information in the logging. May be null for the default name of "Connection X",
    /// where X is the connection ID.
    pub fn set_name(&self, name: Option<String>) {
        *self.name.lock().unwrap() = name;
    }

    /// Returns the number of bytes that are waiting to be written to the TCP socket, if any.
    pub fn get_tcp_write_buffer_size(&self) -> i32 {
        self.tcp.write_buffer.lock().unwrap().position()
    }

    /// @see #setIdleThreshold(float)
    pub fn is_idle(&self) -> bool {
        let wb = self.tcp.write_buffer.lock().unwrap();
        (wb.position() as f32 / wb.capacity() as f32) < self.tcp.idle_threshold()
    }

    /// If the percent of the TCP write buffer that is filled is less than the specified threshold,
    /// `NetListener#idle(Connection)` will be called for each network thread update. Default is 0.1.
    pub fn set_idle_threshold(&self, idle_threshold: f32) {
        self.tcp.set_idle_threshold(idle_threshold);
    }

    pub(crate) fn set_connected(&self, is_connected: bool) {
        self.is_connected.store(is_connected, Ordering::SeqCst);
        let mut name = self.name.lock().unwrap();
        if is_connected && name.is_none() {
            *name = Some(format!("Connection {}", self.get_id()));
        }
    }

    pub fn get_arbitrary_data(&self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.arbitrary_data.lock().unwrap().clone()
    }

    pub fn set_arbitrary_data(&self, arbitrary_data: Option<Arc<dyn Any + Send + Sync>>) {
        *self.arbitrary_data.lock().unwrap() = arbitrary_data;
    }
}

impl std::fmt::Display for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &*self.name.lock().unwrap() {
            Some(n) => write!(f, "{n}"),
            None => write!(f, "Connection {}", self.get_id()),
        }
    }
}
