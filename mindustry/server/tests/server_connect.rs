//! Starts the dedicated server binary, hosts a map and connects a minimal arcnet client: the server must stream the world.
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use arc_ext_arcnet::net::client::Client;
use arc_ext_arcnet::net::connection::Connection;
use arc_ext_arcnet::net::dc_reason::DcReason;
use arc_ext_arcnet::net::end_point::EndPoint;
use arc_ext_arcnet::net::net_listener::NetListener;
use arc_ext_arcnet::net::net_serializer::NetObject;
use mindustry::net::arc_net_provider::{PacketSerializer, ReceivedPacket, SentPacket};
use mindustry::net::net::Net;
use mindustry::net::packets::{ConnectPacket, StreamBegin, StreamChunk};

enum Event {
    Connected,
    Disconnected(String),
    Begin { total: i32, type_: i8 },
    Chunk(Vec<u8>),
    Other(String),
}

struct Listener(Mutex<Sender<Event>>);

impl NetListener for Listener {
    fn connected(&self, _c: &Arc<Connection>) {
        let _ = self.0.lock().unwrap().send(Event::Connected);
    }

    fn disconnected(&self, _c: &Arc<Connection>, reason: DcReason) {
        let _ = self.0.lock().unwrap().send(Event::Disconnected(format!("{reason:?}")));
    }

    fn received(&self, _c: &Arc<Connection>, o: NetObject) {
        let Some(p) = o.downcast_ref::<ReceivedPacket>().and_then(|r| r.0.lock().unwrap().take()) else { return };
        let tx = self.0.lock().unwrap();
        if let Some(b) = p.as_any().downcast_ref::<StreamBegin>() {
            let _ = tx.send(Event::Begin { total: b.total, type_: b.type_ });
        } else if let Some(c) = p.as_any().downcast_ref::<StreamChunk>() {
            let _ = tx.send(Event::Chunk(c.data.clone()));
        } else {
            let _ = tx.send(Event::Other(format!("{:?}", p.as_any().type_id())));
        }
    }
}

#[test]
fn server_streams_the_world() {
    let dir = std::env::temp_dir().join(format!("mindustry_server_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_mindustry-server"))
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("server binary");
    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (lines_tx, lines_rx) = channel::<String>();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = lines_tx.send(line);
        }
    });

    let wait_for = |needle: &str, secs: u64| -> bool {
        let deadline = std::time::Instant::now() + Duration::from_secs(secs);
        while std::time::Instant::now() < deadline {
            if let Ok(line) = lines_rx.recv_timeout(Duration::from_millis(200)) {
                // drop the ANSI colors
                let mut plain = String::new();
                let mut chars = line.chars();
                while let Some(c) = chars.next() {
                    if c == '\u{1b}' {
                        for c in chars.by_ref() {
                            if c.is_ascii_alphabetic() {
                                break;
                            }
                        }
                    } else {
                        plain.push(c);
                    }
                }
                println!("server: {plain}");
                if plain.contains(needle) {
                    return true;
                }
            }
        }
        false
    };

    assert!(wait_for("Server loaded", 60), "the server did not start");
    writeln!(stdin, "host Fortress").unwrap();
    assert!(wait_for("Opened a server on port", 120), "the server did not open");

    // the client: the version of the connect packet is the server's (160.8)
    mindustry::core::version::Version::get().build = 160;
    let (tx, rx) = channel();
    let client = Client::new(16384, 25_000, Arc::new(PacketSerializer));
    client.add_listener(Arc::new(Listener(Mutex::new(tx))));
    let runner = client.clone();
    std::thread::spawn(move || runner.run());
    client.connect_host_udp(5000, "127.0.0.1", 6567, 6567).expect("connect");

    let connect = ConnectPacket {
        version: 160,
        version_type: Some("official".into()),
        name: Some("tester".into()),
        locale: Some("en".into()),
        usid: Some("AAAAAAAAAAA=".into()),
        uuid: Some("AAAAAAAAAAA=".into()),
        color: 0x11223344,
        ..Default::default()
    };
    client.send_tcp(&SentPacket(Arc::new(connect)));

    let world_id = Net::packet_id_world_stream() as i8;
    let mut total = None;
    let mut data = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while std::time::Instant::now() < deadline {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::Begin { total: t, type_ }) => {
                println!("stream begin: {t} bytes, type {type_}");
                if type_ == world_id {
                    total = Some(t as usize);
                }
            }
            Ok(Event::Chunk(c)) => {
                data.extend_from_slice(&c);
                if total.is_some_and(|t| data.len() >= t) {
                    break;
                }
            }
            Ok(Event::Disconnected(r)) => panic!("disconnected: {r}"),
            Ok(Event::Connected) | Ok(Event::Other(_)) => {}
            Err(_) => {}
        }
    }

    // the world is loaded: confirm the connection, the player joins and its core spawns a unit
    client.send_tcp(&SentPacket(Arc::new(mindustry::gen_::call::ConnectConfirmCallPacket::default())));
    assert!(wait_for("tester has connected", 20), "the player never joined");
    std::thread::sleep(Duration::from_secs(3));
    writeln!(stdin, "players").unwrap();
    assert!(wait_for("tester", 10), "the player is not listed");
    writeln!(stdin, "status").unwrap();
    assert!(wait_for("1 units", 10), "the player's unit did not spawn");

    let _ = writeln!(stdin, "exit");
    let _ = child.kill();
    let _ = child.wait();

    let total = total.expect("the world stream never began");
    assert_eq!(data.len(), total, "incomplete world stream");
    let mut raw = Vec::new();
    arc_core::rt::zip::InflaterInputStream::new(&data[..]).read_to_end(&mut raw).expect("the world data inflates");
    println!("world data: {} bytes compressed, {} inflated", data.len(), raw.len());
    assert!(raw.len() > 1000);
}
