// port of: Arc-160.8/extensions/arcnet/src/arc/net/dns/JndiContextNameserverProvider.java

//! The nameservers of the system resolver configuration. Java asks JNDI's DNS provider (`dns://`), which reads the
//! platform configuration: on Unix it is `/etc/resolv.conf`; there is no JNDI here, so on other platforms this provider
//! finds nothing and the next providers are used.

use std::net::SocketAddr;

use arc_core::util::os::OS;

use super::nameserver_provider::NameserverProvider;
use super::resolv_conf_nameserver_provider::try_parse_resolve_conf;

#[derive(Default)]
pub struct JndiContextNameserverProvider;

impl NameserverProvider for JndiContextNameserverProvider {
    fn get_nameservers(&self) -> Result<Vec<SocketAddr>, String> {
        let mut result = Vec::new();
        if cfg!(unix) {
            try_parse_resolve_conf("/etc/resolv.conf", &mut result);
        }
        Ok(result)
    }

    fn is_enabled(&self) -> bool {
        let os = OS::get();
        !os.is_android && !os.is_ios
    }
}
