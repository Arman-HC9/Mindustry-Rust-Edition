// port of: Mindustry-160.8/core/src/mindustry/net/Packets.java

//! Class for storing all packets.

use std::sync::atomic::{AtomicI32, Ordering};

use arc_core::core::Core;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::serialization::base64_coder::Base64Coder;

use crate::core::version::Version;
use crate::io::type_io::TypeIO;
use crate::net::packet::{Packet, PRIORITY_HIGH};
use crate::net::streamable::Streamable;

arc_core::java_enum! {
    pub enum KickReason {
        kick,
        clientOutdated,
        serverOutdated,
        banned,
        gameover,
        recentKick,
        nameInUse,
        idInUse,
        nameEmpty,
        customClient,
        serverClose,
        vote,
        typeMismatch,
        whitelist,
        playerLimit,
        serverRestarting,
    }
}

impl KickReason {
    /// `all`
    pub const all: &'static [KickReason] = <KickReason as arc_core::rt::java::JavaEnum>::ALL;

    /// `quiet`
    pub fn quiet(self) -> bool {
        matches!(self, KickReason::gameover)
    }

    /// `toString()`
    pub fn to_string_(self) -> String {
        Core::bundle().get(&format!("server.kicked.{}", self.name()))
    }

    /// `extraText()`
    pub fn extra_text(self) -> Option<String> {
        Core::bundle().get_or_null(&format!("server.kicked.{}.text", self.name()))
    }
}

arc_core::java_enum! {
    pub enum AdminAction {
        kick,
        ban,
        trace,
        wave,
        switchTeam,
    }
}

impl AdminAction {
    /// `all`
    pub const all: &'static [AdminAction] = <AdminAction as arc_core::rt::java::JavaEnum>::ALL;
}

/// Generic client connection event.
#[derive(Default)]
pub struct Connect {
    pub address_tcp: Option<String>,
}

impl Packet for Connect {
    fn get_priority(&self) -> i32 {
        PRIORITY_HIGH
    }

    crate::packet_any!();
}

/// Generic client disconnection event.
#[derive(Default)]
pub struct Disconnect {
    pub reason: Option<String>,
}

impl Packet for Disconnect {
    fn get_priority(&self) -> i32 {
        PRIORITY_HIGH
    }

    crate::packet_any!();
}

/// `WorldStream`
#[derive(Default)]
pub struct WorldStream {
    pub streamable: Streamable,
}
crate::streamable_packet!(WorldStream, streamable, false);

/// `TextureStream`
#[derive(Default)]
pub struct TextureStream {
    pub streamable: Streamable,
}
crate::streamable_packet!(TextureStream, streamable, false);

/// `AssetRequirementStream`
#[derive(Default)]
pub struct AssetRequirementStream {
    pub streamable: Streamable,
}
crate::streamable_packet!(AssetRequirementStream, streamable, false);

/// `AssetStream`
#[derive(Default)]
pub struct AssetStream {
    pub streamable: Streamable,
}
crate::streamable_packet!(AssetStream, streamable, true);

/// `StreamBegin.lastid`
static LAST_ID: AtomicI32 = AtomicI32::new(0);

/// Marks the beginning of a stream.
pub struct StreamBegin {
    pub id: i32,
    pub total: i32,
    pub type_: i8,
    /// only used when handling on the client (not sent)
    pub incremental_stream: Option<std::sync::Arc<crate::net::streamable::IncrementalStream>>,
}

impl Default for StreamBegin {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamBegin {
    pub fn new() -> StreamBegin {
        StreamBegin { id: LAST_ID.fetch_add(1, Ordering::SeqCst), total: 0, type_: 0, incremental_stream: None }
    }
}

impl Packet for StreamBegin {
    fn allow(&self, server: bool) -> bool {
        !server
    }

    fn write(&self, buffer: &mut Writes) {
        buffer.i(self.id);
        buffer.i(self.total);
        buffer.b(self.type_ as i32);
    }

    fn read(&mut self, buffer: &mut Reads) {
        self.id = buffer.i();
        self.total = buffer.i();
        self.type_ = buffer.b();
    }

    crate::packet_any!();
}

/// `StreamChunk`
#[derive(Default)]
pub struct StreamChunk {
    pub id: i32,
    pub data: Vec<u8>,
}

impl Packet for StreamChunk {
    fn allow(&self, server: bool) -> bool {
        !server
    }

    fn write(&self, buffer: &mut Writes) {
        buffer.i(self.id);
        buffer.s(self.data.len() as i16 as i32);
        buffer.b_all(&self.data);
    }

    fn read(&mut self, buffer: &mut Reads) {
        self.id = buffer.i();
        let len = buffer.s();
        // `new byte[length]`: a negative length throws in Java
        self.data = buffer.b_len(i32::from(len));
    }

    crate::packet_any!();
}

/// `ConnectPacket`
#[derive(Default)]
pub struct ConnectPacket {
    pub version: i32,
    pub version_type: Option<String>,
    pub mods: Vec<Option<String>>,
    pub name: Option<String>,
    pub locale: Option<String>,
    pub uuid: Option<String>,
    pub usid: Option<String>,
    pub mobile: bool,
    pub color: i32,
}

impl Packet for ConnectPacket {
    fn write(&self, buffer: &mut Writes) {
        buffer.i(Version::get().build);
        TypeIO::write_string(buffer, self.version_type.as_deref());
        TypeIO::write_string(buffer, self.name.as_deref());
        TypeIO::write_string(buffer, self.locale.as_deref());
        TypeIO::write_string(buffer, self.usid.as_deref());

        let uuid = self.uuid.as_deref().unwrap_or_else(|| panic!("NullPointerException: uuid"));
        let b = Base64Coder::decode(uuid);
        buffer.b_all(&b);
        let mut crc = arc_core::rt::zip::Crc32::new();
        crc.update(&Base64Coder::decode(uuid)[..b.len()]);
        buffer.l(crc.get_value());

        buffer.b(if self.mobile { 1 } else { 0 });
        buffer.i(self.color);
        buffer.b(self.mods.len() as i8 as i32);
        for m in &self.mods {
            TypeIO::write_string(buffer, m.as_deref());
        }
    }

    fn read(&mut self, buffer: &mut Reads) {
        self.version = buffer.i();
        self.version_type = TypeIO::read_string(buffer);
        self.name = TypeIO::read_string(buffer);
        self.locale = TypeIO::read_string(buffer);
        self.usid = TypeIO::read_string(buffer);
        let idbytes = buffer.b_len(16);
        self.uuid = Some(Base64Coder::encode(&idbytes));
        self.mobile = buffer.b() == 1;
        self.color = buffer.i();
        let total_mods = buffer.b();
        // `new Seq<>(totalMods)`: a negative capacity throws in Java
        if total_mods < 0 {
            panic!("NegativeArraySizeException: {total_mods}");
        }
        self.mods = Vec::with_capacity(total_mods as usize);
        for _ in 0..total_mods {
            self.mods.push(TypeIO::read_string(buffer));
        }
    }

    fn get_priority(&self) -> i32 {
        PRIORITY_HIGH
    }

    crate::packet_any!();
}
