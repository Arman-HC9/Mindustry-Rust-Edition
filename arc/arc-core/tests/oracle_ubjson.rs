//! Oracle for arc.util.serialization UBJsonWriter/UBJsonReader/Base64Coder (golden: oracle/golden/UBJsonOracle.txt).
use std::panic::{catch_unwind, AssertUnwindSafe};

use arc_core::util::serialization::base64_coder::{Base64Coder, REGULAR_MAP};
use arc_core::util::serialization::base_json_writer::{BaseJsonWriter, JsonPrimitive as P};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_writer::OutputType;
use arc_core::util::serialization::ub_json_reader::UBJsonReader;
use arc_core::util::serialization::ub_json_writer::UBJsonWriter;

const GOLDEN: &str = include_str!("../../../oracle/golden/UBJsonOracle.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap()).collect()
}

fn t(f: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(s) => s,
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
            match msg.split_once(": ") {
                Some((cls, rest)) => format!("E:{cls}:{rest}"),
                None => format!("E:{msg}:null"),
            }
        }
    }
}

/// `UBJsonReader.parse(InputStream)`: IOExceptions are wrapped (message ""), ArcRuntimeExceptions pass through.
fn parse_ub(bytes: &[u8]) -> String {
    let mut r: &[u8] = bytes;
    match UBJsonReader::new().parse(&mut r) {
        Ok(v) => v.to_json(OutputType::json).unwrap_or("null".into()),
        Err(e) => {
            let s = e.to_string();
            match s.strip_prefix("ArcRuntimeException: ") {
                Some(m) => format!("E:ArcRuntimeException:{m}"),
                None => "E:SerializationException:".into(),
            }
        }
    }
}

#[test]
fn ubjson_matches_java() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut out: Vec<String> = Vec::new();

    let mut w = UBJsonWriter::new(Vec::<u8>::new());
    w.object().unwrap();
    w.set("b", P::Byte(-5)).unwrap();
    w.set("s", P::Short(1234)).unwrap();
    w.set("i", P::Int(123456789)).unwrap();
    w.set("l", P::Long(-9876543210)).unwrap();
    w.set("f", P::Float(1.5)).unwrap();
    w.set("d", P::Double(std::f64::consts::PI)).unwrap();
    w.set("t", P::Bool(true)).unwrap();
    w.set("ch", P::Char('Z' as u16)).unwrap();
    w.set("str", "héllo".into()).unwrap();
    w.set("long", "x".repeat(200).into()).unwrap();
    w.set_null("nul").unwrap();
    w.set_bytes("ba", &[1, -2, 3]).unwrap();
    w.set_shorts("sa", &[-1, 2]).unwrap();
    w.set_ints("ia", &[7, -8]).unwrap();
    w.set_longs("la", &[1 << 40]).unwrap();
    w.set_floats("fa", &[0.25, f32::NAN]).unwrap();
    w.set_doubles("da", &[-0.0]).unwrap();
    w.set_bools("za", &[true, false]).unwrap();
    w.set_chars("ca", &['a' as u16, 'é' as u16]).unwrap();
    w.set_strs("stra", &["x", "yy", ""]).unwrap();
    w.set("obj", P::Int(9)).unwrap();
    w.array_named("arr").unwrap();
    w.value(P::Int(1)).unwrap();
    w.value("two".into()).unwrap();
    w.object().unwrap();
    w.set("k", P::Long(1)).unwrap();
    w.pop().unwrap();
    w.pop().unwrap();
    w.object_named("empty").unwrap();
    w.pop().unwrap();
    w.name(&"n".repeat(130)).unwrap();
    w.value(P::Bool(false)).unwrap();
    let err1 = match w.value(P::Int(1)) {
        Ok(()) => "none".to_string(),
        Err(e) => format!("E:{}", e.to_string().replacen(": ", ":", 1)),
    };
    w.close().unwrap();
    let bytes = w.into_inner();
    out.push(format!("write {} | {err1}", hex(&bytes)));
    let mut r: &[u8] = &bytes;
    let v = UBJsonReader::new().parse(&mut r).unwrap();
    out.push(format!("read {}", v.to_json(OutputType::json).unwrap()));
    out.push(format!(
        "readtypes {} {} {} {} {}",
        v.get("ba").unwrap().child().unwrap().type_(),
        v.get("fa").unwrap().child().unwrap().type_(),
        v.get("ch").unwrap().type_(),
        v.get("ca").unwrap().child().unwrap().next().unwrap().as_long(),
        v.get("stra").unwrap().size()
    ));

    let src = JsonReader::new().parse("{a:1,b:[1.5,true,null,\"s\"],c:{d:{}},e:[]}");
    let mut w2 = UBJsonWriter::new(Vec::<u8>::new());
    w2.value_json(&src).unwrap();
    w2.close().unwrap();
    let b2 = w2.into_inner();
    out.push(format!("jsonvalue {} {}", hex(&b2), parse_ub(&b2)));

    for line in GOLDEN.lines().filter(|l| l.starts_with("raw ")) {
        let r = line[4..].split(' ').next().unwrap();
        out.push(format!("raw {r} -> {}", parse_ub(&unhex(r))));
    }

    let mut big = vec![0u8; 100];
    for (i, b) in big.iter_mut().enumerate() {
        *b = (i as i32 * 37) as u8;
    }
    let datas: Vec<Vec<u8>> =
        vec![vec![], vec![1], vec![1, 2], vec![1, 2, 3], vec![0xff, 0xfe, 0xfd, 0xfc], b"Hello, World!".to_vec(), big];
    for d in &datas {
        out.push(format!(
            "b64 {} {} {} {} {}",
            hex(d),
            Base64Coder::encode(d),
            Base64Coder::encode_urlsafe(d, true),
            Base64Coder::encode_lines(d).replace('\n', "|"),
            hex(&Base64Coder::decode(&Base64Coder::encode(d)))
        ));
    }
    out.push(format!(
        "b64s {} {} {} {} {}",
        Base64Coder::encode_string("héllo wörld?>"),
        Base64Coder::encode_string_urlsafe("héllo wörld?>", true),
        Base64Coder::decode_string("aMOpbGxvIHfDtnJsZD8+"),
        Base64Coder::decode_string_urlsafe("aMOpbGxvIHfDtnJsZD8-", true),
        hex(&Base64Coder::decode_lines(" AQ ID\nBA==\r\n"))
    ));
    out.push(format!(
        "b64e {} {} {} {} {} {}",
        t(|| hex(&Base64Coder::decode("abc"))),
        t(|| hex(&Base64Coder::decode("ab$d"))),
        t(|| hex(&Base64Coder::decode("abé="))),
        t(|| hex(&Base64Coder::decode("A==="))),
        t(|| hex(&Base64Coder::decode("===="))),
        t(|| Base64Coder::encode_lines_full(&[1], 0, 1, 1, "\n", &REGULAR_MAP.encoding_map)),
    ));

    let _ = std::panic::take_hook();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    let out: Vec<String> = out.join("\n").lines().map(str::to_string).collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
