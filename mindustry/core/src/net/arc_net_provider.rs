// port of: Mindustry-160.8/core/src/mindustry/net/ArcNetProvider.java

//! Port notes: packets cross threads as [`SentPacket`] (an `Arc<dyn Packet>`; packets are written, never mutated, by the
//! network thread) and [`ReceivedPacket`] (a packet read by the network thread and taken by the main thread). The
//! framing is the Java one: `[id][length u16][compression][data]`, LZ4 block compression above 36 bytes (`lz4_flex`
//! output differs from `LZ4Compressor.fastCompressor` but decodes the same).

use std::any::Any;
use std::io::Cursor;
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use arc_core::core::Core;
use arc_core::rt::throwable::Throwable;
use arc_core::events::Events;
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::rt::nio::ByteBuffer;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::log::Log;
use arc_core::util::ratekeeper::Ratekeeper;
use arc_core::util::time::Time;
use arc_ext_arcnet::net::arc_net::ArcNet;
use arc_ext_arcnet::net::client::Client;
use arc_ext_arcnet::net::connection::Connection;
use arc_ext_arcnet::net::dc_reason::DcReason;
use arc_ext_arcnet::net::dns::arc_dns::ArcDns;
use arc_ext_arcnet::net::end_point::EndPoint;
use arc_ext_arcnet::net::framework_message::{DiscoverHost, KeepAlive, Ping, RegisterTCP, RegisterUDP, DISCOVER_HOST, KEEP_ALIVE};
use arc_ext_arcnet::net::net_listener::{NetListener, NetListenerRef};
use arc_ext_arcnet::net::net_serializer::{NetObject, NetSerializer};
use arc_ext_arcnet::net::server::Server;
use arc_ext_arcnet::net::server_discovery_handler::{ReponseHandler, ServerDiscoveryHandler};
use arc_ext_arcnet::net::tcp_idle_sender::{IdleSource, TcpIdleSender};

use crate::game::event_type::Trigger;
use crate::net::administration::Config;
use crate::net::host::Host;
use crate::net::net::{Net, NetProvider, ServerConnectFilter, IS_SERVER};
use crate::net::net_connection::{NetConnection, NetConnectionBase};
use crate::net::network_io::NetworkIO;
use crate::net::packet::Packet;
use crate::net::packets::{Connect, Disconnect, StreamBegin, StreamChunk};
use crate::vars::Vars;

pub const CLIENT_READ_BUFFER_SIZE: i32 = 25_000;

/// An object sent over a connection: the network thread only calls `write` on the packet.
pub struct SentPacket(pub Arc<dyn Packet>);

// SAFETY: the packet is only written (by the network thread) while the sender no longer changes it.
unsafe impl Sync for SentPacket {}
unsafe impl Send for SentPacket {}

/// A packet read by the network thread, taken by the main thread.
pub struct ReceivedPacket(pub Mutex<Option<Box<dyn Packet>>>);

impl ReceivedPacket {
    fn take(&self) -> Option<Box<dyn Packet>> {
        self.0.lock().unwrap().take()
    }
}

/// `ArcNetProvider.PacketSerializer`
pub struct PacketSerializer;

impl PacketSerializer {
    /// `writeFramework(ByteBuffer buffer, FrameworkMessage message)`
    pub fn write_framework(buffer: &mut ByteBuffer, message: &(dyn Any + Send + Sync)) {
        if let Some(p) = message.downcast_ref::<Ping>() {
            buffer.put(0);
            buffer.put_int(p.id());
            buffer.put(if p.is_reply() { 1 } else { 0 });
        } else if message.is::<DiscoverHost>() {
            buffer.put(1);
        } else if message.is::<KeepAlive>() {
            buffer.put(2);
        } else if let Some(p) = message.downcast_ref::<RegisterUDP>() {
            buffer.put(3);
            buffer.put_int(p.connection_id());
        } else if let Some(p) = message.downcast_ref::<RegisterTCP>() {
            buffer.put(4);
            buffer.put_int(p.connection_id());
        }
    }

    /// `readFramework(ByteBuffer buffer)`
    pub fn read_framework(buffer: &mut ByteBuffer) -> NetObject {
        let id = buffer.get();

        match id {
            0 => {
                let pid = buffer.get_int();
                let is_reply = buffer.get() == 1;
                Arc::new(Ping::new(pid, is_reply))
            }
            1 => Arc::new(DiscoverHost),
            2 => Arc::new(KeepAlive),
            3 => Arc::new(RegisterUDP::new(buffer.get_int())),
            4 => Arc::new(RegisterTCP::new(buffer.get_int())),
            _ => panic!("RuntimeException: Unknown framework message!"),
        }
    }
}

impl NetSerializer for PacketSerializer {
    fn read(&self, buffer: &mut ByteBuffer) -> Option<NetObject> {
        // fixes invalid 0-length packets on some servers
        if buffer.limit() == 0 {
            return None;
        }

        let id = buffer.get();
        if id == -2 {
            Some(Self::read_framework(buffer))
        } else {
            // read length int, followed by compressed lz4 data
            let mut packet = Net::new_packet(id);
            if !packet.allow(IS_SERVER.load(Ordering::Relaxed)) {
                panic!("RuntimeException: Invalid packet type for endpoint: {:?}", packet.as_any().type_id());
            }
            let length = (buffer.get_short() as i32 & 0xffff) as usize;
            let compression = buffer.get();

            let data = if compression == 0 {
                // no compression, copy over buffer
                let mut data = vec![0u8; length];
                buffer.get_bytes(&mut data);
                data
            } else {
                // decompress otherwise
                let compressed_length = (buffer.limit() - buffer.position()) as usize;
                let pos = buffer.position() as usize;
                let src = &buffer.as_slice()[pos..pos + compressed_length];
                let mut data = vec![0u8; length];
                let n = lz4_flex::block::decompress_into(src, &mut data).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
                if n != length {
                    panic!("RuntimeException: LZ4 length mismatch: {n} != {length}");
                }
                // move buffer forward based on bytes read by decompressor
                buffer.set_position(buffer.position() + compressed_length as i32);
                data
            };

            let mut cursor = Cursor::new(data);
            {
                let mut reads = Reads::new(DataInputStream::new(&mut cursor));
                packet.read_length(&mut reads, length as i32);
            }
            if compression == 0 {
                // (Java moves the buffer by the bytes the packet read; `get_bytes` already moved it by `length`)
                let consumed = cursor.position() as i32;
                if consumed < length as i32 {
                    buffer.set_position(buffer.position() - (length as i32 - consumed));
                }
            }

            Some(Arc::new(ReceivedPacket(Mutex::new(Some(packet)))))
        }
    }

    fn write(&self, buffer: &mut ByteBuffer, o: &(dyn Any + Send + Sync)) {
        let Some(sent) = o.downcast_ref::<SentPacket>() else {
            // framework messages
            buffer.put(-2); // code for framework message
            Self::write_framework(buffer, o);
            return;
        };
        let pack = &sent.0;
        let id = Net::get_packet_id(&**pack);
        buffer.put(id);

        let mut temp: Vec<u8> = Vec::new();
        {
            let mut writes = Writes::new(DataOutputStream::new(&mut temp));
            pack.write(&mut writes);
        }
        if temp.len() > 32768 {
            panic!("BufferOverflowException");
        }

        let length = temp.len() as i16;

        // write length, uncompressed
        buffer.put_short(length);

        // don't bother with small packets
        if length < 36 || pack.as_any().is::<StreamChunk>() {
            // write direct contents...
            buffer.put(0); // 0 = no compression
            buffer.put_bytes(&temp);
        } else {
            buffer.put(1); // 1 = compression
            // write compressed data
            let pos = buffer.position() as usize;
            let remaining = buffer.remaining() as usize;
            let out = &mut buffer.as_mut_slice()[pos..pos + remaining];
            let written = lz4_flex::block::compress_into(&temp, out).unwrap_or_else(|_| panic!("BufferOverflowException"));
            // skip to indicate the written, compressed data
            buffer.set_position(buffer.position() + written as i32);
        }
    }
}

/// `ArcNetProvider.ArcConnection`
pub struct ArcConnection {
    base: NetConnectionBase,
    pub connection: Arc<Connection>,
    last_error_time: AtomicI64,
    connections: Weak<Mutex<Vec<Arc<ArcConnection>>>>,
    me: Weak<ArcConnection>,
}

impl ArcConnection {
    /// `ArcConnection(String address, Connection connection)`
    fn new(address: String, connection: Arc<Connection>, connections: Weak<Mutex<Vec<Arc<ArcConnection>>>>) -> Arc<ArcConnection> {
        Arc::new_cyclic(|me| ArcConnection { base: NetConnectionBase::new(address), connection, last_error_time: AtomicI64::new(0), connections, me: me.clone() })
    }
}

/// The streaming of a `Streamable` (`InputStreamSender`): a `StreamBegin` when the connection first becomes idle,
/// then chunks of 1024 bytes as it stays idle.
struct StreamSender {
    connection: Arc<Connection>,
    type_id: i8,
    data: Mutex<Cursor<Vec<u8>>>,
    id: AtomicI32,
}

impl IdleSource for StreamSender {
    fn start(&self) {
        // send an object so the receiving side knows how to handle the following chunks
        let mut begin = StreamBegin::new();
        begin.total = self.data.lock().unwrap().get_ref().len() as i32;
        begin.type_ = self.type_id;
        self.id.store(begin.id, Ordering::Relaxed);
        self.connection.send_tcp(&SentPacket(Arc::new(begin)));
    }

    fn next(&self) -> Option<NetObject> {
        use std::io::Read;
        let mut data = self.data.lock().unwrap();
        let mut chunk = vec![0u8; 1024];
        let mut total = 0;
        while total < chunk.len() {
            let count = data.read(&mut chunk[total..]).unwrap_or_else(|e| panic!("ArcNetException: {e}"));
            if count == 0 {
                break;
            }
            total += count;
        }
        if total == 0 {
            return None;
        }
        chunk.truncate(total);
        // wrap the byte[] with an object so the receiving side knows how to handle it.
        let packet = StreamChunk { id: self.id.load(Ordering::Relaxed), data: chunk };
        Some(Arc::new(SentPacket(Arc::new(packet))))
    }
}

impl NetConnection for ArcConnection {
    fn base(&self) -> &NetConnectionBase {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn is_connected(&self) -> bool {
        self.connection.is_connected()
    }

    fn blacklist(&self) {
        // Blacklist TCP address
        Vars::net_server_admins().blacklist_dos(&self.base.address);
        // Blacklist UDP address
        if let Some(address) = self.connection.get_remote_address_udp() {
            Vars::net_server_admins().blacklist_dos(&address.ip().to_string());
        }
    }

    fn send_stream_data(&self, type_id: i8, data: Vec<u8>) {
        // listeners are processed in the order they're added and each reads into the buffer greedily before the next gets a turn,
        // so concurrent streams are sent in FIFO order
        let sender = TcpIdleSender::new(StreamSender { connection: self.connection.clone(), type_id, data: Mutex::new(Cursor::new(data)), id: AtomicI32::new(0) });
        let listener: NetListenerRef = sender;
        self.connection.add_listener(listener);
    }

    fn send(&self, object: Arc<dyn Packet>, reliable: bool) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if self.connection.is_connected() {
                if reliable {
                    self.connection.send_tcp(&SentPacket(object));
                } else {
                    self.connection.send_udp(&SentPacket(object));
                }
            }
        }));
        if let Err(e) = result {
            Log::err("Error sending packet. Disconnecting invalid client!", &[]);
            Log::err("@", &[&arc_ext_arcnet::net::tcp_connection::panic_message(&*e)]);
            self.connection.close(DcReason::error);

            if let (Some(list), Some(me)) = (self.connections.upgrade(), self.me.upgrade()) {
                list.lock().unwrap().retain(|c| !Arc::ptr_eq(c, &me));
            }
        }
    }

    fn close(&self) {
        if self.connection.is_connected() {
            self.connection.close(DcReason::closed);
        }
    }
}

/// `ArcNetProvider`
pub struct ArcNetProvider {
    client: Arc<Client>,
    server: Arc<Server>,
    connections: Arc<Mutex<Vec<Arc<ArcConnection>>>>,
    server_thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    client_udp_error_rate: Arc<Mutex<Ratekeeper>>,
}

/// Runs `f` on the main thread (`Core.app.post`).
fn post(f: impl FnOnce() + Send + 'static) {
    Core::app_post(Box::new(f));
}

impl ArcNetProvider {
    /// `ArcNetProvider()`
    pub fn new() -> ArcNetProvider {
        ArcNet::set_error_handler(Arc::new(|e: &dyn std::error::Error| {
            if Log::level() == arc_core::util::log::LogLevel::debug {
                let message = e.to_string();
                // "connection is closed" is a pointless annoying error that should not be logged
                if message != "Connection is closed." {
                    Log::debug(&message, &[]);
                }
            }
        }));

        // fetch this in the main thread to prevent threading issues
        let player_limit_cache = Arc::new(AtomicI32::new(0));
        let packet_spam_limit = Arc::new(AtomicI32::new(0));
        {
            let (a, b) = (player_limit_cache.clone(), packet_spam_limit.clone());
            Events::run(Trigger::update, move || {
                a.store(Vars::net_server_admins().get_player_limit(), Ordering::Relaxed);
                b.store(Config::packet_spam_limit().num(), Ordering::Relaxed);
            });
        }

        let connections: Arc<Mutex<Vec<Arc<ArcConnection>>>> = Arc::new(Mutex::new(Vec::new()));

        let client = Client::new(16384, CLIENT_READ_BUFFER_SIZE, Arc::new(PacketSerializer));
        client.set_discovery_packet(Arc::new(|| arc_ext_arcnet::net::client_discovery_handler::DatagramPacket::new(512)));
        client.add_listener(Arc::new(ClientListener));
        let client_udp_error_rate = Arc::new(Mutex::new(Ratekeeper::new()));
        {
            // allow occasional UDP network errors (once connected)
            let rate = client_udp_error_rate.clone();
            let connection = client.connection().clone();
            client.set_net_exception_filter(Arc::new(move |e| {
                let ignored = connection.is_connected() && e.message.as_ref().is_some_and(|m| m.contains("UDP deserialization")) && rate.lock().unwrap().allow(5000, 5);
                if ignored {
                    Log::err("UDP network error: @", &[&e]);
                }
                ignored
            }));
        }

        // include extra 16kb headroom for when the write buffer is full
        let server = Server::new(CLIENT_READ_BUFFER_SIZE + 16_000, 16384, Arc::new(PacketSerializer));
        server.set_multicast(Vars::multicastGroup, Vars::multicastPort);
        server.set_discovery_handler(Arc::new(DiscoveryHandler));
        server.add_listener(Arc::new(ServerListener {
            connections: connections.clone(),
            server: Arc::downgrade(&server),
            player_limit_cache,
            packet_spam_limit,
        }));

        ArcNetProvider { client, server, connections, server_thread: Mutex::new(None), client_udp_error_rate }
    }

    /// `isLocal(InetAddress addr)`
    fn is_local(addr: std::net::IpAddr) -> bool {
        addr.is_unspecified() || addr.is_loopback() || arc_ext_arcnet::net::client::interface_addresses().contains(&addr)
    }

    /// `pingHostImpl(String address, int port)`
    fn ping_host_impl(address: &str, port: i32) -> std::io::Result<Host> {
        use std::net::ToSocketAddrs;
        let socket = std::net::UdpSocket::bind("0.0.0.0:0")?;
        let time = Time::millis();

        let target = (address, port as u16).to_socket_addrs()?.next().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "unknown host"))?;
        socket.send_to(&[0xfe, 1], target)?;
        socket.set_read_timeout(Some(std::time::Duration::from_millis(2000)))?;

        let mut data = vec![0u8; 512];
        let (n, from) = socket.recv_from(&mut data)?;
        let _ = n;

        let mut buffer = ByteBuffer::wrap(data);
        let mut host = NetworkIO::read_server_data(Time::time_since_millis(time) as i32, &from.ip().to_string(), &mut buffer);
        host.port = port;
        Ok(host)
    }
}

impl Default for ArcNetProvider {
    fn default() -> Self {
        Self::new()
    }
}

struct ClientListener;

impl NetListener for ClientListener {
    fn connected(&self, connection: &Arc<Connection>) {
        let c = Connect { address_tcp: connection.get_remote_address_tcp().map(|a| a.to_string()) };

        post(move || Vars::net().handle_client_received(Box::new(c)));
    }

    fn disconnected(&self, connection: &Arc<Connection>, reason: DcReason) {
        if connection.get_last_protocol_error().is_some() {
            post(|| Vars::net_client().set_quiet());
        }

        let c = Disconnect { reason: Some(reason.to_string()) };
        post(move || Vars::net().handle_client_received(Box::new(c)));
    }

    fn received(&self, _connection: &Arc<Connection>, object: NetObject) {
        let Some(p) = object.downcast_ref::<ReceivedPacket>().and_then(|r| r.take()) else { return };

        post(move || {
            if let Err(e) = arc_core::rt::throwable::try_catch(|| Vars::net().handle_client_received(p)) {
                Vars::net().handle_exception(e);
            }
        });
    }
}

struct DiscoveryHandler;

impl ServerDiscoveryHandler for DiscoveryHandler {
    fn on_discover_received(&self, _address: std::net::IpAddr, handler: ReponseHandler<'_>) -> std::io::Result<()> {
        let mut buffer = NetworkIO::write_server_data();
        let length = buffer.position();
        buffer.set_position(0);
        buffer.set_limit(length);
        handler(&mut buffer)
    }
}

struct ServerListener {
    connections: Arc<Mutex<Vec<Arc<ArcConnection>>>>,
    server: Weak<Server>,
    player_limit_cache: Arc<AtomicI32>,
    packet_spam_limit: Arc<AtomicI32>,
}

impl ServerListener {
    fn arc_connection(connection: &Arc<Connection>) -> Option<Arc<ArcConnection>> {
        connection.get_arbitrary_data().and_then(|d| d.downcast::<ArcConnection>().ok())
    }
}

impl NetListener for ServerListener {
    fn connected(&self, connection: &Arc<Connection>) {
        let ip = connection.get_remote_address_tcp().map(|a| a.ip().to_string()).unwrap_or_default();

        // kill connections above the limit to prevent spam
        let limit = self.player_limit_cache.load(Ordering::Relaxed);
        let count = self.server.upgrade().map_or(0, |s| s.get_connections().len() as i32);
        if (limit > 0 && count > limit) || crate::net::administration::dos_blacklist().lock().unwrap().contains(&ip) {
            Log::info("Closing connection @ - IP marked as a potential DOS attack.", &[&ip]);

            connection.close(DcReason::closed);
            return;
        }

        let kn = ArcConnection::new(ip.clone(), connection.clone(), Arc::downgrade(&self.connections));

        let c = Connect { address_tcp: Some(ip.clone()) };

        Log::debug("&bReceived connection: @", &[&ip]);

        connection.set_arbitrary_data(Some(kn.clone()));
        self.connections.lock().unwrap().push(kn.clone());
        post(move || {
            let con: Arc<dyn NetConnection> = kn;
            Vars::net().handle_server_received(&con, Box::new(c));
        });
    }

    fn disconnected(&self, connection: &Arc<Connection>, reason: DcReason) {
        let Some(k) = Self::arc_connection(connection) else { return };

        let c = Disconnect { reason: Some(reason.to_string()) };
        let connections = self.connections.clone();

        post(move || {
            let con: Arc<dyn NetConnection> = k.clone();
            Vars::net().handle_server_received(&con, Box::new(c));
            connections.lock().unwrap().retain(|x| !Arc::ptr_eq(x, &k));
        });
    }

    fn received(&self, connection: &Arc<Connection>, object: NetObject) {
        let Some(k) = Self::arc_connection(connection) else { return };

        let limit = self.packet_spam_limit.load(Ordering::Relaxed);
        if limit > 0 && !k.base.packet_rate.lock().unwrap().allow(3000, limit) {
            Log::warn("Blacklisting IP '@' as potential DOS attack - packet spam.", &[&k.base.address]);
            connection.close(DcReason::closed);
            crate::net::administration::dos_blacklist().lock().unwrap().insert(k.base.address.clone());
            if let Some(a) = connection.get_remote_address_udp() {
                crate::net::administration::dos_blacklist().lock().unwrap().insert(a.ip().to_string());
            }
            return;
        }

        let Some(pack) = object.downcast_ref::<ReceivedPacket>().and_then(|r| r.take()) else { return };

        post(move || {
            let con: Arc<dyn NetConnection> = k.clone();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Vars::net().handle_server_received(&con, pack)));
            if let Err(e) = result {
                let time = Time::millis();
                let uuid = con.data().uuid.clone();
                // only kick due to errors if there are two within a short span of time
                if Time::time_since_millis(k.last_error_time.load(Ordering::Relaxed)) < 2000 {
                    k.connection.close(DcReason::error);
                    Log::err("Closing connection due to error: @ / @", &[&k.base.address, &uuid]);
                } else {
                    k.last_error_time.store(time, Ordering::Relaxed);
                    Log::err("Error reading packet from connection: @ / @", &[&k.base.address, &uuid]);
                }
                Log::err("@", &[&arc_ext_arcnet::net::tcp_connection::panic_message(&*e)]);
            }
        });
    }
}

impl NetProvider for ArcNetProvider {
    fn set_connect_filter(&self, connect_filter: Option<ServerConnectFilter>) {
        self.server.set_connect_filter(connect_filter.map(|f| {
            let filter: Arc<dyn arc_ext_arcnet::net::server::ServerConnectFilter> = Arc::new(move |a: &str| f(a));
            filter
        }));
    }

    fn get_connect_filter(&self) -> Option<ServerConnectFilter> {
        self.server.get_connect_filter().map(|f| {
            let filter: ServerConnectFilter = Arc::new(move |a: &str| f.accept(a));
            filter
        })
    }

    fn connect_client(&self, ip: &str, port: i32, success: Box<dyn FnOnce()>) -> std::io::Result<()> {
        self.client_udp_error_rate.lock().unwrap().reset();

        let client = self.client.clone();
        let ip = ip.to_string();
        // (runs on the main thread: everything that it uses belongs to it)
        let success = arc_core::rt::main_post::remote_once(success);
        arc_core::rt::concurrent::start_thread(None, move || {
            // just in case
            client.stop();

            let runner = client.clone();
            arc_core::rt::concurrent::start_thread(Some("Net Client"), move || {
                if let Err(e) = arc_core::rt::throwable::try_catch(|| runner.run()) {
                    if !e.class_name.ends_with("ClosedSelectorException") {
                        post(move || Vars::net().handle_exception(e));
                    }
                }
            });

            let result = arc_core::rt::throwable::try_catch(|| client.connect_host_udp(5000, &ip, port, port)).and_then(|r| r.map_err(Throwable::from));
            match result {
                Ok(()) => success.send(()),
                Err(e) => post(move || {
                    if Vars::net_client().is_connecting() {
                        Vars::net().handle_exception(e);
                    }
                }),
            }
        });
        Ok(())
    }

    fn disconnect_client(&self) {
        self.client_udp_error_rate.lock().unwrap().reset();
        self.client.close();
    }

    fn send_client(&self, object: Arc<dyn Packet>, reliable: bool) {
        // sending things can cause an under/overflow, catch it and disconnect instead of crashing
        let result = arc_core::rt::throwable::try_catch(|| {
            if reliable {
                self.client.send_tcp(&SentPacket(object));
            } else {
                self.client.send_udp(&SentPacket(object));
            }
        });
        if let Err(e) = result {
            Vars::net().show_error(&e);
        }
    }

    fn ping_host(&self, address: &str, port: i32, valid: Box<dyn FnOnce(Host) + Send>, failed: Box<dyn FnOnce(String) + Send>) {
        match Self::ping_host_impl(address, port) {
            Ok(host) => post(move || valid(host)),
            Err(e) => {
                if port == Vars::port {
                    for record in ArcDns::get_srv_records(&format!("_mindustry._tcp.{address}")) {
                        if let Ok(host) = Self::ping_host_impl(&record.target, record.port) {
                            post(move || valid(host));
                            return;
                        }
                    }
                }
                let message = e.to_string();
                post(move || failed(message));
            }
        }
    }

    fn discover_servers(&self, callback: std::rc::Rc<dyn Fn(Host)>, done: Box<dyn FnOnce()>) {
        // `callback` and `done` run on the main thread: they travel through the main-thread post registry
        let found: Arc<Mutex<Vec<std::net::IpAddr>>> = Arc::new(Mutex::new(Vec::new()));
        let time = Time::millis();
        let cb_post = arc_core::rt::main_post::remote(move |host: Host| callback(host));
        let done_post = arc_core::rt::main_post::remote_once(done);

        self.client.discover_hosts(
            Vars::port,
            Vars::multicastGroup,
            Vars::multicastPort,
            3000,
            Arc::new(move |packet| {
                let mut found = found.lock().unwrap();
                let Some(from) = packet.address else { return };
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if found.iter().any(|a| *a == from.ip() || (Self::is_local(*a) && Self::is_local(from.ip()))) {
                        return;
                    }
                    let mut buffer = ByteBuffer::wrap(packet.data.clone());
                    let host = NetworkIO::read_server_data(Time::time_since_millis(time) as i32, &from.ip().to_string(), &mut buffer);
                    cb_post.send(host);
                    found.push(from.ip());
                }));
                if let Err(e) = result {
                    // don't crash when there's an error pinging a server or parsing data
                    Log::err("@", &[&arc_ext_arcnet::net::tcp_connection::panic_message(&*e)]);
                }
            }),
            Arc::new(move || done_post.send(())),
        );
    }

    fn dispose(&self) {
        self.disconnect_client();
        self.close_server();
        let _ = self.client.dispose();
    }

    fn get_connections(&self) -> Vec<Arc<dyn NetConnection>> {
        self.connections.lock().unwrap().iter().map(|c| c.clone() as Arc<dyn NetConnection>).collect()
    }

    fn send_all_server_to(&self, object: Arc<dyn Packet>, connections: &[Arc<dyn NetConnection>], reliable: bool) {
        // build up list of underlying arcnet connections for faster bulk transfer
        let cons: Vec<Arc<Connection>> = connections
            .iter()
            .filter_map(|c| c.as_any().downcast_ref::<ArcConnection>().map(|ac| ac.connection.clone()))
            .collect();

        let object = SentPacket(object);
        if reliable {
            self.server.send_to_all_tcp_of(&object, &cons);
        } else {
            self.server.send_to_all_udp_of(&object, &cons);
        }
    }

    fn send_all_server(&self, object: Arc<dyn Packet>, reliable: bool) {
        let object = SentPacket(object);
        if reliable {
            self.server.send_to_all_tcp(&object);
        } else {
            self.server.send_to_all_udp(&object);
        }
    }

    fn send_except_server(&self, except: &Arc<dyn NetConnection>, object: Arc<dyn Packet>, reliable: bool) {
        let Some(con) = except.as_any().downcast_ref::<ArcConnection>() else {
            for con in self.get_connections() {
                if !Arc::ptr_eq(&con, except) {
                    con.send(object.clone(), reliable);
                }
            }
            return;
        };

        let object = SentPacket(object);
        if reliable {
            self.server.send_to_all_except_tcp(con.connection.get_id(), &object);
        } else {
            self.server.send_to_all_except_udp(con.connection.get_id(), &object);
        }
    }

    fn host_server(&self, port: i32) -> std::io::Result<()> {
        self.connections.lock().unwrap().clear();
        self.server.bind_udp(port, port)?;

        let server = self.server.clone();
        let handle = std::thread::Builder::new().name("Net Server".into()).spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| server.run()));
            if let Err(e) = result {
                let message = arc_ext_arcnet::net::tcp_connection::panic_message(&*e);
                if !message.contains("ClosedSelectorException") {
                    Log::err("@", &[&message]);
                }
            }
        })?;
        *self.server_thread.lock().unwrap() = Some(handle);
        Ok(())
    }

    fn close_server(&self) {
        self.connections.lock().unwrap().clear();
        let server = self.server.clone();
        // `mainExecutor.submit(server::stop)`
        std::thread::spawn(move || server.stop());
    }
}

#[allow(dead_code)]
fn _statics() -> (&'static KeepAlive, &'static DiscoverHost) {
    (&KEEP_ALIVE, &DISCOVER_HOST)
}
