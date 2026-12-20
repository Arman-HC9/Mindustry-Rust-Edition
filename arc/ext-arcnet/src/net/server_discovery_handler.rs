// port of: Arc-160.8/extensions/arcnet/src/arc/net/ServerDiscoveryHandler.java

use std::io;
use std::net::IpAddr;

use arc_core::rt::nio::ByteBuffer;

/// `ReponseHandler`: sends the response to the host that asked.
pub type ReponseHandler<'a> = &'a dyn Fn(&mut ByteBuffer) -> io::Result<()>;

pub trait ServerDiscoveryHandler: Send + Sync {
    /// Called when the `Server` receives a `DiscoverHost` packet.
    /// @throws IOException from sending a response.
    fn on_discover_received(&self, address: IpAddr, handler: ReponseHandler<'_>) -> io::Result<()>;
}
