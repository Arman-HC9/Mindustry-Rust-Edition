//! `ArcNetProvider.PacketSerializer`: framing, LZ4 compression and framework messages round-trip.
use std::sync::{Arc, Mutex};

use arc_core::rt::nio::ByteBuffer;
use arc_ext_arcnet::net::framework_message::{Ping, RegisterTCP};
use arc_ext_arcnet::net::net_serializer::NetSerializer;
use mindustry::net::arc_net_provider::{PacketSerializer, ReceivedPacket, SentPacket};
use mindustry::net::packets::{ConnectPacket, StreamChunk};

fn round_trip(ser: &PacketSerializer, object: SentPacket) -> (Box<dyn mindustry::net::packet::Packet>, Vec<u8>) {
    let mut buffer = ByteBuffer::allocate(40_000);
    ser.write(&mut buffer, &object);
    buffer.flip();
    let wire = buffer.as_slice()[..buffer.limit() as usize].to_vec();
    let read = ser.read(&mut buffer).expect("object");
    let received = read.downcast_ref::<ReceivedPacket>().expect("packet");
    let p = received.0.lock().unwrap().take().expect("taken");
    (p, wire)
}

#[test]
fn serializer() {
    let ser = PacketSerializer;

    // an uncompressed stream chunk: [id][len u16][0][data]
    let chunk = StreamChunk { id: 7, data: (0..200u32).map(|i| i as u8).collect() };
    let (p, wire) = round_trip(&ser, SentPacket(Arc::new(chunk)));
    let got = p.as_any().downcast_ref::<StreamChunk>().expect("chunk");
    assert_eq!(got.id, 7);
    assert_eq!(got.data.len(), 200);
    assert_eq!(wire[3], 0);
    assert_eq!(((wire[1] as usize) << 8) | wire[2] as usize, 4 + 2 + 200); // id + data length prefix + data

    // a compressed packet (> 36 bytes)
    let connect = ConnectPacket {
        version: 160,
        version_type: Some("official".into()),
        mods: vec![Some("a-very-long-mod-name-number-one".into()), Some("a-very-long-mod-name-number-one".into())],
        name: Some("player".into()),
        locale: Some("en".into()),
        uuid: Some("AAAAAAAAAAA=".into()),
        usid: Some("usid-usid-usid-usid-usid-usid".into()),
        mobile: false,
        color: 0x11223344,
    };
    let (p, wire) = round_trip(&ser, SentPacket(Arc::new(connect)));
    assert_eq!(wire[3], 1, "compressed");
    let got = p.as_any().downcast_ref::<ConnectPacket>().expect("connect");
    assert_eq!(got.name.as_deref(), Some("player"));
    assert_eq!(got.mods.len(), 2);
    assert_eq!(got.color, 0x11223344);

    // framework messages
    let mut buffer = ByteBuffer::allocate(64);
    ser.write(&mut buffer, &Ping::new(5, true));
    ser.write(&mut buffer, &RegisterTCP::new(9));
    buffer.flip();
    assert_eq!(buffer.as_slice()[..buffer.limit() as usize], [0xfe, 0, 0, 0, 0, 5, 1, 0xfe, 4, 0, 0, 0, 9]);
    let a = ser.read(&mut buffer).unwrap();
    let ping = a.downcast_ref::<Ping>().expect("ping");
    assert!(ping.is_reply() && ping.id() == 5);
    let b = ser.read(&mut buffer).unwrap();
    assert_eq!(b.downcast_ref::<RegisterTCP>().unwrap().connection_id(), 9);
    let _ = Mutex::new(0);
}
