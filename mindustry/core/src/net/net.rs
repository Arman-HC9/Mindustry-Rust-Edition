// port of: Mindustry-160.8/core/src/mindustry/net/Net.java

//! Port notes: the packet registry is process-wide (the network thread creates packets): a `Mutex`, packet classes
//! are `TypeId`s. Listeners are keyed by the packet's `TypeId`. Incoming packets are `Box<dyn Packet>` (handled
//! once, mutably); outgoing ones `Arc<dyn Packet>` (one object sent to many connections).

use std::any::TypeId;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::rt::message_format::FmtArg;
use arc_core::rt::throwable::Throwable;
use arc_core::struct_::int_map::IntMap;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::game::event_type::ClientServerConnectEvent;
use crate::gen_::call::Call;
use crate::net::host::Host;
use crate::net::net_connection::NetConnection;
use crate::net::packet::{Packet, PRIORITY_HIGH, PRIORITY_LOW};
use crate::net::packets::{AssetRequirementStream, AssetStream, ConnectPacket, KickReason, StreamBegin, StreamChunk, TextureStream, WorldStream};
use crate::net::streamable::StreamBuilder;
use crate::net::validate_exception::ValidateException;
use crate::vars::Vars;

/// `Prov<? extends Packet>`
pub type PacketProv = fn() -> Box<dyn Packet>;

struct Registry {
    provs: Vec<PacketProv>,
    classes: Vec<TypeId>,
    to_id: HashMap<TypeId, i32>,
    asset_stream: i32,
    world_stream: i32,
    texture_stream: i32,
}

fn registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut r = Registry { provs: Vec::new(), classes: Vec::new(), to_id: HashMap::new(), asset_stream: 0, world_stream: 0, texture_stream: 0 };
        r.register(|| Box::new(StreamBegin::new()));
        r.register(|| Box::<StreamChunk>::default());
        r.world_stream = r.register(|| Box::<WorldStream>::default());
        r.register(|| Box::<ConnectPacket>::default());
        r.register(|| Box::<AssetRequirementStream>::default());
        r.asset_stream = r.register(|| Box::<AssetStream>::default());
        r.texture_stream = r.register(|| Box::<TextureStream>::default());

        // register generated packet classes
        crate::gen_::call::Call::register_packets_with(&mut |prov| r.register(prov));
        Mutex::new(r)
    })
}

impl Registry {
    fn register(&mut self, cons: PacketProv) -> i32 {
        let id = self.provs.len() as i32;
        self.provs.push(cons);
        let t = cons();
        let class = t.as_any().type_id();
        self.classes.push(class);
        self.to_id.insert(class, id);
        id
    }
}

/// `Cons<T>` of a client listener
pub type ClientListener = Rc<dyn Fn(&mut dyn Packet)>;
/// `Cons2<NetConnection, Object>` of a server listener
pub type ServerListener = Rc<dyn Fn(&Arc<dyn NetConnection>, &mut dyn Packet)>;
/// `ServerConnectFilter`: `boolean accept(String address)`
pub type ServerConnectFilter = Arc<dyn Fn(&str) -> bool + Send + Sync>;

/// Networking implementation.
pub trait NetProvider {
    /// Sends a packet to a specific list of clients.
    /// `sendAllServer(Object object, Iterable<NetConnection> connections, boolean reliable)`
    fn send_all_server_to(&self, object: Arc<dyn Packet>, connections: &[Arc<dyn NetConnection>], reliable: bool) {
        for con in connections {
            con.send(object.clone(), reliable);
        }
    }

    /// Sends a packet to all connected clients.
    /// `sendAllServer(Object object, boolean reliable)`
    fn send_all_server(&self, object: Arc<dyn Packet>, reliable: bool) {
        for con in self.get_connections() {
            con.send(object.clone(), reliable);
        }
    }

    /// Sends a packet to all connected clients, except the specified one.
    /// `sendExceptServer(NetConnection except, Object object, boolean reliable)`
    fn send_except_server(&self, except: &Arc<dyn NetConnection>, object: Arc<dyn Packet>, reliable: bool) {
        for con in self.get_connections() {
            if !Arc::ptr_eq(&con, except) {
                con.send(object.clone(), reliable);
            }
        }
    }

    /// Connect to a server.
    fn connect_client(&self, ip: &str, port: i32, success: Box<dyn FnOnce()>) -> std::io::Result<()>;

    /// Send an object to the server.
    fn send_client(&self, object: Arc<dyn Packet>, reliable: bool);

    /// Disconnect from the server.
    fn disconnect_client(&self);

    /// Discover servers. This should run the callback regardless of whether any servers are found. Should not block.
    /// Callback should be run on the main thread.
    fn discover_servers(&self, callback: Rc<dyn Fn(Host)>, done: Box<dyn FnOnce()>);

    /// Ping a host. If an error occurred, failed() should be called with the exception. This method should block.
    /// If the port is the default mindustry port (6567), SRV records are checked too.
    fn ping_host(&self, address: &str, port: i32, valid: Box<dyn FnOnce(Host) + Send>, failed: Box<dyn FnOnce(String) + Send>);

    /// Host a server at specified port.
    fn host_server(&self, port: i32) -> std::io::Result<()>;

    /// Return all connected users.
    fn get_connections(&self) -> Vec<Arc<dyn NetConnection>>;

    /// Close the server connection.
    fn close_server(&self);

    /// Close all connections.
    fn dispose(&self) {
        self.disconnect_client();
        self.close_server();
    }

    /// Sets a connection filter by IP address. If the filter returns `false`, the connection will be closed.
    fn set_connect_filter(&self, _connect_filter: Option<ServerConnectFilter>) {}

    fn get_connect_filter(&self) -> Option<ServerConnectFilter> {
        None
    }
}

/// `Net`
pub struct Net {
    server: bool,
    active: bool,
    client_loaded: bool,
    /// the id of the current stream in `streams`
    current_stream: Option<i32>,
    packet_queue: Vec<Box<dyn Packet>>,
    client_listeners: HashMap<TypeId, ClientListener>,
    server_listeners: HashMap<TypeId, ServerListener>,
    streams: IntMap<StreamBuilder>,
    provider: Box<dyn NetProvider>,
}

/// `net.server()` for the network threads (`Packet.allow(net.server())`).
pub static IS_SERVER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Net {
    fn set_server_flag(&mut self, value: bool) {
        self.server = value;
        IS_SERVER.store(value, std::sync::atomic::Ordering::Relaxed);
    }

    /// `packetIdAssetStream`
    pub fn packet_id_asset_stream() -> i32 {
        registry().lock().unwrap().asset_stream
    }

    /// `packetIdWorldStream`
    pub fn packet_id_world_stream() -> i32 {
        registry().lock().unwrap().world_stream
    }

    /// `packetIdTextureStream`
    pub fn packet_id_texture_stream() -> i32 {
        registry().lock().unwrap().texture_stream
    }

    /// Registers a new packet type for serialization.
    /// `registerPacket(Prov<T> cons)`
    pub fn register_packet(cons: PacketProv) -> i32 {
        registry().lock().unwrap().register(cons)
    }

    /// `getPacketClassId(Class<?> c)`
    pub fn get_packet_class_id(c: TypeId) -> i8 {
        *registry().lock().unwrap().to_id.get(&c).unwrap_or(&-1) as i8
    }

    /// `getPacketId(Packet packet)`
    pub fn get_packet_id(packet: &dyn Packet) -> i8 {
        let class = packet.as_any().type_id();
        match registry().lock().unwrap().to_id.get(&class) {
            Some(&id) => id as i8,
            None => panic!("ArcRuntimeException: Unknown packet type: {class:?}"),
        }
    }

    /// `newPacket(byte id)`
    pub fn new_packet(id: i8) -> Box<dyn Packet> {
        let prov = {
            let r = registry().lock().unwrap();
            *r.provs.get((id as u8) as usize).unwrap_or_else(|| panic!("IndexOutOfBoundsException: index {} size {}", id as u8, r.provs.len()))
        };
        prov()
    }

    /// `Net(NetProvider provider)`
    pub fn new(provider: Box<dyn NetProvider>) -> Net {
        // the static initializer runs with the class
        let _ = registry();
        Net {
            server: false,
            active: false,
            client_loaded: false,
            current_stream: None,
            packet_queue: Vec::new(),
            client_listeners: HashMap::new(),
            server_listeners: HashMap::new(),
            streams: IntMap::new(),
            provider,
        }
    }

    /// `handleException(Throwable e)`
    pub fn handle_exception(&mut self, e: Throwable) {
        let wrap = |message: &str, cause: Throwable| Throwable::new("java.io.IOException", Some(message)).with_cause(cause);
        let e = match e.class_name.as_str() {
            "arc.net.ArcNetException" => wrap("mismatch", e),
            "java.nio.channels.ClosedChannelException" => wrap("alreadyconnected", e),
            _ => e,
        };
        arc_core::rt::main_post::post(move || Vars::net().show_error(&e));
    }

    /// Display a network error. Call on the graphics thread.
    /// `showError(Throwable e)`
    pub fn show_error(&mut self, e: &Throwable) {
        if let Some(ui) = Vars::ui_opt().filter(|_| !Vars::headless()) {
            let class_of = |t: &Throwable| t.class_name.clone();
            let mut error = Strings::get_final_message(e).unwrap_or_default().to_lowercase();
            let type_ = class_of(Strings::get_final_cause(e)).to_lowercase();
            let mut is_error = false;

            let get = |key: &str| Core::bundle().get(key);
            if matches!(e.class_name.as_str(), "java.nio.BufferUnderflowException" | "java.nio.BufferOverflowException") || e.get_cause().is_some_and(|c| c.class_name == "java.io.EOFException") {
                error = get("error.io");
            } else if error == "mismatch" || e.class_name.ends_with("LZ4Exception") {
                error = get("error.mismatch");
            } else if error.contains("port out of range") || error.contains("invalid argument") || (error.contains("invalid") && error.contains("address")) || Strings::neat_error(e).contains("address associated") {
                error = get("error.invalidaddress");
            } else if error.contains("connection refused") || error.contains("route to host") || type_.contains("unknownhost") {
                error = get("error.unreachable");
            } else if type_.contains("timeout") {
                error = get("error.timedout");
            } else if error == "alreadyconnected" || error.contains("connection is closed") {
                error = get("error.alreadyconnected");
            } else if !error.is_empty() {
                error = get("error.any");
                is_error = true;
            }

            if is_error {
                ui.show_exception("@error.any", e.clone());
            } else {
                ui.show_text("", &Core::bundle().format("connectfail", &[FmtArg::Str(error)]));
            }
            if let Some(l) = ui.loadfrag.borrow().as_ref() {
                l.hide();
            }

            if self.client() {
                Vars::net_client().disconnect_quietly();
            }
        }

        Log::err("@", &[&e.stack_trace_string()]);
    }

    /// Sets the client loaded status, or whether it will receive normal packets from the server.
    /// `setClientLoaded(boolean loaded)`
    pub fn set_client_loaded(&mut self, loaded: bool) {
        self.client_loaded = loaded;

        let queue = std::mem::take(&mut self.packet_queue);
        if loaded {
            // handle all packets that were skipped while loading
            for p in queue {
                self.handle_client_received(p);
            }
        }
        // clear inbound packet queue
        self.packet_queue.clear();
    }

    /// `setClientConnected()`
    pub fn set_client_connected(&mut self) {
        self.active = true;
        self.set_server_flag(false);
    }

    /// Connect to an address.
    /// `connect(String ip, int port, Runnable success)`
    pub fn connect(&mut self, ip: &str, port: i32, success: Box<dyn FnOnce()>) {
        self.streams.clear();
        self.current_stream = None;

        let result = if !self.active {
            Events::fire(&ClientServerConnectEvent { ip: ip.to_string(), port });
            self.provider.connect_client(ip, port, success).map(|_| {
                self.active = true;
                self.set_server_flag(false);
            })
        } else {
            Err(std::io::Error::other("alreadyconnected"))
        };
        if let Err(e) = result {
            self.show_error(&Throwable::from(e));
        }
    }

    /// Host a server at an address.
    /// `host(int port)`
    pub fn host(&mut self, port: i32) -> std::io::Result<()> {
        self.provider.host_server(port)?;
        self.active = true;
        self.set_server_flag(true);

        Time::run_task(60.0, || Vars::platform().update_rpc());
        Ok(())
    }

    /// Closes the server.
    /// `closeServer()`
    pub fn close_server(&mut self) {
        for con in self.get_connections() {
            Call::kick_reason_con(&*con, KickReason::serverClose);
        }

        self.provider.close_server();
        self.set_server_flag(false);
        self.active = false;
    }

    /// `reset()`
    pub fn reset(&mut self) {
        self.close_server();
        if let Some(client) = Vars::net_client_opt() {
            client.disconnect_no_reset();
        }
    }

    /// `disconnect()`
    pub fn disconnect(&mut self) {
        if self.active && !self.server {
            Log::info("Disconnecting.", &[]);
        }
        self.provider.disconnect_client();
        self.set_server_flag(false);
        self.active = false;
        for stream in self.streams.values() {
            stream.close();
        }
        self.current_stream = None;
    }

    /// Starts discovering servers on a different thread. Callback is run on the main Arc thread.
    /// `discoverServers(Cons<Host> cons, Runnable done)`
    pub fn discover_servers(&self, cons: Rc<dyn Fn(Host)>, done: Box<dyn FnOnce()>) {
        self.provider.discover_servers(cons, done);
    }

    /// Returns a list of all connections IDs.
    /// `getConnections()`
    pub fn get_connections(&self) -> Vec<Arc<dyn NetConnection>> {
        self.provider.get_connections()
    }

    /// Send an object to all connected clients, or to the server if this is a client.
    /// `send(Object object, boolean reliable)`
    pub fn send(&self, object: Arc<dyn Packet>, reliable: bool) {
        if self.server {
            self.provider.send_all_server(object, reliable);
        } else {
            self.provider.send_client(object, reliable);
        }
    }

    /// Server bulk-send to several clients.
    /// `send(Object object, Iterable<NetConnection> connections, boolean reliable)`
    pub fn send_to(&self, object: Arc<dyn Packet>, connections: &[Arc<dyn NetConnection>], reliable: bool) {
        self.provider.send_all_server_to(object, connections, reliable);
    }

    /// Send an object to everyone EXCEPT a certain client. Server-side only.
    /// `sendExcept(NetConnection except, Object object, boolean reliable)`
    pub fn send_except(&self, except: &Arc<dyn NetConnection>, object: Arc<dyn Packet>, reliable: bool) {
        self.provider.send_except_server(except, object, reliable);
    }

    /// `getCurrentStream()`
    pub fn get_current_stream(&self) -> Option<&StreamBuilder> {
        self.current_stream.and_then(|id| self.streams.get(id))
    }

    /// Registers a client listener for when an object is received.
    /// `handleClient(Class<T> type, Cons<T> listener)`
    pub fn handle_client<T: Packet>(&mut self, listener: impl Fn(&mut T) + 'static) {
        self.client_listeners.insert(TypeId::of::<T>(), Rc::new(move |p: &mut dyn Packet| listener(p.as_any_mut().downcast_mut::<T>().unwrap())));
    }

    /// Registers a server listener for when an object is received.
    /// `handleServer(Class<T> type, Cons2<NetConnection, T> listener)`
    pub fn handle_server<T: Packet>(&mut self, listener: impl Fn(&Arc<dyn NetConnection>, &mut T) + 'static) {
        self.server_listeners.insert(TypeId::of::<T>(), Rc::new(move |c: &Arc<dyn NetConnection>, p: &mut dyn Packet| listener(c, p.as_any_mut().downcast_mut::<T>().unwrap())));
    }

    /// Call to handle a packet being received for the client.
    /// `handleClientReceived(Packet object)`
    pub fn handle_client_received(&mut self, mut object: Box<dyn Packet>) {
        if !object.allow(false) {
            return;
        }

        object.handled();

        if let Some(b) = object.as_any_mut().downcast_mut::<StreamBegin>() {
            let incremental = Net::new_packet(b.type_).stream_incremental().unwrap_or_else(|| panic!("ClassCastException: packet {} is not a Streamable", b.type_));
            let builder = StreamBuilder::new(b, incremental);
            b.incremental_stream = builder.incremental_stream.clone();
            self.current_stream = Some(b.id);
            self.streams.put(b.id, builder);

            if let Some(l) = self.client_listeners.get(&TypeId::of::<StreamBegin>()).cloned() {
                l(&mut *object);
            }
        } else if let Some(c) = object.as_any().downcast_ref::<StreamChunk>() {
            let Some(builder) = self.streams.get_mut(c.id) else {
                panic!("RuntimeException: Received stream chunk without a StreamBegin beforehand!");
            };
            builder.add(&c.data);

            if let Some(ui) = Vars::ui_opt() {
                if let Some(l) = ui.loadfrag.borrow().as_ref().filter(|l| l.showing_progress()) {
                    l.set_progress(builder.progress());
                    l.snap_progress();
                }
            }

            if let Some(client) = Vars::net_client_opt() {
                client.reset_timeout();
            }

            if builder.is_done() {
                let id = builder.id;
                let builder = self.streams.remove(id).unwrap();
                // incremental streams don't send an event as the data gets handled as it comes in
                if !builder.incremental {
                    self.handle_client_received(builder.build());
                    self.current_stream = None;
                } else if let Some(s) = &builder.incremental_stream {
                    s.finish();
                }
            }
        } else {
            let p = object.get_priority();

            if self.client_loaded || p == PRIORITY_HIGH {
                let listener = self.client_listeners.get(&object.as_any().type_id()).cloned();
                if let Some(l) = listener {
                    l(&mut *object);
                } else {
                    object.handle_client();
                }
            } else if p != PRIORITY_LOW {
                self.packet_queue.push(object);
            }
        }
    }

    /// Call to handle a packet being received for the server.
    /// `handleServerReceived(NetConnection connection, Packet object)`
    pub fn handle_server_received(&mut self, connection: &Arc<dyn NetConnection>, mut object: Box<dyn Packet>) {
        if !object.allow(true) {
            return;
        }

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if connection.data().has_connected || object.get_priority() == PRIORITY_HIGH {
                object.handled();

                // handle object normally
                let listener = self.server_listeners.get(&object.as_any().type_id()).cloned();
                if let Some(l) = listener {
                    l(connection, &mut *object);
                } else {
                    object.handle_server(connection);
                }
            }
        }));
        if let Err(e) = result {
            match e.downcast_ref::<ValidateException>() {
                // ignore invalid actions
                Some(v) => Log::debug("Validation failed for '@': @", &[&v.player.borrow().as_ref().map_or_else(|| "null".into(), |p| p.name()), &v.message]),
                // rethrow if not ValidateException
                None => std::panic::resume_unwind(e),
            }
        }
    }

    /// Sets a connection filter by IP address. If the filter returns `false`, the connection will be closed. Server only.
    /// `setConnectFilter(@Nullable ServerConnectFilter filter)`
    pub fn set_connect_filter(&self, filter: Option<ServerConnectFilter>) {
        self.provider.set_connect_filter(filter);
    }

    /// `getConnectFilter()`
    pub fn get_connect_filter(&self) -> Option<ServerConnectFilter> {
        self.provider.get_connect_filter()
    }

    /// Pings a host in a pooled thread. If an error occurred, failed() should be called with the exception.
    /// If the port is the default mindustry port, SRV records are checked too.
    /// `pingHost(String address, int port, Cons<Host> valid, Cons<Exception> failed)`
    pub fn ping_host(&self, address: &str, port: i32, valid: Box<dyn FnOnce(Host) + Send>, failed: Box<dyn FnOnce(String) + Send>) {
        self.provider.ping_host(address, port, valid, failed);
    }

    /// Whether the net is active, e.g. whether this is a multiplayer game.
    pub fn active(&self) -> bool {
        self.active
    }

    /// Whether this is a server or not.
    pub fn server(&self) -> bool {
        self.server && self.active
    }

    /// Whether this is a client or not.
    pub fn client(&self) -> bool {
        !self.server && self.active
    }

    /// `dispose()`
    pub fn dispose(&mut self) {
        self.provider.dispose();
        self.set_server_flag(false);
        self.active = false;
    }
}
