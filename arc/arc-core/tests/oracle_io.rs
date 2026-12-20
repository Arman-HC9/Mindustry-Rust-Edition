//! Oracle for arc.util.io (golden: oracle/golden/IoOracle.txt).
use std::io::Read;

use arc_core::rt::java::float_to_string;
use arc_core::rt::jio::{ByteArrayInputStream, DataInput, DataInputStream, DataOutput, DataOutputStream};
use arc_core::rt::nio::{ByteBuffer, ByteOrder};
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::io::byte_buffer_input::ByteBufferInput;
use arc_core::util::io::byte_buffer_output::ByteBufferOutput;
use arc_core::util::io::counter_input_stream::CounterInputStream;
use arc_core::util::io::crc::CRC;
use arc_core::util::io::little_endian_input_stream::LittleEndianInputStream;
use arc_core::util::io::properties_utils::PropertiesUtils;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn esc(s: &str) -> String {
    s.replace('\n', "\\n").replace('\t', "\\t").replace('\u{0}', "\\0")
}

#[test]
fn io_matches_java() {
    let mut out: Vec<String> = Vec::new();

    let mut bo: Vec<u8> = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bo));
        w.l(-1234567890123);
        w.i(0xdeadbeefu32 as i32);
        w.s(-2);
        w.b(200);
        w.bool(true);
        w.f(f32::from_bits(0x7fc00001));
        w.f(-0.5);
        w.d(std::f64::consts::PI);
        w.str("héllo\u{0}€😀");
        w.b_all(&[1, 2, 3]);
    }
    out.push(format!("writes {}", hex(&bo)));
    {
        let mut r = Reads::new(DataInputStream::new(&bo[..]));
        let l = r.l();
        let i = r.i();
        let us = r.us();
        let ub = r.ub();
        let bl = r.bool();
        let f1 = r.f().to_bits() as i32;
        let f2 = r.f();
        let d = r.d();
        let sl = r.str().encode_utf16().count();
        let b = r.b();
        let e1 = r.check_eof();
        let e2 = r.check_eof();
        let e3 = r.check_eof();
        out.push(format!("reads {l} {i} {us} {ub} {bl} {f1} {} {d:?} {sl} {b} {e1} {e2} {e3}", float_to_string(f2)));
    }

    let mut buf = ByteBuffer::allocate(64);
    buf.set_order(ByteOrder::LittleEndian);
    {
        let mut bbo = ByteBufferOutput::new(&mut buf);
        bbo.write_int(0x01020304).unwrap();
        bbo.write_short(-3).unwrap();
        bbo.write_float(f32::from_bits(0x7fc00001)).unwrap();
        bbo.write_long(42).unwrap();
        bbo.write_utf("ab€").unwrap();
        bbo.write_boolean(true).unwrap();
    }
    out.push(format!("bbo {} {}", buf.position(), hex(&buf.as_slice()[..buf.position() as usize])));
    buf.flip();
    {
        let mut bbi = ByteBufferInput::new(&mut buf);
        out.push(format!(
            "bbi {} {} {} {} {} {} {} {} {} {} {}",
            bbi.read_int().unwrap(),
            bbi.read_unsigned_short().unwrap(),
            bbi.read_float().unwrap().to_bits() as i32,
            bbi.read_long().unwrap(),
            bbi.read_unsigned_short().unwrap(),
            bbi.read_byte().unwrap(),
            bbi.read_byte().unwrap(),
            bbi.read_unsigned_byte().unwrap(),
            bbi.read_unsigned_byte().unwrap(),
            bbi.read_unsigned_byte().unwrap(),
            bbi.read_boolean().unwrap()
        ));
    }
    let mut bb2 = ByteBuffer::allocate(16);
    ByteBufferOutput::new(&mut bb2).write_utf("ab€").unwrap();
    bb2.flip();
    out.push(format!("bbutf {}", ByteBufferInput::new(&mut bb2).read_utf().unwrap()));

    let le_bytes: [u8; 13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0xff, 0xfe, 11];
    let mut le = LittleEndianInputStream::new(&le_bytes[..]);
    out.push(format!(
        "le {} {} {} {} {}",
        le.read_int().unwrap(),
        le.read_short().unwrap(),
        le.read_unsigned_short().unwrap(),
        le.read_short().unwrap(),
        le.read_int().unwrap()
    ));

    let mut crc = CRC::new();
    crc.update(&bo);
    out.push(format!("crc {}", crc.get_digest()));

    let mut cin = CounterInputStream::new(ByteArrayInputStream::new(vec![0u8; 10]));
    let _ = cin.read(&mut [0u8; 4]).unwrap();
    cin.read_byte().unwrap();
    cin.skip(3).unwrap();
    let _ = cin.read(&mut [0u8; 8]).unwrap();
    let _ = cin.read(&mut [0u8; 8]).unwrap();
    cin.read_byte().unwrap();
    out.push(format!("counter {}", cin.count));

    let props = "# comment\n! other\nkey1 = value one\nkey2:value\\\n    continued\nkey\\ 3   spaced\n\\u0041B=\\u00e9\\t\\n\nempty\n  =novalue\nlast\\";
    let mut map: ObjectMap<String, String> = ObjectMap::new();
    PropertiesUtils::load(&mut map, props);
    let mut keys: Vec<String> = map.keys().cloned().collect();
    keys.sort();
    for k in keys {
        out.push(format!("prop [{k}]=[{}]", esc(map.get(&k).unwrap())));
    }

    let mut plain: ObjectMap<String, String> = ObjectMap::new();
    plain.ensure_capacity(3);
    plain.put("a b".into(), " lead=x:y#!".into());
    plain.put("uni".into(), "é€\\".into());
    plain.put("nl".into(), "1\n2\r3\t4\u{c}".into());
    let mut sw = String::new();
    PropertiesUtils::store(&plain, &mut sw, Some("Comment\nline2 € \r\n#x"));
    out.push(format!("store {}", sw.replace('\n', "|")));
    let mut sw = String::new();
    PropertiesUtils::store_date(&plain, &mut sw, None, true);
    out.push(format!("storeu {}", sw.replace('\n', "|")));

    let golden: Vec<&str> = include_str!("../../../oracle/golden/IoOracle.txt").lines().collect();
    assert_eq!(out.len(), golden.len(), "{out:#?}");
    for (a, b) in out.iter().zip(golden.iter()) {
        assert_eq!(a, b);
    }
}
