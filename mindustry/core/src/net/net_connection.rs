// port of: Mindustry-160.8/core/src/mindustry/net/NetConnection.java

//! Port notes: a connection is created by the network thread and used by the main thread, so it is an
//! `Arc<dyn NetConnection>` (`Send + Sync`). Its Java fields only touched by the main thread live in a
//! [`ThreadOwned`] [`NetConnectionData`]; `address` is immutable.

use std::any::Any;
use std::io::Read;
use std::sync::Arc;

use arc_core::rt::thread_owned::ThreadOwned;
use arc_core::util::log::Log;
use arc_core::util::ratekeeper::Ratekeeper;
use arc_core::util::time::Time;

use crate::net::net::Net;
use crate::net::packet::Packet;
use crate::net::packets::{KickReason, StreamBegin, StreamChunk};
use crate::net::streamable::Streamable;
use crate::vars::Vars;

/// The mutable fields of a connection (main thread).
pub struct NetConnectionData {
    pub uuid: String,
    pub usid: String,
    pub mobile: bool,
    pub modclient: bool,
    pub kicked: bool,
    /// `player`
    pub player: Option<std::rc::Rc<dyn crate::gen_::Playerc>>,
    /// `rejectedRequests`
    pub rejected_requests: Vec<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>,
    /// `localEntities`
    pub local_entities: Vec<std::rc::Rc<dyn crate::gen_::Syncc>>,
    /// When this connection was established.
    pub connect_time: i64,
    /// ID of last received client snapshot.
    pub last_received_client_snapshot: i32,
    /// Timestamp of last received snapshot.
    pub last_received_client_time: i64,
    /// Handles chat spam rate limits.
    pub chat_rate: Ratekeeper,
    pub has_connected: bool,
    pub has_begun_connecting: bool,
    pub determining_assets: bool,
    pub receiving_assets: bool,
    pub has_disconnected: bool,
    pub view_width: f32,
    pub view_height: f32,
    pub view_x: f32,
    pub view_y: f32,
}

/// The fields of `NetConnection`.
pub struct NetConnectionBase {
    pub address: String,
    /// Handles packet spam rate limits (used by the network thread).
    pub packet_rate: std::sync::Mutex<Ratekeeper>,
    pub data: ThreadOwned<NetConnectionData>,
}

impl NetConnectionBase {
    /// `NetConnection(String address)`: the field initializers (`connectTime = Time.millis()`).
    pub fn new(address: String) -> NetConnectionBase {
        let uuid = "AAAAAAAA".to_string();
        NetConnectionBase {
            address,
            packet_rate: std::sync::Mutex::new(Ratekeeper::new()),
            data: ThreadOwned::new(NetConnectionData {
                usid: uuid.clone(),
                uuid,
                mobile: false,
                modclient: false,
                kicked: false,
                player: None,
                rejected_requests: Vec::new(),
                local_entities: Vec::new(),
                connect_time: Time::millis(),
                last_received_client_snapshot: -1,
                last_received_client_time: 0,
                chat_rate: Ratekeeper::new(),
                has_connected: false,
                has_begun_connecting: false,
                determining_assets: false,
                receiving_assets: false,
                has_disconnected: false,
                view_width: 0.0,
                view_height: 0.0,
                view_x: 0.0,
                view_y: 0.0,
            }),
        }
    }
}

/// `NetConnection` (abstract): `send` and `close` are implemented by the network provider.
pub trait NetConnection: Any + Send + Sync {
    fn base(&self) -> &NetConnectionBase;

    fn as_any(&self) -> &dyn Any;

    /// `send(Object object, boolean reliable)`
    fn send(&self, object: Arc<dyn Packet>, reliable: bool);

    /// `close()`
    fn close(&self);

    /// `kickDisconnect()`
    fn kick_disconnect(&self) {
        self.close();
    }

    /// `isConnected()`
    fn is_connected(&self) -> bool {
        true
    }

    /// `sendStreamAsync(Streamable stream, ByteArrayOutputStream data)`: default implementation assumes async stream
    /// sending is allowed.
    fn send_stream_async(&self, type_id: i8, data: Vec<u8>) {
        self.send_stream_data(type_id, data);
    }

    /// `blacklist()`
    fn blacklist(&self) {
        Vars::net_server_admins().blacklist_dos(&self.base().address);
    }

    /// The body of `sendStream(Streamable stream)`: a `StreamBegin`, then chunks of at most `maxTcpSize` bytes.
    /// A provider can send the chunks lazily (`ArcNetProvider` does, as the connection becomes idle).
    fn send_stream_data(&self, type_id: i8, data: Vec<u8>) {
        default_send_stream_data(self, type_id, data);
    }
}

impl dyn NetConnection {
    /// `address`
    pub fn address(&self) -> &str {
        &self.base().address
    }

    /// `this.<field>` (main thread)
    pub fn data(&self) -> std::cell::RefMut<'_, NetConnectionData> {
        self.base().data.borrow_mut()
    }

    /// Kick with the standard kick reason.
    /// `kick()`
    pub fn kick(&self) {
        self.kick_reason(KickReason::kick);
    }

    /// Kick with a special, localized reason. Use this if possible.
    /// `kick(KickReason reason)`
    pub fn kick_reason(&self, reason: KickReason) {
        let duration = if matches!(reason, KickReason::kick | KickReason::banned | KickReason::vote) { 30 * 1000 } else { 0 };
        self.kick_reason_duration(reason, duration);
    }

    /// Kick with a special, localized reason. Use this if possible.
    /// `kick(KickReason reason, long kickDuration)`
    pub fn kick_reason_duration(&self, reason: KickReason, kick_duration: i64) {
        self.kick_full(None, Some(reason), kick_duration);
    }

    /// Kick with an arbitrary reason.
    /// `kick(String reason)`
    pub fn kick_message(&self, reason: &str) {
        self.kick_full(Some(reason), None, 30 * 1000);
    }

    /// Kick with an arbitrary reason.
    /// `kick(String reason, long duration)`
    pub fn kick_message_duration(&self, reason: &str, duration: i64) {
        self.kick_full(Some(reason), None, duration);
    }

    /// Kick with an arbitrary reason, and a kick duration in milliseconds.
    fn kick_full(&self, reason: Option<&str>, kick_type: Option<KickReason>, kick_duration: i64) {
        if self.data().kicked {
            return;
        }

        let uuid = self.data().uuid.clone();
        let why = match reason {
            Some(r) => r.replace('\n', " "),
            None => kick_type.map(|k| k.name().to_string()).unwrap_or_else(|| panic!("NullPointerException: kickType")),
        };
        Log::info("Kicking connection @ / @; Reason: @", &[&self.base().address, &uuid, &why]);

        if kick_duration > 0 {
            Vars::net_server_admins().handle_kicked(&uuid, &self.base().address, kick_duration);
        }

        match kick_type {
            Some(k) => crate::gen_::call::Call::kick_reason_con(self, k),
            None => crate::gen_::call::Call::kick_con(self, reason.map(str::to_string)),
        }

        self.kick_disconnect();

        Vars::net_server_admins().save();
        self.data().kicked = true;
    }

    /// `sendStream(Streamable stream, ByteArrayOutputStream data)`: the stream packet's id and its bytes.
    pub fn send_stream_bytes(&self, type_id: i8, data: Vec<u8>) {
        self.send_stream_data(type_id, data);
    }

    /// `sendStream(Streamable stream)`
    pub fn send_stream(&self, stream: &mut dyn Packet) {
        let type_id = Net::get_packet_id(stream);
        let s: &mut Streamable = stream.as_streamable().unwrap_or_else(|| panic!("ClassCastException: not a Streamable"));
        let mut data = Vec::new();
        if let Some(cursor) = s.stream.as_mut() {
            cursor.read_to_end(&mut data).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        }
        self.send_stream_data(type_id, data);
    }

}

/// The default of [`NetConnection::send_stream_data`].
fn default_send_stream_data<T: NetConnection + ?Sized>(this: &T, type_id: i8, data: Vec<u8>) {
        let mut begin = StreamBegin::new();
        begin.total = data.len() as i32;
        begin.type_ = type_id;
        let cid = begin.id;
        this.send(Arc::new(begin), true);

        let mut pos = 0;
        while pos < data.len() {
            let n = (Vars::maxTcpSize as usize).min(data.len() - pos);
            let chunk = StreamChunk { id: cid, data: data[pos..pos + n].to_vec() };
            pos += n;
            this.send(Arc::new(chunk), true);
        }
    }
