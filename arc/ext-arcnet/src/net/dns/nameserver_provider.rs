// port of: Arc-160.8/extensions/arcnet/src/arc/net/dns/NameserverProvider.java

use std::net::SocketAddr;

pub trait NameserverProvider: Send + Sync {
    /// The nameservers (may fail like the Java providers: an error string).
    fn get_nameservers(&self) -> Result<Vec<SocketAddr>, String>;

    fn is_enabled(&self) -> bool {
        true
    }
}
