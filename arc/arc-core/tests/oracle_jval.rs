//! Oracle for arc.util.serialization.Jval (golden: oracle/golden/JvalOracle.txt).
use std::panic::{catch_unwind, AssertUnwindSafe};

use arc_core::rt::java::{double_to_string, float_to_string};
use arc_core::util::serialization::jval::{Jformat, Jval};

const GOLDEN: &str = include_str!("../../../oracle/golden/JvalOracle.txt");

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r")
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

/// A panic `"XxxException: msg"` becomes `E:XxxException:msg`.
fn t(f: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(s) => s,
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
            let (cls, rest) = msg.split_once(": ").unwrap();
            format!("E:{cls}:{rest}")
        }
    }
}

fn walk(path: &str, v: &Jval, out: &mut Vec<String>) {
    out.push(format!(
        "node {} {} str={} s={} i={} l={} f={} d={} b={} sh={} z={}",
        esc(path),
        v.get_type(),
        esc(&v.to_string()),
        esc(&t(|| v.as_string())),
        t(|| v.as_int().to_string()),
        t(|| v.as_long().to_string()),
        t(|| format!("f{}", float_to_string(v.as_float()))),
        t(|| double_to_string(v.as_double())),
        t(|| v.as_byte().to_string()),
        t(|| v.as_short().to_string()),
        t(|| v.as_bool().to_string()),
    ));
    if v.is_object() {
        let entries: Vec<(String, Jval)> = v.as_object().entries().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (k, c) in entries {
            walk(&format!("{path}.{k}"), &c, out);
        }
    } else if v.is_array() {
        let items: Vec<Jval> = v.as_array().iter().cloned().collect();
        for (i, c) in items.iter().enumerate() {
            walk(&format!("{path}[{i}]"), c, out);
        }
    }
}

fn opt(v: Option<Jval>) -> String {
    v.map_or("null".into(), |v| v.to_string())
}

#[test]
fn jval_matches_java() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut out: Vec<String> = Vec::new();
    let inputs: Vec<String> = GOLDEN.lines().filter_map(|l| l.strip_prefix("IN ")).map(unesc).collect();
    assert_eq!(inputs.len(), 34);

    for input in &inputs {
        out.push(format!("IN {}", esc(input)));
        let v = match Jval::try_read(input) {
            Err(e) => {
                out.push(format!("ERR {} {}", e.class_name, esc(e.get_message())));
                continue;
            }
            Ok(v) => v,
        };
        for &f in Jformat::values() {
            out.push(format!("fmt {f} {}", esc(&t(|| v.to_string_format(f)))));
        }
        walk("", &v, &mut out);
        if v.is_object() {
            out.push(format!(
                "get {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
                opt(v.get("a")),
                opt(v.get("zz")),
                v.has("b"),
                t(|| v.get_int("a", 7).to_string()),
                v.get_int("zz", 7),
                t(|| v.get_string("a")),
                v.get_string("zz"),
                v.get_string_or("zz", None).unwrap_or("null".into()),
                t(|| format!("f{}", float_to_string(v.get_float("a", 1.0)))),
                t(|| v.get_bool("a", false).to_string()),
            ));
        }
    }

    let o = Jval::new_object();
    o.put_num("int", 5i32).put_num("long", 5i64).put_num("float", 1.5f32).put_num("float1", 1f32).put_num("double", 2.0f64);
    o.put_num("big", 1e20f64).put_num("small", 1.5e-7f64).put_num("nan", f64::NAN).put_num("inf", f32::INFINITY);
    o.put_str("s", Some("str")).put_str("nulls", None).put_bool("b", true).put("j", Some(Jval::value_of_string(Some("x"))));
    o.add_named_str("added", None);
    let arr = Jval::new_array();
    arr.add_num(1i32).add_str(Some("two")).add_bool(true).add(Jval::new_object()).add(Jval::new_array()).add_num(3.25f32).add_num(-0.0f64);
    o.put("arr", Some(arr.clone()));
    for &f in Jformat::values() {
        out.push(format!("built {f} {}", esc(&o.to_string_format(f))));
    }
    let s = esc(&o.to_string());
    out.push(format!("built str {s} {} {} {}", opt(o.remove("int")), opt(o.remove("zz")), o.has("int")));
    out.push(format!(
        "eq {} {} {} {} {} {}",
        Jval::value_of_int(1) == Jval::value_of_long(1),
        Jval::value_of_long(1) == Jval::read("1"),
        Jval::read("{a:[1]}") == Jval::read("{a:[1]}"),
        Jval::value_of_double(f64::NAN) == Jval::value_of_double(f64::NAN),
        Jval::NULL == Jval::read("null"),
        Jval::read("{a:1,b:2}") == Jval::read("{b:2,a:1}"),
    ));
    out.push(format!(
        "errs {} {} {} {} {}",
        t(|| {
            Jval::value_of_int(1).as_object();
            String::new()
        }),
        t(|| Jval::TRUE.as_int().to_string()),
        t(|| Jval::NULL.as_string()),
        t(|| Jval::value_of_string(Some("1.5")).as_int().to_string()),
        t(|| arr.as_bool().to_string()),
    ));

    let _ = std::panic::take_hook();
    let golden: Vec<&str> = GOLDEN.lines().collect();
    let out: Vec<String> = out.join("\n").lines().map(str::to_string).collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
