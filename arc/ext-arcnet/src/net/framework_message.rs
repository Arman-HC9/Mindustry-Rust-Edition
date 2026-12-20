// port of: Arc-160.8/extensions/arcnet/src/arc/net/FrameworkMessage.java

//! Internal messages (marker interface `FrameworkMessage`). The serializer encodes them; check with
//! [`is_framework_message`].
//! @author Nathan Sweet <misc@n4te.com>

use std::any::Any;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// Internal message to give the client the server assigned connection ID.
#[derive(Debug, Default)]
pub struct RegisterTCP {
    pub connection_id: AtomicI32,
}

impl RegisterTCP {
    pub fn new(connection_id: i32) -> Self {
        RegisterTCP { connection_id: AtomicI32::new(connection_id) }
    }

    pub fn connection_id(&self) -> i32 {
        self.connection_id.load(Ordering::Relaxed)
    }
}

/// Internal message to give the server the client's UDP port.
#[derive(Debug, Default)]
pub struct RegisterUDP {
    pub connection_id: AtomicI32,
}

impl RegisterUDP {
    pub fn new(connection_id: i32) -> Self {
        RegisterUDP { connection_id: AtomicI32::new(connection_id) }
    }

    pub fn connection_id(&self) -> i32 {
        self.connection_id.load(Ordering::Relaxed)
    }
}

/// Internal message to keep connections alive.
#[derive(Debug, Default)]
pub struct KeepAlive;

/// Internal message to discover running servers.
#[derive(Debug, Default)]
pub struct DiscoverHost;

/// Internal message to determine round trip time.
#[derive(Debug, Default)]
pub struct Ping {
    pub id: AtomicI32,
    pub is_reply: AtomicBool,
}

impl Ping {
    pub fn new(id: i32, is_reply: bool) -> Self {
        Ping { id: AtomicI32::new(id), is_reply: AtomicBool::new(is_reply) }
    }

    pub fn id(&self) -> i32 {
        self.id.load(Ordering::Relaxed)
    }

    pub fn is_reply(&self) -> bool {
        self.is_reply.load(Ordering::Relaxed)
    }
}

/// `FrameworkMessage.keepAlive`
pub static KEEP_ALIVE: KeepAlive = KeepAlive;
/// `FrameworkMessage.discoverHost`
pub static DISCOVER_HOST: DiscoverHost = DiscoverHost;

/// `object instanceof FrameworkMessage`
pub fn is_framework_message(object: &dyn Any) -> bool {
    object.is::<RegisterTCP>() || object.is::<RegisterUDP>() || object.is::<KeepAlive>() || object.is::<DiscoverHost>() || object.is::<Ping>()
}
