// port of: Arc-160.8/extensions/arcnet/src/arc/net/dns/ResolvConfNameserverProvider.java

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};

use arc_core::util::os::OS;

use super::arc_dns::DNS_RESOLVER_PORT;
use super::nameserver_provider::NameserverProvider;

#[derive(Default)]
pub struct ResolvConfNameserverProvider;

/// `new InetSocketAddress(host, port)` (resolved; unresolvable hosts are skipped).
fn socket_address(host: &str, port: u16) -> Option<SocketAddr> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Some(SocketAddr::new(ip, port));
    }
    (host, port).to_socket_addrs().ok().and_then(|mut a| a.next())
}

/// Reads the `nameserver` lines of a resolv.conf file; false if it cannot be read.
pub(crate) fn try_parse_resolve_conf(path: &str, out: &mut Vec<SocketAddr>) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else { return false };
    for line in text.lines() {
        let mut tokens = line.split_whitespace();
        let Some(first) = tokens.next() else { continue };
        if first == "nameserver" {
            if let Some(addr) = tokens.next().and_then(|h| socket_address(h, DNS_RESOLVER_PORT)) {
                out.push(addr);
            }
        }
    }
    true
}

impl NameserverProvider for ResolvConfNameserverProvider {
    fn get_nameservers(&self) -> Result<Vec<SocketAddr>, String> {
        let mut out = Vec::new();
        if !try_parse_resolve_conf("/etc/resolv.conf", &mut out) {
            try_parse_resolve_conf("sys:/etc/resolv.cfg", &mut out);
        }
        Ok(out)
    }

    fn is_enabled(&self) -> bool {
        let os = OS::get();
        !os.is_windows && !os.is_android
    }
}
