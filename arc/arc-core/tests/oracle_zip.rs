//! Interop test against Java (golden: oracle/golden/ZipOracle.txt): streams compressed by Java's
//! DeflaterOutputStream/FastDeflaterOutputStream must decompress to the same data here.
use std::io::Read;

use arc_core::rt::jio::{DataInput, DataInputStream};
use arc_core::rt::zip::{Crc32, InflaterInputStream};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn java_streams_decompress() {
    let data: Vec<u8> = (0..20000u32).map(|i| (i * 7 % 251) as u8).collect();
    for line in include_str!("../../../oracle/golden/ZipOracle.txt").lines() {
        let (name, payload) = line.split_once(' ').unwrap();
        if name.starts_with("chunk") {
            let mut out = Vec::new();
            InflaterInputStream::new(&unhex(payload)[..]).read_to_end(&mut out).unwrap();
            assert_eq!(out, data, "{name}");
        } else if name == "fast" {
            let bytes = unhex(payload);
            let mut inp = DataInputStream::new(InflaterInputStream::new(&bytes[..]));
            for i in 0..3000 {
                assert_eq!(inp.read_int().unwrap(), i * 31);
                assert_eq!(inp.read_utf().unwrap(), format!("tile{}", i % 17));
                assert_eq!(inp.read_short().unwrap(), i as i16);
                assert_eq!(inp.read_byte().unwrap(), (i % 3) as i8);
            }
            assert_eq!(inp.read_stream_byte().unwrap(), -1);
        } else if name == "crc32" {
            let mut c = Crc32::new();
            c.update(&data);
            assert_eq!(c.get_value().to_string(), payload);
        }
    }
}
