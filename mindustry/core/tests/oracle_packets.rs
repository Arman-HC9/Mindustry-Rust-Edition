//! Oracle for the byte formats of ConnectPacket, StreamBegin and StreamChunk (golden: oracle/golden/PacketsOracle.txt).
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry::net::packet::Packet;
use mindustry::net::packets::{ConnectPacket, StreamBegin, StreamChunk};

const GOLDEN: &str = include_str!("../../../oracle/golden/PacketsOracle.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn bytes(p: &dyn Packet) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut out));
        p.write(&mut w);
    }
    out
}

#[test]
fn oracle_packets() {
    let c = ConnectPacket {
        version_type: Some("official".into()),
        name: Some("Hé ŝomeone\u{0}".into()),
        locale: Some("fr".into()),
        usid: None,
        uuid: Some("AQIDBAUGBwg=".into()),
        mobile: true,
        color: 0xffd37fff_u32 as i32,
        mods: vec![Some("mod-a".into()), None, Some("日本".into())],
        ..Default::default()
    };
    let cb = bytes(&c);
    let mut out = vec![format!("connect {}", hex(&cb))];

    let mut r = ConnectPacket::default();
    r.read(&mut Reads::new(DataInputStream::new(&cb[..])));
    let s = |o: &Option<String>| o.clone().unwrap_or_else(|| "null".into());
    out.push(format!(
        "read {} {} {} {} {} {} {} {} [{}]",
        r.version,
        s(&r.version_type),
        s(&r.name),
        s(&r.locale),
        s(&r.usid),
        s(&r.uuid),
        r.mobile,
        r.color,
        r.mods.iter().map(s).collect::<Vec<_>>().join(", ")
    ));

    let mut b = StreamBegin::new();
    b.id = 7;
    b.total = 123456;
    b.type_ = 2;
    out.push(format!("begin {}", hex(&bytes(&b))));

    let ch = StreamChunk { id: 7, data: vec![1, 2, 3, 0xff, 0x80] };
    out.push(format!("chunk {}", hex(&bytes(&ch))));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}
