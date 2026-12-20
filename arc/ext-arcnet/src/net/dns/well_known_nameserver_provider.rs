// port of: Arc-160.8/extensions/arcnet/src/arc/net/dns/WellKnownNameserverProvider.java

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use super::arc_dns::DNS_RESOLVER_PORT;
use super::nameserver_provider::NameserverProvider;

pub struct WellKnownNameserverProvider {
    nameservers: Vec<SocketAddr>,
}

impl Default for WellKnownNameserverProvider {
    fn default() -> Self {
        WellKnownNameserverProvider {
            nameservers: vec![
                SocketAddr::new(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)), DNS_RESOLVER_PORT), // Cloudflare
                SocketAddr::new(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)), DNS_RESOLVER_PORT), // Google
            ],
        }
    }
}

impl NameserverProvider for WellKnownNameserverProvider {
    fn get_nameservers(&self) -> Result<Vec<SocketAddr>, String> {
        Ok(self.nameservers.clone())
    }
}
