// port of: Arc-160.8/extensions/arcnet/src/arc/net/Client.java

//! Represents a TCP and optionally a UDP connection to a `Server`.
//! @author Nathan Sweet <misc@n4te.com>
//!
//! Port notes: `Client extends Connection`: the client owns its connection ([`Client::connection`], also reached through
//! `Deref`), which is what listeners receive. A client is shared (`Arc<Client>`) with its update thread. The
//! registration waits (`wait(100)`/`notifyAll`) use a condition variable. LAN discovery broadcasts to the broadcast
//! address of every interface that is up (`getifaddrs` on Unix; the limited broadcast address elsewhere).

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::thread::ThreadId;
use std::time::Duration;

use arc_core::rt::java::current_time_millis;
use arc_core::rt::nio::ByteBuffer;
use arc_core::rt::selector::{ready_ops, Events, Selector, OP_READ, OP_WRITE};

use super::arc_net_exception::{ArcNetException, NetError};
use super::client_discovery_handler::DatagramPacket;
use super::connection::Connection;
use super::dc_reason::DcReason;
use super::end_point::EndPoint;
use super::framework_message::{DiscoverHost, RegisterTCP, RegisterUDP, KEEP_ALIVE};
use super::net_listener::NetListenerRef;
use super::net_serializer::NetSerializer;
use super::udp_connection::UdpConnection;

/// `Prov<DatagramPacket>`
pub type PacketProvider = Arc<dyn Fn() -> DatagramPacket + Send + Sync>;

/// `InetAddress.getByName(host)`: the first address of the host (IPv4 first, like Java's default preference).
pub fn get_by_name(host: &str) -> io::Result<IpAddr> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(ip);
    }
    let addrs: Vec<SocketAddr> = (host, 0).to_socket_addrs()?.collect();
    addrs
        .iter()
        .find(|a| a.is_ipv4())
        .or(addrs.first())
        .map(|a| a.ip())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{host}: Name or service not known")))
}

struct Flag {
    set: Mutex<bool>,
    cond: Condvar,
}

impl Flag {
    fn new() -> Self {
        Flag { set: Mutex::new(false), cond: Condvar::new() }
    }

    fn get(&self) -> bool {
        *self.set.lock().unwrap()
    }

    fn set(&self, v: bool) {
        *self.set.lock().unwrap() = v;
        self.cond.notify_all();
    }

    /// `lock.wait(100)` until set or `end_time`
    fn wait_until(&self, end_time: i64, mut each: impl FnMut()) -> bool {
        let mut set = self.set.lock().unwrap();
        while !*set && current_time_millis() < end_time {
            drop(set);
            each();
            set = self.set.lock().unwrap();
            if *set {
                break;
            }
            set = self.cond.wait_timeout(set, Duration::from_millis(100)).unwrap().0;
        }
        *set
    }
}

struct ConnectInfo {
    timeout: i32,
    host: Option<IpAddr>,
    tcp_port: i32,
    udp_port: i32,
}

pub struct Client {
    me: Weak<Client>,
    connection: Arc<Connection>,
    serialization: Arc<dyn NetSerializer>,
    selector: Arc<Selector>,
    empty_selects: AtomicI32,
    tcp_registered: Flag,
    udp_registered: Flag,
    shutdown: AtomicBool,
    update_lock: Mutex<()>,
    update_thread: Mutex<Option<ThreadId>>,
    update_handle: Mutex<Option<std::thread::JoinHandle<()>>>,
    connect: Mutex<ConnectInfo>,
    is_closed: AtomicBool,
    discovery_packet: Mutex<PacketProvider>,
    net_exception_filter: Mutex<Option<NetExceptionFilter>>,
    tcp_key: usize,
    udp_key: usize,
}

/// An override of `handleNetException`: whether the client ignores the error.
pub type NetExceptionFilter = Arc<dyn Fn(&ArcNetException) -> bool + Send + Sync>;

impl Deref for Client {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.connection
    }
}

impl Client {
    /// @param writeBufferSize One buffer of this size is allocated. Objects are serialized to the write buffer where the
    /// bytes are queued until they can be written to the TCP socket.
    /// @param objectBufferSize One buffer of this size is allocated. This buffer is used to deserialize objects, so it
    /// must be large enough for the largest object to be received.
    pub fn new(write_buffer_size: i32, object_buffer_size: i32, serialization: Arc<dyn NetSerializer>) -> Arc<Client> {
        let selector = Arc::new(Selector::open().unwrap_or_else(|ex| panic!("RuntimeException: Error opening selector.: {ex}")));
        let (tcp_key, udp_key) = (selector.new_key(), selector.new_key());
        let connection = Connection::new(serialization.clone(), write_buffer_size, object_buffer_size);
        let client = Arc::new_cyclic(|me: &Weak<Client>| Client {
            me: me.clone(),
            connection,
            serialization,
            selector,
            empty_selects: AtomicI32::new(0),
            tcp_registered: Flag::new(),
            udp_registered: Flag::new(),
            shutdown: AtomicBool::new(false),
            update_lock: Mutex::new(()),
            update_thread: Mutex::new(None),
            update_handle: Mutex::new(None),
            connect: Mutex::new(ConnectInfo { timeout: 0, host: None, tcp_port: 0, udp_port: -1 }),
            is_closed: AtomicBool::new(false),
            discovery_packet: Mutex::new(Arc::new(|| DatagramPacket::new(256))),
            net_exception_filter: Mutex::new(None),
            tcp_key,
            udp_key,
        });
        let ep: Weak<dyn EndPoint> = Arc::downgrade(&client) as Weak<dyn EndPoint>;
        *client.connection.end_point.lock().unwrap() = Some(ep);
        client
    }

    /// The client's connection (`this` as a `Connection` in Java).
    pub fn connection(&self) -> &Arc<Connection> {
        &self.connection
    }

    /// Replaces the anonymous subclasses that override `handleNetException(ArcNetException ex)`: the errors for which `filter` returns
    /// `true` do not stop the client.
    pub fn set_net_exception_filter(&self, filter: NetExceptionFilter) {
        *self.net_exception_filter.lock().unwrap() = Some(filter);
    }

    pub fn set_discovery_packet(&self, discovery_packet: PacketProvider) {
        *self.discovery_packet.lock().unwrap() = discovery_packet;
    }

    /// Opens a TCP only client.
    /// @see #connect(int, InetAddress, int, int)
    pub fn connect_host(&self, timeout: i32, host: &str, tcp_port: i32) -> io::Result<()> {
        self.connect_ip(timeout, get_by_name(host)?, tcp_port, -1)
    }

    /// Opens a TCP and UDP client.
    /// @see #connect(int, InetAddress, int, int)
    pub fn connect_host_udp(&self, timeout: i32, host: &str, tcp_port: i32, udp_port: i32) -> io::Result<()> {
        self.connect_ip(timeout, get_by_name(host)?, tcp_port, udp_port)
    }

    /// Opens a TCP and UDP client. Blocks until the connection is complete or the timeout is reached.
    ///
    /// Because the framework must perform some minimal communication before the connection is considered successful,
    /// `update(int)` must be called on a separate thread during the connection process.
    /// @param udpPort -1 for a TCP only client.
    pub fn connect_ip(&self, timeout: i32, host: IpAddr, tcp_port: i32, udp_port: i32) -> io::Result<()> {
        if Some(std::thread::current().id()) == self.get_update_thread() {
            panic!("IllegalStateException: Cannot connect on the connection's update thread.");
        }
        {
            let mut c = self.connect.lock().unwrap();
            *c = ConnectInfo { timeout, host: Some(host), tcp_port, udp_port };
        }
        self.close();
        self.connection.id.store(-1, Ordering::SeqCst);
        let result = (|| {
            if udp_port != -1 {
                *self.connection.udp.write().unwrap() = Some(Arc::new(UdpConnection::new(self.serialization.clone(), self.connection.tcp.read_buffer_capacity())));
            }

            let end_time;
            {
                let _lock = self.update_lock.lock().unwrap();
                self.tcp_registered.set(false);
                self.selector.wakeup();
                end_time = current_time_millis() + timeout as i64;
                self.connection.tcp.connect(&self.selector, SocketAddr::new(host, tcp_port as u16), 5000, self.tcp_key)?;
            }

            // Wait for RegisterTCP.
            if !self.tcp_registered.wait_until(end_time, || {}) {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Connected, but timed out during TCP registration.\nNote: Client#update must be called in a separate thread during connect.",
                ));
            }

            if udp_port != -1 {
                let udp_address = SocketAddr::new(host, udp_port as u16);
                let udp = self.connection.udp.read().unwrap().clone().unwrap();
                {
                    let _lock = self.update_lock.lock().unwrap();
                    self.udp_registered.set(false);
                    self.selector.wakeup();
                    udp.connect(&self.selector, udp_address, self.udp_key)?;
                }

                // Wait for RegisterUDP reply.
                let id = self.connection.get_id();
                let mut send_error: Option<NetError> = None;
                let registered = self.udp_registered.wait_until(end_time, || {
                    if send_error.is_none() {
                        if let Err(e) = udp.send(&RegisterUDP::new(id), udp_address) {
                            send_error = Some(e);
                        }
                    }
                });
                if let Some(e) = send_error {
                    return Err(match e {
                        NetError::Io(e) => e,
                        NetError::Net(e) => panic!("{e}"),
                    });
                }
                if !registered {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, format!("Connected, but timed out during UDP registration: {host}:{udp_port}")));
                }
            }
            Ok(())
        })();
        if result.is_err() {
            self.close();
        }
        result
    }

    /// Calls `connect(int, InetAddress, int) connect` with the values last passed to connect.
    /// @throws IllegalStateException if connect has never been called.
    pub fn reconnect(&self) -> io::Result<()> {
        let timeout = self.connect.lock().unwrap().timeout;
        self.reconnect_timeout(timeout)
    }

    /// Calls `connect(int, InetAddress, int) connect` with the specified timeout and the other values last passed to
    /// connect.
    pub fn reconnect_timeout(&self, timeout: i32) -> io::Result<()> {
        let (host, tcp, udp) = {
            let c = self.connect.lock().unwrap();
            (c.host, c.tcp_port, c.udp_port)
        };
        let Some(host) = host else { panic!("IllegalStateException: This client has never been connected.") };
        self.connect_ip(timeout, host, tcp, udp)
    }

    /// Reads or writes any pending data for this client. Multiple threads should not call this method at the same time.
    /// @param timeout Wait for up to the specified milliseconds for data to be ready to process. May be zero to return
    /// immediately if there is no data to process.
    pub fn update_timeout(&self, timeout: i32) -> Result<(), NetError> {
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
            self.is_closed.store(false, Ordering::SeqCst);
            for e in events.iter() {
                self.keep_alive();
                let ops = ready_ops(&e, false);
                if (ops & OP_READ) == OP_READ {
                    if e.key == self.tcp_key {
                        loop {
                            let Some(object) = self.connection.tcp.read_object()? else { break };
                            if !self.tcp_registered.get() {
                                if let Some(reg) = object.downcast_ref::<RegisterTCP>() {
                                    self.connection.id.store(reg.connection_id(), Ordering::SeqCst);
                                    let no_udp = self.connection.udp.read().unwrap().is_none();
                                    if no_udp {
                                        self.connection.set_connected(true);
                                    }
                                    self.tcp_registered.set(true);
                                    if no_udp {
                                        self.connection.notify_connected();
                                    }
                                }
                                continue;
                            }
                            let has_udp = self.connection.udp.read().unwrap().is_some();
                            if has_udp && !self.udp_registered.get() {
                                if object.is::<RegisterUDP>() {
                                    self.connection.set_connected(true);
                                    self.udp_registered.set(true);
                                    self.connection.notify_connected();
                                }
                                continue;
                            }
                            if !self.connection.is_connected() {
                                continue;
                            }
                            self.connection.notify_received(object);
                        }
                    } else {
                        let udp = self.connection.udp.read().unwrap().clone();
                        let Some(udp) = udp else { continue };
                        if udp.read_from_address()?.is_none() {
                            continue;
                        }
                        let Some(object) = udp.read_object()? else { continue };
                        self.connection.notify_received(object);
                    }
                }
                if (ops & OP_WRITE) == OP_WRITE && e.key == self.tcp_key {
                    self.connection.tcp.write_operation()?;
                }
            }
        }
        if self.connection.is_connected() {
            let time = current_time_millis();
            if self.connection.tcp.is_timed_out(time) {
                self.close();
            } else {
                self.keep_alive();
            }
            if self.connection.is_idle() {
                self.connection.notify_idle();
            }
        }
        Ok(())
    }

    fn keep_alive(&self) {
        if !self.connection.is_connected() {
            return;
        }
        let time = current_time_millis();
        if self.connection.tcp.needs_keep_alive(time) {
            self.connection.send_tcp(&KEEP_ALIVE);
        }
        let udp = self.connection.udp.read().unwrap().clone();
        if let Some(udp) = udp {
            if self.udp_registered.get() && udp.needs_keep_alive(time) {
                self.connection.send_udp(&KEEP_ALIVE);
            }
        }
    }

    pub fn handle_net_exception(&self, ex: ArcNetException) {
        let filter = self.net_exception_filter.lock().unwrap().clone();
        if filter.is_some_and(|ignored| ignored(&ex)) {
            return;
        }
        *self.connection.last_protocol_error.lock().unwrap() = ex.message.clone();
        self.close();
        panic!("{ex}");
    }

    /// Releases the resources used by this client, which may no longer be used.
    pub fn dispose(&self) -> io::Result<()> {
        self.close();
        Ok(())
    }

    /// An empty object will be sent if the UDP connection is inactive more than the specified milliseconds. Network
    /// hardware may keep a translation table of inside to outside IP addresses and a UDP keep alive keeps this table
    /// entry from expiring. Set to zero to disable. Defaults to 19000.
    pub fn set_keep_alive_udp(&self, keep_alive_millis: i32) {
        match &*self.connection.udp.read().unwrap() {
            None => panic!("IllegalStateException: Not connected via UDP."),
            Some(udp) => udp.keep_alive_millis.store(keep_alive_millis, Ordering::Relaxed),
        }
    }

    pub fn get_serialization(&self) -> Arc<dyn NetSerializer> {
        self.serialization.clone()
    }

    fn discover_data(&self) -> Vec<u8> {
        let mut data_buffer = ByteBuffer::allocate(64);
        self.serialization.write(&mut data_buffer, &DiscoverHost);
        data_buffer.flip();
        let mut data = vec![0u8; data_buffer.limit() as usize];
        data_buffer.get_bytes(&mut data);
        data
    }

    fn broadcast(&self, udp_port: i32, socket: &UdpSocket) -> io::Result<()> {
        let data = self.discover_data();
        for address in broadcast_addresses() {
            socket.send_to(&data, SocketAddr::new(IpAddr::V4(address), udp_port as u16))?;
        }
        Ok(())
    }

    /// Broadcasts a UDP message on the LAN and to the multicast group to discover any running servers. The handler gets
    /// every response; `done` runs once when the searches end.
    pub fn discover_hosts(&self, udp_port: i32, multicast_group: &str, multicast_port: i32, timeout_millis: i32, handler: Arc<dyn Fn(DatagramPacket) + Send + Sync>, done: Arc<dyn Fn() + Send + Sync>) {
        let is_done = Arc::new(Mutex::new(false));
        let finish = {
            let is_done = is_done.clone();
            let done = done.clone();
            move || {
                let mut d = is_done.lock().unwrap();
                if !*d {
                    *d = true;
                    done();
                }
            }
        };
        let me = self.me.upgrade().unwrap();
        let packets = self.discovery_packet.lock().unwrap().clone();

        let receive = move |socket: &UdpSocket, packets: &PacketProvider, handler: &Arc<dyn Fn(DatagramPacket) + Send + Sync>| -> io::Result<()> {
            socket.set_read_timeout(Some(Duration::from_millis(timeout_millis.max(1) as u64)))?;
            loop {
                let mut packet = packets();
                let (n, from) = socket.recv_from(&mut packet.data)?;
                packet.length = n as i32;
                packet.address = Some(super::udp_connection::normalize(from));
                handler(packet);
            }
        };

        {
            let (me, packets, handler, finish) = (me.clone(), packets.clone(), handler.clone(), finish.clone());
            std::thread::Builder::new()
                .name("Server Discovery".into())
                .spawn(move || {
                    let _ = (|| -> io::Result<()> {
                        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                        socket.set_broadcast(true)?;
                        me.broadcast(udp_port, &socket)?;
                        receive(&socket, &packets, &handler)
                    })();
                    finish();
                })
                .expect("OutOfMemoryError: unable to create native thread");
        }
        {
            let group = multicast_group.to_string();
            std::thread::Builder::new()
                .name("Server Discovery".into())
                .spawn(move || {
                    let _ = (|| -> io::Result<()> {
                        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
                        let data = me.discover_data();
                        socket.send_to(&data, SocketAddr::new(get_by_name(&group)?, multicast_port as u16))?;
                        receive(&socket, &packets, &handler)
                    })();
                    finish();
                })
                .expect("OutOfMemoryError: unable to create native thread");
        }
    }
}

/// The IPv4 broadcast addresses of the interfaces that are up.
#[cfg(unix)]
fn broadcast_addresses() -> Vec<Ipv4Addr> {
    let mut out = Vec::new();
    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifap) != 0 {
            return out;
        }
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            let up = ifa.ifa_flags & libc::IFF_UP as u32 != 0;
            let bcast = ifa.ifa_flags & libc::IFF_BROADCAST as u32 != 0;
            #[cfg(any(target_os = "linux", target_os = "android"))]
            let baddr = ifa.ifa_ifu;
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            let baddr = ifa.ifa_dstaddr;
            if up && bcast && !ifa.ifa_addr.is_null() && (*ifa.ifa_addr).sa_family as i32 == libc::AF_INET && !baddr.is_null() {
                let sin = &*(baddr as *const libc::sockaddr_in);
                out.push(Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)));
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(ifap);
    }
    out
}

#[cfg(not(unix))]
fn broadcast_addresses() -> Vec<Ipv4Addr> {
    vec![Ipv4Addr::BROADCAST]
}

/// The addresses of the network interfaces of this computer (`NetworkInterface.getByInetAddress(address) != null`).
#[cfg(unix)]
pub fn interface_addresses() -> Vec<IpAddr> {
    let mut out = Vec::new();
    unsafe {
        let mut ifap: *mut libc::ifaddrs = std::ptr::null_mut();
        if libc::getifaddrs(&mut ifap) != 0 {
            return out;
        }
        let mut cur = ifap;
        while !cur.is_null() {
            let ifa = &*cur;
            if !ifa.ifa_addr.is_null() {
                match (*ifa.ifa_addr).sa_family as i32 {
                    libc::AF_INET => out.push(IpAddr::V4(Ipv4Addr::from(u32::from_be((*(ifa.ifa_addr as *const libc::sockaddr_in)).sin_addr.s_addr)))),
                    libc::AF_INET6 => out.push(IpAddr::V6((*(ifa.ifa_addr as *const libc::sockaddr_in6)).sin6_addr.s6_addr.into())),
                    _ => {}
                }
            }
            cur = ifa.ifa_next;
        }
        libc::freeifaddrs(ifap);
    }
    out
}

#[cfg(not(unix))]
pub fn interface_addresses() -> Vec<IpAddr> {
    Vec::new()
}

impl EndPoint for Client {
    fn add_listener(&self, listener: NetListenerRef) {
        self.connection.add_listener(listener);
    }

    fn remove_listener(&self, listener: &NetListenerRef) {
        self.connection.remove_listener(listener);
    }

    fn run(&self) {
        self.shutdown.store(false, Ordering::SeqCst);
        while !self.shutdown.load(Ordering::SeqCst) {
            match self.update_timeout(250) {
                Ok(()) => {}
                Err(NetError::Io(_)) => self.close(),
                Err(NetError::Net(ex)) => self.handle_net_exception(ex),
            }
        }
    }

    fn start(&self) {
        // Try to let any previous update thread stop.
        let old = self.update_handle.lock().unwrap().take();
        if let Some(old) = old {
            self.shutdown.store(true, Ordering::SeqCst);
            let _ = old.join();
        }
        let me = self.me.upgrade().unwrap();
        let handle = std::thread::Builder::new()
            .name("Client".into())
            .spawn(move || me.run())
            .expect("OutOfMemoryError: unable to create native thread");
        *self.update_thread.lock().unwrap() = Some(handle.thread().id());
        *self.update_handle.lock().unwrap() = Some(handle);
    }

    fn stop(&self) {
        if self.shutdown.load(Ordering::SeqCst) {
            return;
        }
        self.close();
        self.shutdown.store(true, Ordering::SeqCst);
        self.selector.wakeup();
    }

    /// Closes any open connections.
    fn close(&self) {
        self.connection.close(DcReason::closed);
        drop(self.update_lock.lock().unwrap()); // Blocks to avoid a select while the selector is used to bind the server connection.
        // Select one last time to complete closing the socket.
        if !self.is_closed.swap(true, Ordering::SeqCst) {
            self.selector.wakeup();
        }
    }

    fn update(&self, timeout: i32) -> io::Result<()> {
        match self.update_timeout(timeout) {
            Ok(()) => Ok(()),
            Err(NetError::Io(e)) => Err(e),
            Err(NetError::Net(ex)) => panic!("{ex}"),
        }
    }

    fn get_update_thread(&self) -> Option<ThreadId> {
        *self.update_thread.lock().unwrap()
    }
}
