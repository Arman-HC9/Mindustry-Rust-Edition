//! DiscordRPC against a fake Discord client: handshake, SET_ACTIVITY, an ACTIVITY_JOIN dispatch, close.
#![cfg(unix)]
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use arc_ext_discord::discord::discord_rpc::{DiscordRPC, PipeStatus, RichPresence, ON_ACTIVITY_JOIN, ON_READY};

fn read_packet(s: &mut UnixStream) -> (i32, String) {
    let mut header = [0u8; 8];
    s.read_exact(&mut header).unwrap();
    let op = i32::from_le_bytes(header[0..4].try_into().unwrap());
    let len = i32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
    let mut data = vec![0; len];
    s.read_exact(&mut data).unwrap();
    (op, String::from_utf8(data).unwrap())
}

fn write_packet(s: &mut UnixStream, op: i32, json: &str) {
    let mut b = op.to_le_bytes().to_vec();
    b.extend_from_slice(&(json.len() as i32).to_le_bytes());
    b.extend_from_slice(json.as_bytes());
    s.write_all(&b).unwrap();
}

#[test]
fn rich_presence_over_ipc() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("discord-ipc-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // SAFETY: single-threaded at this point; the variable is read by DiscordRPC.connect.
    unsafe { std::env::set_var("XDG_RUNTIME_DIR", &dir) };
    let listener = UnixListener::bind(dir.join("discord-ipc-0")).unwrap();

    let (tx, rx) = mpsc::channel::<String>();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let (op, hello) = read_packet(&mut s);
        tx.send(format!("{op} {hello}")).unwrap();
        write_packet(&mut s, 1, "{\"cmd\":\"DISPATCH\",\"evt\":\"READY\"}");
        let (op, activity) = read_packet(&mut s);
        tx.send(format!("{op} {activity}")).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        write_packet(&mut s, 1, "{\"cmd\":\"DISPATCH\",\"evt\":\"ACTIVITY_JOIN\",\"data\":{\"secret\":\"s3cr3t\"}}");
        let (op, close) = read_packet(&mut s);
        tx.send(format!("{op} {close}")).unwrap();
    });

    let (jtx, jrx) = mpsc::channel::<String>();
    let jtx = std::sync::Mutex::new(jtx);
    *ON_ACTIVITY_JOIN.write().unwrap() = Some(Arc::new(move |secret| jtx.lock().unwrap().send(secret.unwrap()).unwrap()));
    let (rtx, rrx) = mpsc::channel::<()>();
    let rtx = std::sync::Mutex::new(rtx);
    *ON_READY.write().unwrap() = Some(Arc::new(move || rtx.lock().unwrap().send(()).unwrap()));

    DiscordRPC::connect(123456789).unwrap();
    rrx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(DiscordRPC::get_status(), PipeStatus::connected);
    let hello = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(hello.starts_with("0 ") && hello.contains("\"client_id\":\"123456789\"") && hello.contains("\"nonce\""), "{hello}");

    DiscordRPC::send(Some(&RichPresence { state: Some("Testing".into()), ..RichPresence::default() }));
    let activity = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(activity.starts_with("1 ") && activity.contains("SET_ACTIVITY") && activity.contains("\"state\":\"Testing\""), "{activity}");
    assert!(activity.contains(&format!("\"pid\":{}", std::process::id())), "{activity}");

    assert_eq!(jrx.recv_timeout(Duration::from_secs(5)).unwrap(), "s3cr3t");

    DiscordRPC::close();
    let close = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(close.starts_with("2 "), "{close}");
    server.join().unwrap();
    assert_ne!(DiscordRPC::get_status(), PipeStatus::connected);
}
