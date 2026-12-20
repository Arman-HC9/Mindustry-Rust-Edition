// port of: Arc-160.8/extensions/discord/src/arc/discord/DiscordRPC.java

//! Simple class for handling Discord Rich Presence.
//! Implementation based on https://github.com/jagrosh/DiscordIPC
//! This the only know implementation that is pure Java; on Linux/Mac, this uses Java 16's new Unix sockets.
//!
//! Port notes: the Java-version check of `connect` (Unix sockets need Java 16) has no meaning here and is dropped; the
//! process id is `std::process::id()`. The `FutureTask` of `connect` runs synchronously in Java (its 500 ms timeout
//! never applies), so the pipe is opened directly. The callbacks are static and called from the reader thread: they are
//! `Send + Sync` closures. `Jval` is not thread-safe, so the reader thread builds its own; `send` serializes on the
//! caller's thread. The pipe is shared (`Arc`) between the callers and the reader thread, its status is atomic.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use arc_core::util::os::OS;
use arc_core::util::serialization::jval::Jval;

/// `Cons<String>`
pub type SecretListener = Arc<dyn Fn(Option<String>) + Send + Sync>;

static PID: AtomicI32 = AtomicI32::new(0);
static CLIENT_ID: AtomicI64 = AtomicI64::new(0);
static PIPE: Mutex<Option<Arc<Pipe>>> = Mutex::new(None);

pub static ON_ACTIVITY_JOIN: RwLock<Option<SecretListener>> = RwLock::new(None);
pub static ON_ACTIVITY_SPECTATE: RwLock<Option<SecretListener>> = RwLock::new(None);
/// `onActivityJoinRequest: Cons2<String, User>`
#[allow(clippy::type_complexity)]
pub static ON_ACTIVITY_JOIN_REQUEST: RwLock<Option<Arc<dyn Fn(Option<String>, User) + Send + Sync>>> = RwLock::new(None);
#[allow(clippy::type_complexity)]
pub static ON_READY: RwLock<Option<Arc<dyn Fn() + Send + Sync>>> = RwLock::new(None);
/// `onDisconnected: Cons<Throwable>` (the error message)
#[allow(clippy::type_complexity)]
pub static ON_DISCONNECTED: RwLock<Option<Arc<dyn Fn(&str) + Send + Sync>>> = RwLock::new(None);
/// `onClose: Cons<Jval>` (the close packet's data, null for a local close)
#[allow(clippy::type_complexity)]
pub static ON_CLOSE: RwLock<Option<Arc<dyn Fn(Option<&Jval>) + Send + Sync>>> = RwLock::new(None);

/// The errors `connect` throws.
#[derive(Debug)]
pub enum DiscordError {
    /// `NoDiscordClientException`
    NoDiscordClient,
    /// `Exception(message)`
    Other(String),
}

impl std::fmt::Display for DiscordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiscordError::NoDiscordClient => write!(f, "arc.discord.DiscordRPC$NoDiscordClientException"),
            DiscordError::Other(m) => write!(f, "java.lang.Exception: {m}"),
        }
    }
}

pub struct DiscordRPC;

impl DiscordRPC {
    /// Call before sending any presence updates.
    pub fn connect(client_id: i64) -> Result<(), DiscordError> {
        CLIENT_ID.store(client_id, Ordering::SeqCst);

        PID.store(std::process::id() as i32, Ordering::SeqCst);

        Self::check_connected(false);
        let pipe = match Pipe::open_pipe(client_id) {
            Ok(p) => Arc::new(p),
            Err(_) => return Err(DiscordError::NoDiscordClient),
        };
        *PIPE.lock().unwrap() = Some(pipe.clone());

        if let Some(f) = ON_READY.read().unwrap().clone() {
            f();
        }

        //start reading incoming events
        std::thread::Builder::new()
            .spawn(move || {
                let result = (|| -> Result<Option<Jval>, String> {
                    loop {
                        let p = pipe.read()?;
                        if p.op == PacketOp::close {
                            return Ok(p.data);
                        }
                        let Some(json) = p.data else { continue };
                        if json.has("cmd") && json.get_string("cmd") == "DISPATCH" {
                            let _ = arc_core::rt::throwable::try_catch(|| {
                                let data = json.get("data").unwrap_or_else(|| panic!("NullPointerException"));
                                match json.get_string("evt").as_str() {
                                    "ACTIVITY_JOIN" => {
                                        if let Some(f) = ON_ACTIVITY_JOIN.read().unwrap().clone() {
                                            f(Some(data.get_string("secret")));
                                        }
                                    }
                                    "ACTIVITY_SPECTATE" => {
                                        if let Some(f) = ON_ACTIVITY_SPECTATE.read().unwrap().clone() {
                                            f(Some(data.get_string("secret")));
                                        }
                                    }
                                    "ACTIVITY_JOIN_REQUEST" => {
                                        let u = data.get("user").unwrap_or_else(|| panic!("NullPointerException"));
                                        let user = User {
                                            name: u.get_string("username"),
                                            discriminator: u.get_string("discriminator"),
                                            id: u.get_string("id").parse::<i64>().unwrap_or_else(|e| panic!("NumberFormatException: {e}")),
                                            avatar: u.get_string_or("avatar", None),
                                        };
                                        if let Some(f) = ON_ACTIVITY_JOIN_REQUEST.read().unwrap().clone() {
                                            f(data.get_string_or("secret", None), user);
                                        }
                                    }
                                    _ => {}
                                }
                            });
                        }
                    }
                })();
                match result {
                    Ok(data) => {
                        pipe.set_status(PipeStatus::disconnected);
                        if let Some(f) = ON_CLOSE.read().unwrap().clone() {
                            f(data.as_ref());
                        }
                    }
                    Err(ex) => {
                        pipe.set_status(PipeStatus::disconnected);
                        if let Some(f) = ON_DISCONNECTED.read().unwrap().clone() {
                            f(&ex);
                        }
                    }
                }
            })
            .expect("thread");
        Ok(())
    }

    fn pipe() -> Option<Arc<Pipe>> {
        PIPE.lock().unwrap().clone()
    }

    /// Updates the displayed rich presence.
    pub fn send(presence: Option<&RichPresence>) {
        Self::check_connected(true);
        let args = Jval::new_object();
        args.put_num("pid", PID.load(Ordering::SeqCst));
        args.put("activity", presence.map(|p| p.to_json()));
        let msg = Jval::new_object();
        msg.put_str("cmd", Some("SET_ACTIVITY")).put("args", Some(args));
        Self::pipe().unwrap().send(PacketOp::frame, &msg);
    }

    /// Subscribes to all activity events.
    pub fn subscribe() {
        Self::check_connected(true);

        for value in ["ACTIVITY_JOIN", "ACTIVITY_SPECTATE", "ACTIVITY_JOIN_REQUEST"] {
            let msg = Jval::new_object();
            msg.put_str("cmd", Some("SUBSCRIBE")).put_str("evt", Some(value));
            Self::pipe().unwrap().send(PacketOp::frame, &msg);
        }
    }

    pub fn get_status() -> PipeStatus {
        Self::pipe().map_or(PipeStatus::uninitialized, |p| p.status())
    }

    /// Attempts to close an open connection to Discord. Does nothing if not connected.
    pub fn close() {
        if Self::get_status() != PipeStatus::connected {
            return;
        }

        let _ = Self::pipe().unwrap().close();
    }

    /// Makes sure that the client is connected (or not) depending on if it should for the current state.
    /// @param connected Whether to check in the context of the IPCClient being connected or not.
    fn check_connected(connected: bool) {
        let client_id = CLIENT_ID.load(Ordering::SeqCst);
        if connected && Self::get_status() != PipeStatus::connected {
            panic!("IllegalStateException: IPCClient (ID: {client_id}) is not connected!");
        }
        if !connected && Self::get_status() == PipeStatus::connected {
            panic!("IllegalStateException: IPCClient (ID: {client_id}) is already connected!");
        }
    }
}

pub(crate) struct Packet {
    pub op: PacketOp,
    pub data: Option<Jval>,
}

impl Packet {
    pub fn new(op: PacketOp, data: Option<Jval>) -> Self {
        Packet { op, data }
    }

    /// The opcode and length (little-endian, `Integer.reverseBytes` on a big-endian buffer) and the UTF-8 JSON.
    pub fn to_bytes(&self) -> Vec<u8> {
        let d = self.data.as_ref().map(|d| d.to_string()).unwrap_or_else(|| "null".into()).into_bytes();
        let mut packet = Vec::with_capacity(d.len() + 8);
        packet.extend_from_slice(&self.op.ordinal().to_le_bytes());
        packet.extend_from_slice(&(d.len() as i32).to_le_bytes());
        packet.extend_from_slice(&d);
        packet
    }
}

impl std::fmt::Display for Packet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pkt:{}{}", self.op.name(), self.data.as_ref().map_or("null".to_string(), |d| d.to_string()))
    }
}

arc_core::java_enum! {
    pub enum PacketOp {
        handshake,
        frame,
        close,
        ping,
        pong,
    }
}

pub struct User {
    pub name: String,
    pub discriminator: String,
    pub id: i64,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct RichPresence {
    pub state: Option<String>,
    pub details: Option<String>,
    pub start_timestamp: i64,
    pub end_timestamp: i64,
    pub large_image_key: Option<String>,
    pub large_image_text: Option<String>,
    pub small_image_key: Option<String>,
    pub small_image_text: Option<String>,
    pub party_id: Option<String>,
    pub party_size: i32,
    pub party_max: i32,
    pub match_secret: Option<String>,
    pub join_secret: Option<String>,
    pub spectate_secret: Option<String>,
    pub label1: Option<String>,
    pub url1: Option<String>,
    pub label2: Option<String>,
    pub url2: Option<String>,
    pub instance: bool,
}

impl RichPresence {
    pub fn to_json(&self) -> Jval {
        let use_buttons = self.join_secret.is_none()
            && self.match_secret.is_none()
            && self.spectate_secret.is_none()
            && (self.label1.is_some() && self.url1.is_some() || self.label2.is_some() && self.url2.is_some());

        let timestamps = Jval::new_object();
        if self.start_timestamp != 0 {
            timestamps.put_num("start", self.start_timestamp);
        }
        if self.end_timestamp != 0 {
            timestamps.put_num("end", self.end_timestamp);
        }
        let assets = Jval::new_object();
        assets
            .put_str("large_image", self.large_image_key.as_deref())
            .put_str("large_text", self.large_image_text.as_deref())
            .put_str("small_image", self.small_image_key.as_deref())
            .put_str("small_text", self.small_image_text.as_deref());
        let party = self.party_id.as_ref().map(|id| {
            let size = Jval::new_array();
            size.add_num(self.party_size).add_num(self.party_max);
            let p = Jval::new_object();
            p.put_str("id", Some(id)).put("size", Some(size));
            p
        });
        let secrets = if use_buttons {
            None
        } else {
            let s = Jval::new_object();
            s.put_str("join", self.join_secret.as_deref())
                .put_str("spectate", self.spectate_secret.as_deref())
                .put_str("match", self.match_secret.as_deref());
            Some(s)
        };

        let json = Jval::new_object();
        json.put_str("state", self.state.as_deref())
            .put_str("details", self.details.as_deref())
            .put("timestamps", Some(timestamps))
            .put("assets", Some(assets))
            .put("party", party)
            .put("secrets", secrets)
            .put("buttons", if use_buttons { Some(self.buttons()) } else { None })
            .put_bool("instance", self.instance);
        json
    }

    fn buttons(&self) -> Jval {
        let buttons = Jval::new_array();
        if let (Some(label), Some(url)) = (&self.label1, &self.url1) {
            let b = Jval::new_object();
            b.put_str("label", Some(label)).put_str("url", Some(url));
            buttons.add(b);
        }
        if let (Some(label), Some(url)) = (&self.label2, &self.url2) {
            let b = Jval::new_object();
            b.put_str("label", Some(label)).put_str("url", Some(url));
            buttons.add(b);
        }
        buttons
    }
}

arc_core::java_enum! {
    pub enum PipeStatus {
        uninitialized,
        connecting,
        connected,
        closed,
        disconnected,
    }
}

const VERSION: i32 = 1;
/// a list of system property keys to get IPC file from different unix systems.
const UNIX_PATHS: [&str; 4] = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"];

enum PipeKind {
    /// `UnixPipe`: a blocking Unix socket (one handle per direction) and its 32 KiB read buffer.
    #[cfg(unix)]
    Unix { reader: Mutex<std::os::unix::net::UnixStream>, writer: Mutex<std::os::unix::net::UnixStream>, buffer: Mutex<Vec<u8>> },
    /// `WindowsPipe`: the named pipe opened as a file.
    Windows { file: Mutex<std::fs::File> },
}

pub(crate) struct Pipe {
    status: AtomicU8,
    kind: PipeKind,
}

impl Pipe {
    fn status(&self) -> PipeStatus {
        PipeStatus::values()[self.status.load(Ordering::SeqCst) as usize]
    }

    fn set_status(&self, status: PipeStatus) {
        self.status.store(status.ordinal() as u8, Ordering::SeqCst);
    }

    fn open_pipe(client_id: i64) -> Result<Pipe, DiscordError> {
        for i in 0..10 {
            let location = Self::get_pipe_location(i);
            let pipe = if OS::get().is_windows {
                Self::windows_pipe(&location)
            } else if OS::get().is_linux || OS::get().is_mac {
                Self::unix_pipe(&location)
            } else {
                panic!("RuntimeException: Unsupported OS: {}", OS::get().os_name.as_deref().unwrap_or("null"));
            };
            let Ok(pipe) = pipe else { continue };
            let handshake = Jval::new_object();
            handshake.put_num("v", VERSION).put_str("client_id", Some(&client_id.to_string()));
            pipe.send(PacketOp::handshake, &handshake);
            pipe.set_status(PipeStatus::connected);

            //discard read packet
            if pipe.read().is_err() {
                continue;
            }

            return Ok(pipe);
        }

        Err(DiscordError::Other("No Discord client found.".into()))
    }

    fn get_pipe_location(i: i32) -> String {
        if OS::get().is_windows {
            return format!("\\\\?\\pipe\\discord-ipc-{i}");
        }
        let tmppath = UNIX_PATHS.iter().find_map(|s| std::env::var(s).ok()).unwrap_or_else(|| "/tmp".into());
        format!("{tmppath}/discord-ipc-{i}")
    }

    #[cfg(unix)]
    fn unix_pipe(location: &str) -> std::io::Result<Pipe> {
        let socket = std::os::unix::net::UnixStream::connect(location)?;
        socket.set_nonblocking(false)?;
        Ok(Pipe {
            status: AtomicU8::new(PipeStatus::connecting.ordinal() as u8),
            kind: PipeKind::Unix { reader: Mutex::new(socket.try_clone()?), writer: Mutex::new(socket), buffer: Mutex::new(vec![0; 1024 * 32]) },
        })
    }

    #[cfg(not(unix))]
    fn unix_pipe(_location: &str) -> std::io::Result<Pipe> {
        Err(std::io::Error::other("Unix sockets are not available"))
    }

    fn windows_pipe(location: &str) -> std::io::Result<Pipe> {
        let file = std::fs::OpenOptions::new().read(true).write(true).open(location)?;
        Ok(Pipe { status: AtomicU8::new(PipeStatus::connecting.ordinal() as u8), kind: PipeKind::Windows { file: Mutex::new(file) } })
    }

    fn send(&self, op: PacketOp, data: &Jval) {
        data.put_str("nonce", Some(&random_uuid()));
        if self.write(&Packet::new(op, Some(data.clone())).to_bytes()).is_err() {
            self.set_status(PipeStatus::disconnected);
        }
    }

    fn read(&self) -> Result<Packet, String> {
        match &self.kind {
            #[cfg(unix)]
            PipeKind::Unix { reader, buffer, .. } => {
                let mut buffer = buffer.lock().unwrap();
                let mut socket = reader.lock().unwrap();
                loop {
                    let n = match socket.read(&mut buffer[..]) {
                        // A local close makes the blocked Java read throw.
                        Ok(0) if self.status() == PipeStatus::closed => {
                            return Err("java.nio.channels.AsynchronousCloseException".into());
                        }
                        Ok(0) => -1,
                        Ok(n) => n as i64,
                        Err(e) => return Err(format!("java.io.IOException: {e}")),
                    };
                    if !(n <= 0 && self.status() == PipeStatus::connected) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }

                match self.status() {
                    PipeStatus::disconnected => return Err("java.io.IOException: Disconnected!".into()),
                    PipeStatus::closed => return Ok(Packet::new(PacketOp::close, None)),
                    _ => {}
                }

                let op_index = i32::from_le_bytes(buffer[0..4].try_into().unwrap());
                let len = i32::from_le_bytes(buffer[4..8].try_into().unwrap());
                let op = *PacketOp::values()
                    .get(op_index as usize)
                    .ok_or_else(|| format!("java.lang.ArrayIndexOutOfBoundsException: Index {op_index} out of bounds for length 5"))?;
                if len < 0 || 8 + len as usize > buffer.len() {
                    return Err(if len < 0 { format!("java.lang.NegativeArraySizeException: {len}") } else { "java.nio.BufferUnderflowException".into() });
                }
                let data = &buffer[8..8 + len as usize];
                Ok(Packet::new(op, Some(Jval::read_bytes(data))))
            }
            PipeKind::Windows { file } => {
                let mut file = file.lock().unwrap();
                while file.metadata().map(|m| m.len()).unwrap_or(0) == 0 && self.status() == PipeStatus::connected {
                    std::thread::sleep(Duration::from_millis(100));
                }

                match self.status() {
                    PipeStatus::disconnected => return Err("java.io.IOException: Disconnected!".into()),
                    PipeStatus::closed => return Ok(Packet::new(PacketOp::close, None)),
                    _ => {}
                }

                let mut header = [0u8; 8];
                file.read_exact(&mut header).map_err(|e| format!("java.io.EOFException: {e}"))?;
                let op_index = i32::from_le_bytes(header[0..4].try_into().unwrap());
                let len = i32::from_le_bytes(header[4..8].try_into().unwrap());
                let op = *PacketOp::values()
                    .get(op_index as usize)
                    .ok_or_else(|| format!("java.lang.ArrayIndexOutOfBoundsException: Index {op_index} out of bounds for length 5"))?;
                let mut d = vec![0u8; len.max(0) as usize];
                file.read_exact(&mut d).map_err(|e| format!("java.io.EOFException: {e}"))?;
                Ok(Packet::new(op, Some(Jval::read_bytes(&d))))
            }
        }
    }

    fn write(&self, b: &[u8]) -> std::io::Result<()> {
        match &self.kind {
            #[cfg(unix)]
            PipeKind::Unix { writer, .. } => writer.lock().unwrap().write_all(b),
            PipeKind::Windows { file } => file.lock().unwrap().write_all(b),
        }
    }

    fn close(&self) -> std::io::Result<()> {
        self.send(PacketOp::close, &Jval::new_object());
        self.set_status(PipeStatus::closed);
        match &self.kind {
            #[cfg(unix)]
            PipeKind::Unix { writer, .. } => writer.lock().unwrap().shutdown(std::net::Shutdown::Both),
            PipeKind::Windows { .. } => Ok(()),
        }
    }
}

/// `UUID.randomUUID().toString()`: a random version-4 UUID.
fn random_uuid() -> String {
    use std::hash::{BuildHasher, Hasher};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let state = std::collections::hash_map::RandomState::new();
    let word = |salt: u64| {
        let mut h = state.build_hasher();
        h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed) ^ salt);
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        h.finish()
    };
    let (hi, lo) = (word(0x9e37_79b9_7f4a_7c15), word(0xc2b2_ae3d_27d4_eb4f));
    let hi = (hi & !0xF000) | 0x4000; // version 4
    let lo = (lo & !(0b11 << 62)) | (0b10 << 62); // IETF variant
    format!("{:08x}-{:04x}-{:04x}-{:04x}-{:012x}", hi >> 32, (hi >> 16) & 0xFFFF, hi & 0xFFFF, lo >> 48, lo & 0xFFFF_FFFF_FFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_and_presence_json() {
        let p = RichPresence {
            state: Some("In game".into()),
            details: Some("Wave 3".into()),
            start_timestamp: 1000,
            label1: Some("Site".into()),
            url1: Some("https://example.org".into()),
            ..RichPresence::default()
        };
        let json = p.to_json().to_string();
        assert!(json.contains("\"buttons\""), "{json}");
        assert!(!json.contains("\"secrets\""), "{json}");
        let bytes = Packet::new(PacketOp::frame, Some(Jval::read("{a:1}"))).to_bytes();
        assert_eq!(&bytes[0..4], &[1, 0, 0, 0]);
        assert_eq!(i32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize, bytes.len() - 8);
        let uuid = random_uuid();
        assert_eq!(uuid.len(), 36);
        assert_eq!(&uuid[14..15], "4");
    }
}
