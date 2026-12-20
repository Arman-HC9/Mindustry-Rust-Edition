// port of: Arc-160.8/extensions/arcnet/src/arc/net/dns/ArcDns.java

//! SRV record lookups with a minimal DNS client over UDP.
//!
//! Port notes: the nameserver list is a process-wide lock-protected static (lookups run on worker threads).
//! `Core.app.getDnsServers` is only implemented by the Android backend and is not consulted.

use std::io::{self, Cursor, Read};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use arc_core::math::rand::Rand;
use arc_core::util::log::Log;

use super::jndi_context_nameserver_provider::JndiContextNameserverProvider;
use super::nameserver_provider::NameserverProvider;
use super::resolv_conf_nameserver_provider::ResolvConfNameserverProvider;
use super::srv_record::SRVRecord;
use super::well_known_nameserver_provider::WellKnownNameserverProvider;

pub const DNS_RESOLVER_PORT: u16 = 53;

struct State {
    nameservers: Vec<SocketAddr>,
    providers: Vec<Arc<dyn NameserverProvider>>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    let providers: Vec<Arc<dyn NameserverProvider>> = vec![
        Arc::new(JndiContextNameserverProvider),             // Simple JRE installation
        Arc::new(ResolvConfNameserverProvider),              // Unix/Linux
        Arc::new(WellKnownNameserverProvider::default()),    // Others
    ];
    let mut state = State { nameservers: Vec::with_capacity(3), providers };
    refresh(&mut state);
    Mutex::new(state)
});

fn refresh(state: &mut State) {
    state.nameservers.clear();
    for provider in &state.providers {
        if provider.is_enabled() {
            match provider.get_nameservers() {
                Ok(servers) => {
                    state.nameservers.extend(servers);
                    if !state.nameservers.is_empty() {
                        return;
                    }
                }
                Err(e) => Log::warn("[DNS] Failed to initialize provider: @", &[&e]),
            }
        }
    }
    for server in &state.nameservers {
        Log::debug("[DNS] Added @ to nameservers", &[server]);
    }
    state.nameservers.push(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), DNS_RESOLVER_PORT));
}

pub struct ArcDns;

impl ArcDns {
    pub fn get_nameserver_providers() -> Vec<Arc<dyn NameserverProvider>> {
        STATE.lock().unwrap().providers.clone()
    }

    pub fn set_nameserver_providers(providers: Vec<Arc<dyn NameserverProvider>>) {
        let mut state = STATE.lock().unwrap();
        state.providers = providers;
        refresh(&mut state);
    }

    pub fn get_nameservers() -> Vec<SocketAddr> {
        STATE.lock().unwrap().nameservers.clone()
    }

    pub fn refresh_nameservers() {
        refresh(&mut STATE.lock().unwrap());
    }

    /// The SRV records of `domain`, from the first nameserver that answers.
    pub fn get_srv_records(domain: &str) -> Vec<SRVRecord> {
        for nameserver in Self::get_nameservers() {
            if let Ok(records) = Self::get_srv_records_from(domain, nameserver) {
                return records;
            }
        }
        Vec::with_capacity(1)
    }

    pub fn get_srv_records_from(domain: &str, nameserver: SocketAddr) -> io::Result<Vec<SRVRecord>> {
        let mut records = Vec::new();
        let local = if nameserver.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" };
        let socket = UdpSocket::bind(local)?;
        socket.set_read_timeout(Some(Duration::from_millis(2000)))?;
        let id = Rand::new().random_int(i16::MAX as i32) as i16;
        let mut response = [0u8; 512];

        let mut out: Vec<u8> = Vec::with_capacity(128);
        out.extend_from_slice(&id.to_be_bytes()); // Id
        out.extend_from_slice(&0x0100u16.to_be_bytes()); // Flags (recursion enabled)
        out.extend_from_slice(&1u16.to_be_bytes()); // Questions
        out.extend_from_slice(&0u16.to_be_bytes()); // Answers
        out.extend_from_slice(&0u16.to_be_bytes()); // Authority
        out.extend_from_slice(&0u16.to_be_bytes()); // Additional
        for part in domain.split('.') {
            out.push(part.len() as u8);
            out.extend_from_slice(part.as_bytes());
        }
        out.push(0);
        out.extend_from_slice(&33u16.to_be_bytes()); // Type (SRV)
        out.extend_from_slice(&1u16.to_be_bytes()); // Class (Internet)
        socket.send_to(&out, nameserver)?;

        socket.recv_from(&mut response)?;
        let mut input = Cursor::new(&response[..]);
        let read_short = |i: &mut Cursor<&[u8]>| -> io::Result<i16> {
            let mut b = [0u8; 2];
            i.read_exact(&mut b)?;
            Ok(i16::from_be_bytes(b))
        };
        let read_byte = |i: &mut Cursor<&[u8]>| -> io::Result<i8> {
            let mut b = [0u8; 1];
            i.read_exact(&mut b)?;
            Ok(b[0] as i8)
        };
        let response_id = read_short(&mut input)?;
        if response_id != id {
            return Err(io::Error::other(format!("Invalid response from dns server {nameserver}")));
        }
        read_short(&mut input)?;
        read_short(&mut input)?;
        let answers = read_short(&mut input)? as u16 as i32;
        read_short(&mut input)?;
        read_short(&mut input)?;

        loop {
            let len = read_byte(&mut input)?;
            if len == 0 {
                break;
            }
            input.set_position(input.position() + (len.max(0) as u64)); // skipBytes
        }

        read_short(&mut input)?;
        read_short(&mut input)?;

        for _ in 0..answers {
            read_short(&mut input)?; // OFFSET
            read_short(&mut input)?; // Type
            read_short(&mut input)?; // Class
            let mut b = [0u8; 4];
            input.read_exact(&mut b)?;
            let ttl = u32::from_be_bytes(b) as i64; // TTL
            read_short(&mut input)?; // Data length
            let priority = read_short(&mut input)? as u16 as i32;
            let weight = read_short(&mut input)? as u16 as i32;
            let port = read_short(&mut input)? as u16 as i32;

            let mut builder = String::new();
            loop {
                let len = read_byte(&mut input)?;
                if len == 0 {
                    break;
                }
                for _ in 0..len {
                    builder.push(read_byte(&mut input)? as u8 as char);
                }
                builder.push('.');
            }
            builder.pop();

            records.push(SRVRecord::new(ttl, priority, weight, port, builder));
        }

        records.sort_by(|a, b| a.compare_to(b));
        Ok(records)
    }
}
