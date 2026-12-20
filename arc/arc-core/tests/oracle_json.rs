//! Oracle for arc.util.serialization JsonReader/JsonValue/JsonWriter (golden: oracle/golden/JsonOracle.txt).
use std::panic::{catch_unwind, AssertUnwindSafe};

use arc_core::rt::java::{double_to_string, float_to_string};
use arc_core::util::serialization::base_json_writer::{BaseJsonWriter, JsonPrimitive as P};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_value::{JsonValue, PrettyPrintSettings, ValueType};
use arc_core::util::serialization::json_writer::{JsonWriter, OutputType};

const GOLDEN: &str = include_str!("../../../oracle/golden/JsonOracle.txt");

fn esc(s: Option<&str>) -> String {
    match s {
        None => "<null>".into(),
        Some(s) => s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r"),
    }
}

fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Runs `f`; a panic becomes `E:` + the exception message (the part after `"XxxException: "`).
fn t(f: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(s) => s,
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
            let msg = match msg.split_once(": ") {
                Some((cls, rest)) if cls.ends_with("Exception") => rest.to_string(),
                _ => msg,
            };
            format!("E:{msg}")
        }
    }
}

fn opt(v: Option<JsonValue>) -> String {
    v.map_or("null".into(), |v| v.to_string())
}

fn list<T>(v: &[T], f: impl Fn(&T) -> String) -> String {
    format!("[{}]", v.iter().map(f).collect::<Vec<_>>().join(", "))
}

fn walk(v: &JsonValue, out: &mut Vec<String>) {
    let mut sb = format!("node {} {} {} {}", esc(Some(&v.trace())), v.type_(), v.size(), esc(v.name().as_deref()));
    if v.is_value() {
        sb += &format!(" s={}", esc(v.as_string().as_deref()));
        sb += &format!(" f={} d={} l={}", t(|| format!("f{}", float_to_string(v.as_float()))), t(|| double_to_string(v.as_double())), t(|| v.as_long().to_string()));
        sb += &format!(" i={} z={} b={}", t(|| v.as_int().to_string()), t(|| v.as_boolean().to_string()), t(|| v.as_byte().to_string()));
        sb += &format!(" sh={} c={}", t(|| v.as_short().to_string()), t(|| format!("c{}", v.as_char())));
    } else {
        sb += &format!(" sa={}", t(|| list(&v.as_string_array(), |s| s.clone().unwrap_or("null".into()))));
        sb += &format!(" fa={}", t(|| list(&v.as_float_array(), |f| float_to_string(*f))));
        sb += &format!(" ia={}", t(|| list(&v.as_int_array(), |i| i.to_string())));
        sb += &format!(" za={}", t(|| list(&v.as_boolean_array(), |b| b.to_string())));
        sb += &format!(" as={}", t(|| v.as_string().unwrap_or("null".into())));
    }
    // Java's toString() returns null for an unnamed null value; Display writes "null".
    let shown = if v.is_null() && v.name().is_none() { None } else { Some(v.to_string()) };
    sb += &format!(" str={}", esc(shown.as_deref()));
    out.push(sb);
    let mut c = v.child();
    while let Some(ch) = c {
        walk(&ch, out);
        c = ch.next();
    }
}

#[test]
fn json_matches_java() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut out: Vec<String> = Vec::new();
    let inputs: Vec<String> = GOLDEN.lines().filter_map(|l| l.strip_prefix("IN ")).map(unesc).collect();
    assert_eq!(inputs.len(), 29);

    for input in &inputs {
        out.push(format!("IN {}", esc(Some(input))));
        let data: Vec<u16> = input.encode_utf16().collect();
        let root = match JsonReader::new().try_parse_chars_opt(&data, 0, data.len() as i32) {
            Err(e) => {
                out.push(format!("ERR {}", esc(e.get_message().as_deref())));
                continue;
            }
            Ok(None) => {
                out.push("NULL".into());
                continue;
            }
            Ok(Some(r)) => r,
        };
        for &ot in OutputType::values() {
            out.push(format!("json {ot} {}", esc(Some(&t(|| root.to_json(ot).unwrap_or("null".into()))))));
            out.push(format!("pp {ot} {}", esc(Some(&t(|| root.pretty_print(ot, 0))))));
            out.push(format!("pp60 {ot} {}", esc(Some(&t(|| root.pretty_print(ot, 60))))));
            let set = PrettyPrintSettings { output_type: ot, single_line_columns: 40, wrap_numeric_arrays: true };
            out.push(format!("ppw {ot} {}", esc(Some(&t(|| root.pretty_print_settings(&set))))));
            out.push(format!(
                "ppwriter {ot} {}",
                esc(Some(&t(|| {
                    let mut w: Vec<u8> = Vec::new();
                    root.pretty_print_to(ot, &mut w).unwrap();
                    String::from_utf8(w).unwrap()
                })))
            ));
        }
        walk(&root, &mut out);
        out.push(format!(
            "get {} | {} | {} | {} | {} | {} | {}",
            opt(root.get_index(0)),
            opt(root.get_index(2)),
            opt(root.get_index(99)),
            opt(root.get("A")),
            root.has("b"),
            root.has_child("a"),
            opt(root.get_child("a"))
        ));
        out.push(format!(
            "getters {} {} {} {} {} {} {} {} {}",
            t(|| root.get_string_or("a", "def").unwrap_or("null".into())),
            t(|| format!("f{}", float_to_string(root.get_float_or("a", 7.0)))),
            t(|| root.get_int_or("zz", 9).to_string()),
            t(|| root.get_string("zz").unwrap_or("null".into())),
            t(|| root.get_int_index(1).to_string()),
            t(|| root.get_string_index(50).unwrap_or("null".into())),
            t(|| root.require("nope").to_string()),
            t(|| root.require_index(77).to_string()),
            t(|| root.get_boolean_or("a", false).to_string()),
        ));
    }

    let r = JsonReader::new().parse("{a:1,b:2,c:3,d:4}");
    out.push(format!(
        "remove {} {} {} {} {}",
        opt(r.remove("B")),
        opt(r.remove_index(0)),
        opt(r.remove("zz")),
        r.to_json(OutputType::json).unwrap(),
        r.size()
    ));
    let mut it = r.iter();
    it.next();
    it.remove();
    let first = r.child().unwrap();
    out.push(format!("iterremove {} {} {} {}", r.to_json(OutputType::json).unwrap(), r.size(), opt(first.prev()), first.trace()));
    let built = JsonValue::new(ValueType::object);
    built.add_child_named(Some("x"), JsonValue::from_double(1.25));
    built.add_child_named(Some("y"), JsonValue::from_string(Some("s t")));
    let arr = JsonValue::new(ValueType::array);
    arr.add_child(JsonValue::from_bool(true));
    arr.add_child(JsonValue::from_string(None));
    arr.add_child(JsonValue::from_long_str(5, Some("005")));
    built.add_child_named(Some("z.w"), arr.clone());
    let third = arr.child().unwrap().next().unwrap().next().unwrap();
    out.push(format!(
        "built {} {} {} {} {}",
        built.to_json(OutputType::minimal).unwrap(),
        built.size(),
        third.trace(),
        third.as_string().unwrap(),
        built
    ));

    for &ot in OutputType::values() {
        for quote_long in [false, true] {
            let mut w = JsonWriter::new(Vec::<u8>::new());
            w.set_output_type(ot);
            w.set_quote_long_values(quote_long);
            w.object().unwrap();
            w.set("int", P::Int(5)).unwrap();
            w.set("dbl", P::Double(2.0)).unwrap();
            w.set("dblf", P::Double(2.5)).unwrap();
            w.set("flt", P::Float(1.5)).unwrap();
            w.set("big", P::Double(1e20)).unwrap();
            w.set("nan", P::Double(f64::NAN)).unwrap();
            w.set("long", P::Long(123)).unwrap();
            w.set("str", "hello world".into()).unwrap();
            w.set("q", "a\"b\\c\nd\te".into()).unwrap();
            w.set("t", "true".into()).unwrap();
            w.set("n", P::Null).unwrap();
            w.set("b", P::Bool(true)).unwrap();
            w.set("ch", P::Char('x' as u16)).unwrap();
            w.set("sp", "end ".into()).unwrap();
            w.set("br", "a]b".into()).unwrap();
            w.set("emp", "".into()).unwrap();
            w.set("sh", P::Short(3)).unwrap();
            w.set("by", P::Byte(-4)).unwrap();
            w.array_named("arr").unwrap();
            w.value(P::Int(1)).unwrap();
            w.value("two".into()).unwrap();
            w.object().unwrap();
            w.set("k", "v".into()).unwrap();
            w.pop().unwrap();
            w.array().unwrap();
            w.pop().unwrap();
            w.pop().unwrap();
            w.object_named("nested name").unwrap();
            w.set("weird:name", P::Int(1)).unwrap();
            w.pop().unwrap();
            let msg = |e: std::io::Error| e.to_string().split_once(": ").unwrap().1.to_string();
            let err1 = w.value(P::Int(1)).map(|_| "none".to_string()).unwrap_or_else(msg);
            let err2 = w.name("x").and_then(|_| w.pop()).map(|_| "none".to_string()).unwrap_or_else(msg);
            w.value(P::Int(0)).unwrap();
            w.close().unwrap();
            let mut w2 = JsonWriter::new(Vec::<u8>::new());
            let err3 = w2.array().and_then(|_| w2.name("x")).map(|_| "none".to_string()).unwrap_or_else(msg);
            let text = String::from_utf8(w.into_inner()).unwrap();
            out.push(format!("writer {ot} {quote_long} {} | {err1} | {err2} | {err3}", esc(Some(&text))));
        }
    }
    let samples = [
        "abc", "a b", "true", "null", "1", "$x", "_9", "9a", "a//b", "a/*b", "/x", "x/", " x", "x ", "a:b", "a}b", "a]b", "a,b", "{x",
        "[x", "\"x", "a\nb", "é", "",
    ];
    for &ot in OutputType::values() {
        for s in samples {
            out.push(format!(
                "quote {ot} {} -> {} | {}",
                esc(Some(s)),
                esc(Some(&ot.quote_name(s))),
                esc(Some(&ot.quote_value(&P::Str(s.into()))))
            ));
        }
    }

    let _ = std::panic::take_hook();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    let out: Vec<String> = out.join("\n").lines().map(str::to_string).collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
