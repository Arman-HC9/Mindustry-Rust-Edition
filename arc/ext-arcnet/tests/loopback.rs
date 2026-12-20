//! Server and client on localhost over TCP and UDP: registration, objects both ways, broadcast, ping, disconnect.
use std::any::Any;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use arc_core::rt::nio::ByteBuffer;
use arc_ext_arcnet::net::client::Client;
use arc_ext_arcnet::net::connection::Connection;
use arc_ext_arcnet::net::dc_reason::DcReason;
use arc_ext_arcnet::net::end_point::EndPoint;
use arc_ext_arcnet::net::framework_message::{DiscoverHost, KeepAlive, Ping, RegisterTCP, RegisterUDP};
use arc_ext_arcnet::net::net_listener::NetListener;
use arc_ext_arcnet::net::net_serializer::{NetObject, NetSerializer};
use arc_ext_arcnet::net::server::Server;

struct Ser;

impl NetSerializer for Ser {
    fn write(&self, b: &mut ByteBuffer, o: &(dyn Any + Send + Sync)) {
        if let Some(s) = o.downcast_ref::<String>() {
            b.put(0);
            b.put_short(s.len() as i16);
            b.put_bytes(s.as_bytes());
        } else if let Some(r) = o.downcast_ref::<RegisterTCP>() {
            b.put(1);
            b.put_int(r.connection_id());
        } else if let Some(r) = o.downcast_ref::<RegisterUDP>() {
            b.put(2);
            b.put_int(r.connection_id());
        } else if o.is::<KeepAlive>() {
            b.put(3);
        } else if o.is::<DiscoverHost>() {
            b.put(4);
        } else if let Some(p) = o.downcast_ref::<Ping>() {
            b.put(5);
            b.put_int(p.id());
            b.put(p.is_reply() as i8);
        } else {
            panic!("unknown object");
        }
    }

    fn read(&self, b: &mut ByteBuffer) -> Option<NetObject> {
        Some(match b.get() {
            0 => {
                let n = b.get_short() as usize;
                let mut v = vec![0u8; n];
                b.get_bytes(&mut v);
                Arc::new(String::from_utf8(v).unwrap())
            }
            1 => Arc::new(RegisterTCP::new(b.get_int())),
            2 => Arc::new(RegisterUDP::new(b.get_int())),
            3 => Arc::new(KeepAlive),
            4 => Arc::new(DiscoverHost),
            5 => Arc::new(Ping::new(b.get_int(), b.get() != 0)),
            t => panic!("bad type {t}"),
        })
    }
}

struct Recorder {
    tag: &'static str,
    tx: Mutex<Sender<String>>,
}

impl NetListener for Recorder {
    fn connected(&self, c: &Arc<Connection>) {
        let _ = self.tx.lock().unwrap().send(format!("{} connected {}", self.tag, c.get_id() != -1));
    }

    fn disconnected(&self, _c: &Arc<Connection>, reason: DcReason) {
        let _ = self.tx.lock().unwrap().send(format!("{} disconnected {:?}", self.tag, reason));
    }

    fn received(&self, c: &Arc<Connection>, o: NetObject) {
        if let Some(s) = o.downcast_ref::<String>() {
            let _ = self.tx.lock().unwrap().send(format!("{} got {}", self.tag, s));
            if self.tag == "server" && s == "hello tcp" {
                c.send_tcp(&"welcome".to_string());
            }
        } else if let Some(p) = o.downcast_ref::<Ping>() {
            if p.is_reply() {
                let _ = self.tx.lock().unwrap().send(format!("{} pong", self.tag));
            }
        }
    }
}

thread_local! {
    static SEEN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Waits for a message (messages that arrived earlier are kept).
fn expect(rx: &std::sync::mpsc::Receiver<String>, want: &str) {
    if SEEN.with(|s| {
        let mut s = s.borrow_mut();
        s.iter().position(|m| m == want).map(|i| s.remove(i)).is_some()
    }) {
        return;
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        match rx.recv_timeout(left) {
            Ok(m) if m == want => return,
            Ok(m) => SEEN.with(|s| s.borrow_mut().push(m)),
            Err(_) => panic!("timed out waiting for {want:?}"),
        }
    }
}

#[test]
fn tcp_and_udp_loopback() {
    let (tx, rx) = channel();
    let server = Server::new(8192, 8192, Arc::new(Ser));
    server.add_listener(Arc::new(Recorder { tag: "server", tx: Mutex::new(tx.clone()) }));
    server.bind_udp(47391, 47392).unwrap();
    server.start();

    let client = Client::new(8192, 8192, Arc::new(Ser));
    client.add_listener(Arc::new(Recorder { tag: "client", tx: Mutex::new(tx) }));
    client.start();
    client.connect_host_udp(3000, "127.0.0.1", 47391, 47392).unwrap();
    expect(&rx, "client connected true");
    expect(&rx, "server connected true");
    assert!(client.is_connected());
    assert_eq!(server.get_connections().len(), 1);
    let sc = server.get_connections()[0].clone();
    assert_eq!(sc.get_id(), client.get_id());
    assert_eq!(sc.get_remote_address_tcp().unwrap().ip().to_string(), "127.0.0.1");

    client.send_tcp(&"hello tcp".to_string());
    expect(&rx, "server got hello tcp");
    expect(&rx, "client got welcome");

    client.send_udp(&"hello udp".to_string());
    expect(&rx, "server got hello udp");

    server.send_to_all_tcp(&"broadcast tcp".to_string());
    expect(&rx, "client got broadcast tcp");
    server.send_to_all_udp(&"broadcast udp".to_string());
    expect(&rx, "client got broadcast udp");

    // a large object over several socket reads
    let big = "x".repeat(6000);
    client.send_tcp(&big);
    expect(&rx, &format!("server got {big}"));

    client.update_return_trip_time();
    expect(&rx, "client pong");
    assert!(client.get_return_trip_time() >= 0);

    client.stop();
    expect(&rx, "client disconnected closed");
    expect(&rx, "server disconnected closed");
    server.stop();
}
