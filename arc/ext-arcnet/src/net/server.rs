// port of: Arc-160.8/extensions/arcnet/src/arc/net/Server.java

//! Manages TCP and optionally UDP connections from many `Client`s.
//! @author Nathan Sweet <misc@n4te.com>
//!
//! Port notes: the server is shared (`Arc<Server>`) with its update thread. Selection keys map to the listening
//! socket, the UDP socket, or a connection (`selectionKey.attachment()`). The TCP listener is bound dual-stack on the
//! IPv6 wildcard like Java's channels. The connection array and the listener array are copy-on-write.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr, TcpListener};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::thread::ThreadId;
use std::time::Duration;

use arc_core::math::rand::Rand;
use arc_core::rt::java::current_time_millis;
use arc_core::rt::nio::ByteBuffer;
use arc_core::rt::selector::{ready_ops, Events, Selector, OP_ACCEPT, OP_READ, OP_WRITE};
use arc_core::struct_::int_map::IntMap;

use super::arc_net::ArcNet;
use super::arc_net_exception::{ArcNetException, NetError};
use super::client::get_by_name;
use super::connection::Connection;
use super::dc_reason::DcReason;
use super::end_point::EndPoint;
use super::framework_message::{is_framework_message, DiscoverHost, RegisterTCP, RegisterUDP, KEEP_ALIVE};
use super::net_listener::{same_listener, NetListener, NetListenerRef};
use super::net_serializer::{NetObject, NetSerializer};
use super::server_discovery_handler::ServerDiscoveryHandler;
use super::tcp_connection::{panic_message, type_name_of};
use super::udp_connection::{normalize, wildcard, UdpConnection};

/// `ServerConnectFilter`: accepts or rejects a connecting address.
pub trait ServerConnectFilter: Send + Sync {
    fn accept(&self, address: &str) -> bool;
}

impl<F: Fn(&str) -> bool + Send + Sync> ServerConnectFilter for F {
    fn accept(&self, address: &str) -> bool {
        self(address)
    }
}

/// The default discovery handler: responds with an empty buffer.
struct EmptyDiscovery;

impl ServerDiscoveryHandler for EmptyDiscovery {
    fn on_discover_received(&self, _address: IpAddr, handler: super::server_discovery_handler::ReponseHandler<'_>) -> io::Result<()> {
        handler(&mut ByteBuffer::allocate(0))
    }
}

/// `dispatchListener`
struct Dispatch(Weak<Server>);

impl NetListener for Dispatch {
    fn connected(&self, connection: &Arc<Connection>) {
        if let Some(s) = self.0.upgrade() {
            for listener in s.listeners().iter() {
                listener.connected(connection);
            }
        }
    }

    fn disconnected(&self, connection: &Arc<Connection>, reason: DcReason) {
        if let Some(s) = self.0.upgrade() {
            s.remove_connection(connection);
            for listener in s.listeners().iter() {
                listener.disconnected(connection, reason);
            }
        }
    }

    fn received(&self, connection: &Arc<Connection>, object: NetObject) {
        if let Some(s) = self.0.upgrade() {
            for listener in s.listeners().iter() {
                listener.received(connection, object.clone());
            }
        }
    }

    fn idle(&self, connection: &Arc<Connection>) {
        if let Some(s) = self.0.upgrade() {
            for listener in s.listeners().iter() {
                listener.idle(connection);
            }
        }
    }
}

/// `DiscoveryReceiver`: answers multicast discovery requests on its own thread.
struct DiscoveryReceiver {
    socket: Arc<std::net::UdpSocket>,
    group: IpAddr,
    closed: Arc<AtomicBool>,
}

impl DiscoveryReceiver {
    /// `start()`: the socket is opened by the thread in Java, so an error (no network interface…) is only reported: the server still runs.
    fn start(multicast_port: i32, group: IpAddr, handler: Arc<RwLock<Arc<dyn ServerDiscoveryHandler>>>) -> Option<DiscoveryReceiver> {
        match Self::open(multicast_port, group) {
            Ok(socket) => Some(Self::listen(socket, group, handler)),
            Err(e) => {
                ArcNet::handle_error(&e);
                None
            }
        }
    }

    fn open(multicast_port: i32, group: IpAddr) -> io::Result<std::net::UdpSocket> {
        let socket = super::udp_connection::bind_multicast(SocketAddr::new(if group.is_ipv6() { wildcard(0).ip() } else { IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED) }, multicast_port as u16))?;
        match group {
            IpAddr::V4(g) => socket.join_multicast_v4(&g, &std::net::Ipv4Addr::UNSPECIFIED)?,
            IpAddr::V6(g) => socket.join_multicast_v6(&g, 0)?,
        }
        socket.set_read_timeout(Some(Duration::from_millis(500)))?;
        Ok(socket)
    }

    fn listen(socket: std::net::UdpSocket, group: IpAddr, handler: Arc<RwLock<Arc<dyn ServerDiscoveryHandler>>>) -> DiscoveryReceiver {
        let socket = Arc::new(socket);
        let closed = Arc::new(AtomicBool::new(false));
        let (s, c) = (socket.clone(), closed.clone());
        std::thread::Builder::new()
            .name("Server Multicast Discovery".into())
            .spawn(move || {
                let mut packet = [0u8; 512];
                while !c.load(Ordering::SeqCst) {
                    match s.recv_from(&mut packet) {
                        Ok((_n, from)) => {
                            let h = handler.read().unwrap().clone();
                            let r = h.on_discover_received(normalize(from).ip(), &|buffer: &mut ByteBuffer| {
                                let data = buffer.to_vec();
                                s.send_to(&data, from).map(|_| ())
                            });
                            if let Err(e) = r {
                                ArcNet::handle_error(&e);
                            }
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut => {}
                        Err(e) => {
                            if !c.load(Ordering::SeqCst) {
                                ArcNet::handle_error(&e);
                            }
                            break;
                        }
                    }
                }
            })
            .expect("OutOfMemoryError: unable to create native thread");
        DiscoveryReceiver { socket, group, closed }
    }

    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        let r = match self.group {
            IpAddr::V4(g) => self.socket.leave_multicast_v4(&g, &std::net::Ipv4Addr::UNSPECIFIED),
            IpAddr::V6(g) => self.socket.leave_multicast_v6(&g, 0),
        };
        if let Err(e) = r {
            ArcNet::handle_error(&e);
        }
    }
}

pub struct Server {
    me: Weak<Server>,
    serializer: Arc<dyn NetSerializer>,
    write_buffer_size: i32,
    object_buffer_size: i32,
    selector: Arc<Selector>,
    empty_selects: AtomicI32,
    server_channel: Mutex<Option<Arc<TcpListener>>>,
    udp: RwLock<Option<Arc<UdpConnection>>>,
    connections: RwLock<Arc<Vec<Arc<Connection>>>>,
    udp_address_to_connection: Mutex<HashMap<SocketAddr, Arc<Connection>>>,
    pending_connections: Mutex<IntMap<Arc<Connection>>>,
    /// `selectionKey.attachment()` of the connection sockets.
    attachments: Mutex<HashMap<usize, Arc<Connection>>>,
    listeners: RwLock<Arc<Vec<NetListenerRef>>>,
    listener_lock: Mutex<()>,
    shutdown: AtomicBool,
    update_lock: Mutex<()>,
    update_thread: Mutex<Option<ThreadId>>,
    multicast_port: AtomicI32,
    multicast_group: Mutex<Option<IpAddr>>,
    discovery_receiver: Mutex<Option<DiscoveryReceiver>>,
    discovery_handler: Arc<RwLock<Arc<dyn ServerDiscoveryHandler>>>,
    connect_filter: RwLock<Option<Arc<dyn ServerConnectFilter>>>,
    bulk_write_buffer: Mutex<ByteBuffer>,
    dispatch_listener: Mutex<Option<NetListenerRef>>,
    server_key: AtomicUsize,
    udp_key: AtomicUsize,
}

impl Server {
    /// @param writeBufferSize One buffer of this size is allocated for each connected client. Objects are serialized to
    /// the write buffer where the bytes are queued until they can be written to the TCP socket.
    /// @param objectBufferSize One buffer of this size is allocated for each connected client. This buffer is used to
    /// deserialize objects, so it must be large enough for the largest object to be received.
    pub fn new(write_buffer_size: i32, object_buffer_size: i32, serializer: Arc<dyn NetSerializer>) -> Arc<Server> {
        let selector = Arc::new(Selector::open().unwrap_or_else(|ex| panic!("RuntimeException: Error opening the selector.: {ex}")));
        let server = Arc::new_cyclic(|me: &Weak<Server>| Server {
            me: me.clone(),
            serializer,
            write_buffer_size,
            object_buffer_size,
            selector,
            empty_selects: AtomicI32::new(0),
            server_channel: Mutex::new(None),
            udp: RwLock::new(None),
            connections: RwLock::new(Arc::new(Vec::new())),
            udp_address_to_connection: Mutex::new(HashMap::new()),
            pending_connections: Mutex::new(IntMap::new()),
            attachments: Mutex::new(HashMap::new()),
            listeners: RwLock::new(Arc::new(Vec::new())),
            listener_lock: Mutex::new(()),
            shutdown: AtomicBool::new(false),
            update_lock: Mutex::new(()),
            update_thread: Mutex::new(None),
            multicast_port: AtomicI32::new(21010),
            multicast_group: Mutex::new(None),
            discovery_receiver: Mutex::new(None),
            discovery_handler: Arc::new(RwLock::new(Arc::new(EmptyDiscovery))),
            connect_filter: RwLock::new(None),
            bulk_write_buffer: Mutex::new(ByteBuffer::allocate_direct(write_buffer_size)),
            dispatch_listener: Mutex::new(None),
            server_key: AtomicUsize::new(0),
            udp_key: AtomicUsize::new(0),
        });
        *server.dispatch_listener.lock().unwrap() = Some(Arc::new(Dispatch(Arc::downgrade(&server))));
        server
    }

    fn this(&self) -> Arc<Server> {
        self.me.upgrade().unwrap()
    }

    fn listeners(&self) -> Arc<Vec<NetListenerRef>> {
        self.listeners.read().unwrap().clone()
    }

    pub fn set_multicast(&self, group: &str, multicast_port: i32) {
        self.multicast_port.store(multicast_port, Ordering::SeqCst);
        match get_by_name(group) {
            Ok(g) => *self.multicast_group.lock().unwrap() = Some(g),
            Err(e) => eprintln!("{e}"),
        }
    }

    pub fn set_discovery_handler(&self, new_discovery_handler: Arc<dyn ServerDiscoveryHandler>) {
        *self.discovery_handler.write().unwrap() = new_discovery_handler;
    }

    pub fn set_connect_filter(&self, connect_filter: Option<Arc<dyn ServerConnectFilter>>) {
        *self.connect_filter.write().unwrap() = connect_filter;
    }

    pub fn get_connect_filter(&self) -> Option<Arc<dyn ServerConnectFilter>> {
        self.connect_filter.read().unwrap().clone()
    }

    /// Opens a TCP only server.
    pub fn bind(&self, tcp_port: i32) -> io::Result<()> {
        self.bind_addresses(wildcard(tcp_port), None)
    }

    /// Opens a TCP and UDP server.
    pub fn bind_udp(&self, tcp_port: i32, udp_port: i32) -> io::Result<()> {
        self.bind_addresses(wildcard(tcp_port), Some(wildcard(udp_port)))
    }

    /// @param udpPort May be null.
    pub fn bind_addresses(&self, tcp_port: SocketAddr, udp_port: Option<SocketAddr>) -> io::Result<()> {
        self.close();
        let _lock = self.update_lock.lock().unwrap();
        self.selector.wakeup();
        let result = (|| {
            let listener = bind_tcp_listener(tcp_port)?;
            listener.set_nonblocking(true)?;
            let key = self.selector.new_key();
            self.selector.register(&listener, key, OP_ACCEPT)?;
            self.server_key.store(key, Ordering::SeqCst);
            *self.server_channel.lock().unwrap() = Some(Arc::new(listener));

            if let Some(udp_port) = udp_port {
                let udp = Arc::new(UdpConnection::new(self.serializer.clone(), self.object_buffer_size));
                let key = self.selector.new_key();
                udp.bind(&self.selector, udp_port, key)?;
                self.udp_key.store(key, Ordering::SeqCst);
                *self.udp.write().unwrap() = Some(udp);
            }

            let group = *self.multicast_group.lock().unwrap();
            let multicast_port = self.multicast_port.load(Ordering::SeqCst);
            if let Some(group) = group {
                if udp_port.is_none_or(|u| multicast_port != u.port() as i32) {
                    *self.discovery_receiver.lock().unwrap() = DiscoveryReceiver::start(multicast_port, group, self.discovery_handler.clone());
                }
            }
            Ok(())
        })();
        drop(_lock);
        if result.is_err() {
            self.close();
        }
        result
    }

    fn close_reason(ex: &NetError) -> DcReason {
        if ex.message().is_some_and(|m| m.contains("closed")) {
            DcReason::closed
        } else {
            DcReason::error
        }
    }

    /// Accepts any new connections and reads or writes any pending data for the current connections.
    /// @param timeout Wait for up to the specified milliseconds for a connection to be ready to process. May be zero to
    /// return immediately if there are no connections to process.
    pub fn update_timeout(&self, timeout: i32) -> io::Result<()> {
        *self.update_thread.lock().unwrap() = Some(std::thread::current().id());
        drop(self.update_lock.lock().unwrap()); // Blocks to avoid a select while the selector is used to bind the server connection.
        let start_time = current_time_millis();
        let mut events = Events::new();
        let select = if timeout > 0 { self.selector.select(&mut events, Some(timeout as i64))? } else { self.selector.select(&mut events, None)? };
        if select == 0 {
            let empty = self.empty_selects.fetch_add(1, Ordering::Relaxed) + 1;
            if empty == 100 {
                self.empty_selects.store(0, Ordering::Relaxed);
                // NIO freaks and returns immediately with 0 sometimes, so try to keep from hogging the CPU.
                let elapsed_time = current_time_millis() - start_time;
                if elapsed_time < 25 {
                    std::thread::sleep(Duration::from_millis((25 - elapsed_time) as u64));
                }
            }
        } else {
            self.empty_selects.store(0, Ordering::Relaxed);
            let udp = self.udp.read().unwrap().clone();
            let server_key = self.server_key.load(Ordering::SeqCst);
            for e in events.iter() {
                let from_connection = self.attachments.lock().unwrap().get(&e.key).cloned();
                if let Some(from_connection) = from_connection {
                    // Must be a TCP read or write operation.
                    let ops = ready_ops(&e, false);
                    if udp.is_some() && from_connection.udp_remote_address.read().unwrap().is_none() {
                        from_connection.close(DcReason::error);
                        continue;
                    }
                    if (ops & OP_READ) == OP_READ {
                        let r: Result<(), NetError> = (|| {
                            loop {
                                let Some(object) = from_connection.tcp.read_object()? else { break };
                                from_connection.notify_received(object);
                            }
                            Ok(())
                        })();
                        if let Err(ex) = r {
                            ArcNet::handle_error(&ArcNetException::with_cause(format!("Error reading TCP from connection: {from_connection}"), ex.to_string_error()));
                            from_connection.close(Self::close_reason(&ex));
                        }
                    }
                    if (ops & OP_WRITE) == OP_WRITE {
                        if let Err(ex) = from_connection.tcp.write_operation() {
                            from_connection.close(Self::close_reason(&NetError::Io(ex)));
                        }
                    }
                    continue;
                }

                if e.key == server_key {
                    let server_channel = self.server_channel.lock().unwrap().clone();
                    let Some(server_channel) = server_channel else { continue };
                    match server_channel.accept() {
                        Ok((socket_channel, _)) => self.accept_operation(socket_channel),
                        Err(ex) if ex.kind() == io::ErrorKind::WouldBlock => {}
                        Err(ex) => ArcNet::handle_error(&ex),
                    }
                    continue;
                }

                // Must be a UDP read operation.
                let Some(udp) = &udp else { continue };
                if e.key != self.udp_key.load(Ordering::SeqCst) {
                    continue;
                }
                let from_address = match udp.read_from_address() {
                    Ok(a) => a,
                    Err(ex) => {
                        ArcNet::handle_error(&ex);
                        continue;
                    }
                };
                let Some(from_address) = from_address else { continue };

                let from_connection = self.udp_address_to_connection.lock().unwrap().get(&from_address).cloned();

                let object = match udp.read_object() {
                    Ok(o) => o,
                    Err(ex) => {
                        ArcNet::handle_error(&ArcNetException::with_cause(format!("Error reading UDP from connection: {}", normalize(from_address)), ex));
                        continue;
                    }
                };
                let Some(object) = object else { continue };

                if is_framework_message(&*object) {
                    if let Some(reg) = object.downcast_ref::<RegisterUDP>() {
                        // Store the fromAddress on the connection and reply over TCP with a RegisterUDP to indicate
                        // success.
                        let from_connection_id = reg.connection_id();
                        let connection = self.pending_connections.lock().unwrap().remove(from_connection_id);
                        if let Some(connection) = connection {
                            if connection.udp_remote_address.read().unwrap().is_some() {
                                continue;
                            }
                            *connection.udp_remote_address.write().unwrap() = Some(from_address);
                            self.add_connection(&connection);
                            connection.send_tcp(&RegisterUDP::default());
                            connection.notify_connected();
                            continue;
                        }
                        continue;
                    }
                    if object.is::<DiscoverHost>() {
                        let h = self.discovery_handler.read().unwrap().clone();
                        let _ = h.on_discover_received(normalize(from_address).ip(), &|buff: &mut ByteBuffer| udp.send_raw(buff, from_address));
                        continue;
                    }
                }

                if let Some(from_connection) = from_connection {
                    from_connection.notify_received(object);
                    continue;
                }
            }
        }
        let time = current_time_millis();
        let connections = self.connections.read().unwrap().clone();
        for connection in connections.iter() {
            if connection.tcp.is_timed_out(time) {
                connection.close(DcReason::timeout);
            } else if connection.tcp.needs_keep_alive(time) {
                connection.send_tcp(&KEEP_ALIVE);
            }
            if connection.is_idle() {
                connection.notify_idle();
            }
        }
        Ok(())
    }

    fn accept_operation(&self, socket_channel: std::net::TcpStream) {
        let filter = self.connect_filter.read().unwrap().clone();
        if let Some(filter) = filter {
            if let Ok(addr) = socket_channel.peer_addr() {
                if !filter.accept(&normalize(addr).ip().to_string()) {
                    drop(socket_channel);
                    return;
                }
            }
        }

        let connection = self.new_connection();
        *connection.end_point.lock().unwrap() = Some(Arc::downgrade(&(self.this() as Arc<dyn EndPoint>)));
        let udp = self.udp.read().unwrap().clone();
        if let Some(udp) = &udp {
            *connection.udp.write().unwrap() = Some(udp.clone());
        }
        let key = self.selector.new_key();
        match connection.tcp.accept(&self.selector, socket_channel, key) {
            Ok(()) => {
                self.attachments.lock().unwrap().insert(key, connection.clone());

                let id = self.generate_id();
                connection.id.store(id, Ordering::SeqCst);
                connection.set_connected(true);
                connection.add_listener(self.dispatch_listener.lock().unwrap().clone().unwrap());

                if udp.is_none() {
                    self.add_connection(&connection);
                } else {
                    self.pending_connections.lock().unwrap().put(id, connection.clone());
                }

                connection.send_tcp(&RegisterTCP::new(id));

                if udp.is_none() {
                    connection.notify_connected();
                }
            }
            Err(_) => connection.close(DcReason::error),
        }
    }

    fn generate_id(&self) -> i32 {
        let mut rand = Rand::new(); //not really concerned about allocating an object with two longs
        loop {
            let id = rand.next_int();
            let pending = self.pending_connections.lock().unwrap().contains_key(id);
            let used = self.connections.read().unwrap().iter().any(|c| c.get_id() == id);
            if !pending && !used {
                return id;
            }
        }
    }

    /// Allows the connections used by the server to be subclassed. This can be useful for storage per connection without
    /// an additional lookup.
    pub fn new_connection(&self) -> Arc<Connection> {
        Connection::new(self.serializer.clone(), self.write_buffer_size, self.object_buffer_size)
    }

    fn add_connection(&self, connection: &Arc<Connection>) {
        let mut connections = self.connections.write().unwrap();
        let mut v: Vec<Arc<Connection>> = connections.iter().cloned().collect();
        v.push(connection.clone());
        *connections = Arc::new(v);
        if let Some(addr) = *connection.udp_remote_address.read().unwrap() {
            self.udp_address_to_connection.lock().unwrap().insert(addr, connection.clone());
        }
    }

    pub(crate) fn remove_connection(&self, connection: &Arc<Connection>) {
        {
            let mut connections = self.connections.write().unwrap();
            let mut v: Vec<Arc<Connection>> = connections.iter().cloned().collect();
            if let Some(i) = v.iter().position(|c| Arc::ptr_eq(c, connection)) {
                v.remove(i);
            }
            *connections = Arc::new(v);
        }
        self.pending_connections.lock().unwrap().remove(connection.get_id());
        if let Some(addr) = *connection.udp_remote_address.read().unwrap() {
            self.udp_address_to_connection.lock().unwrap().remove(&addr);
        }
        if let Some(key) = connection.tcp.key() {
            self.attachments.lock().unwrap().remove(&key);
        }
    }

    fn serialize_tcp(&self, buffer: &mut ByteBuffer, object: &(dyn std::any::Any + Send + Sync)) -> Result<(), ArcNetException> {
        buffer.clear();
        let length_length = self.serializer.get_length_length();
        let ser = self.serializer.clone();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            buffer.set_position(length_length);
            ser.write(buffer, object);
        }));
        if let Err(e) = r {
            return Err(ArcNetException::with_cause(format!("Error serializing object of type: {}", type_name_of(object)), ArcNetException::msg(panic_message(&*e))));
        }
        let end = buffer.position();
        buffer.set_position(0);
        self.serializer.write_length(buffer, end - length_length);
        buffer.set_position(end);
        buffer.flip();
        Ok(())
    }

    fn serialize_udp(&self, buffer: &mut ByteBuffer, object: &(dyn std::any::Any + Send + Sync)) -> Result<(), ArcNetException> {
        buffer.clear();
        let ser = self.serializer.clone();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ser.write(buffer, object)));
        if let Err(e) = r {
            return Err(ArcNetException::with_cause(format!("Error serializing object of type: {}", type_name_of(object)), ArcNetException::msg(panic_message(&*e))));
        }
        buffer.flip();
        Ok(())
    }

    fn send_all(&self, object: &(dyn std::any::Any + Send + Sync), tcp: bool, filter: impl Fn(&Connection) -> bool, connections: &[Arc<Connection>]) {
        let mut buffer = self.bulk_write_buffer.lock().unwrap();
        let r = if tcp { self.serialize_tcp(&mut buffer, object) } else { self.serialize_udp(&mut buffer, object) };
        if let Err(ex) = r {
            ArcNet::handle_error(&ex);
            return;
        }
        for con in connections {
            if !filter(con) {
                continue;
            }
            if tcp {
                con.send_tcp_buffer(&mut buffer);
            } else {
                con.send_udp_buffer(&mut buffer);
            }
        }
    }

    pub fn send_to_all_tcp(&self, object: &(dyn std::any::Any + Send + Sync)) {
        let connections = self.connections.read().unwrap().clone();
        self.send_all(object, true, |_| true, &connections);
    }

    pub fn send_to_all_except_tcp(&self, connection_id: i32, object: &(dyn std::any::Any + Send + Sync)) {
        let connections = self.connections.read().unwrap().clone();
        self.send_all(object, true, |c| c.get_id() != connection_id, &connections);
    }

    /// `sendToAllTCP(Object object, Iterable<Connection> connections)`
    pub fn send_to_all_tcp_of(&self, object: &(dyn std::any::Any + Send + Sync), connections: &[Arc<Connection>]) {
        self.send_all(object, true, |c| c.is_connected(), connections);
    }

    pub fn send_to_all_udp(&self, object: &(dyn std::any::Any + Send + Sync)) {
        if self.udp.read().unwrap().is_none() {
            return;
        }
        let connections = self.connections.read().unwrap().clone();
        self.send_all(object, false, |_| true, &connections);
    }

    pub fn send_to_all_except_udp(&self, connection_id: i32, object: &(dyn std::any::Any + Send + Sync)) {
        if self.udp.read().unwrap().is_none() {
            return;
        }
        let connections = self.connections.read().unwrap().clone();
        self.send_all(object, false, |c| c.get_id() != connection_id, &connections);
    }

    /// `sendToAllUDP(Object object, Iterable<Connection> connections)`
    pub fn send_to_all_udp_of(&self, object: &(dyn std::any::Any + Send + Sync), connections: &[Arc<Connection>]) {
        if self.udp.read().unwrap().is_none() {
            return;
        }
        //note: since this method accepts a list of connections, there may be stale connections, so filter for that (not possible otherwise)
        self.send_all(object, false, |c| c.is_connected(), connections);
    }

    /// Releases the resources used by this server, which may no longer be used.
    pub fn dispose(&self) -> io::Result<()> {
        self.close();
        Ok(())
    }

    /// Returns the current connections. The array returned should not be modified.
    pub fn get_connections(&self) -> Arc<Vec<Arc<Connection>>> {
        self.connections.read().unwrap().clone()
    }
}

/// A TCP listener bound to `addr` (dual-stack for the IPv6 wildcard; address reuse as Java's server sockets on Unix).
fn bind_tcp_listener(addr: SocketAddr) -> io::Result<TcpListener> {
    use socket2::{Domain, Protocol, Socket, Type};
    let domain = if addr.is_ipv6() { Domain::IPV6 } else { Domain::IPV4 };
    let socket = Socket::new(domain, Type::STREAM, Some(Protocol::TCP))?;
    if addr.is_ipv6() {
        let _ = socket.set_only_v6(false);
    }
    #[cfg(not(windows))]
    socket.set_reuse_address(true)?;
    socket.bind(&addr.into())?;
    socket.listen(128)?;
    Ok(socket.into())
}

impl NetError {
    /// The error as a boxed cause.
    fn to_string_error(&self) -> ArcNetException {
        ArcNetException::msg(self.to_string())
    }
}

impl EndPoint for Server {
    fn add_listener(&self, listener: NetListenerRef) {
        let _lock = self.listener_lock.lock().unwrap();
        let listeners = self.listeners();
        if listeners.iter().any(|l| same_listener(l, &listener)) {
            return;
        }
        let mut new_listeners = Vec::with_capacity(listeners.len() + 1);
        new_listeners.push(listener);
        new_listeners.extend(listeners.iter().cloned());
        *self.listeners.write().unwrap() = Arc::new(new_listeners);
    }

    fn remove_listener(&self, listener: &NetListenerRef) {
        let _lock = self.listener_lock.lock().unwrap();
        let listeners = self.listeners();
        let n = listeners.len();
        let mut new_listeners = Vec::with_capacity(n.saturating_sub(1));
        for copy_listener in listeners.iter() {
            if same_listener(listener, copy_listener) {
                continue;
            }
            if new_listeners.len() + 1 == n {
                return;
            }
            new_listeners.push(copy_listener.clone());
        }
        *self.listeners.write().unwrap() = Arc::new(new_listeners);
    }

    fn run(&self) {
        self.shutdown.store(false, Ordering::SeqCst);
        while !self.shutdown.load(Ordering::SeqCst) {
            if self.update_timeout(250).is_err() {
                self.close();
            }
        }
    }

    fn start(&self) {
        let me = self.this();
        std::thread::Builder::new().name("Server".into()).spawn(move || me.run()).expect("OutOfMemoryError: unable to create native thread");
    }

    fn stop(&self) {
        if self.shutdown.load(Ordering::SeqCst) {
            return;
        }
        self.shutdown.store(true, Ordering::SeqCst);
        self.close();
    }

    /// Closes all open connections and the server port(s).
    fn close(&self) {
        let connections = self.connections.read().unwrap().clone();
        for connection in connections.iter() {
            connection.close(DcReason::closed);
        }
        *self.connections.write().unwrap() = Arc::new(Vec::new());

        let server_channel = self.server_channel.lock().unwrap().take();
        if let Some(server_channel) = server_channel {
            let _ = self.selector.deregister(&*server_channel);
        }

        let receiver = self.discovery_receiver.lock().unwrap().take();
        if let Some(r) = receiver {
            r.close();
        }

        let udp = self.udp.write().unwrap().take();
        if let Some(udp) = udp {
            udp.close();
        }

        drop(self.update_lock.lock().unwrap()); // Blocks to avoid a select while the selector is used to bind the server connection.
        // (Java selects once more to complete closing the sockets; deregistering already did it here.)
        self.selector.wakeup();
    }

    fn update(&self, timeout: i32) -> io::Result<()> {
        self.update_timeout(timeout)
    }

    fn get_update_thread(&self) -> Option<ThreadId> {
        *self.update_thread.lock().unwrap()
    }
}
