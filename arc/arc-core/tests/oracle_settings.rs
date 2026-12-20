//! Oracle for arc.Settings (golden: oracle/golden/SettingsOracle.txt): binary file format, HashMap order, JSON values,
//! backups and errors.

use std::panic::{AssertUnwindSafe, catch_unwind};

use arc_core::files::fi::Fi;
use arc_core::rt::java::float_to_string;
use arc_core::rt::reflect::{self as r, DynList, Value};
use arc_core::rt::throwable::Throwable;
use arc_core::settings::{SettingValue, Settings};
use arc_core::util::log::{Log, LogLevel};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn fill(s: &mut Settings, n: i32) {
    for i in 0..n {
        let key = format!("key{i}");
        match i % 6 {
            0 => s.put(&key, i * 31 - 7),
            1 => s.put(&key, i % 4 == 1),
            2 => s.put(&key, i as i64 * 1234567891011),
            3 => s.put(&key, i as f32 / 7.0),
            4 => s.put(&key, format!("str\u{0}é€{i}")),
            _ => s.put(&key, vec![i as u8, (i * 7) as u8, 200u8]),
        }
    }
}

fn keys(s: &Settings) -> String {
    s.keys().cloned().collect::<Vec<_>>().join(",")
}

#[test]
fn settings_match_java() {
    Log::set_logger(|_level: LogLevel, _text: &str| {});
    let golden = include_str!("../../../oracle/golden/SettingsOracle.txt");
    let mut out: Vec<String> = Vec::new();

    let dir = Fi::temp_directory("settingsoracle");
    let mut s = Settings::new();
    s.set_data_directory(dir.clone());
    s.set_autosave(false);
    s.load();
    s.defaults(vec![
        ("dflt", SettingValue::Int(5)),
        ("dfltf", SettingValue::Float(2.5)),
        ("dfltb", SettingValue::Bool(true)),
        ("dflts", SettingValue::from("d")),
    ]);
    s.put("Aa", 1);
    s.put("BB", 2);
    s.put("AaAa", "x");
    s.put("BBBB", "y");
    s.put("AaBB", "z");
    s.put("BBAa", "w");
    fill(&mut s, 40);
    s.remove("key7");
    s.remove("AaAa");
    s.put("AaAa", "again");
    s.put("key3", 99);
    s.put_json_typed("json-seq", Some(&r::STRING), &DynList::with_items(&r::SEQ, vec![Value::str("a"), Value::str("b"), Value::str("c")]));
    s.put_json("json-str", &Value::str("text"));
    s.put_json("json-int", &Value::Int(42));
    s.force_save();
    out.push(format!("plain {}", hex(&dir.child("settings.bin").read_bytes())));
    out.push(format!("keys {} size={}", keys(&s), s.key_size()));
    out.push(format!(
        "get {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        s.get_int("dflt"),
        float_to_string(s.get_float("dfltf")),
        s.get_bool("dfltb"),
        s.get_string("dflts").unwrap(),
        s.get_int("key0"),
        s.get_bool_or("key1", false),
        s.get_long_or("key2", 0),
        float_to_string(s.get_float_or("key9", 0.0)),
        s.get_string("key4").unwrap(),
        hex(&s.get_bytes("key5").unwrap()),
        s.get_bool_or("key0", true),
        s.get_string("nokey").unwrap_or_else(|| "null".into()),
        s.has("key7"),
        s.get_long("nolong"),
    ));
    std::panic::set_hook(Box::new(|_| {}));
    let cast = catch_unwind(AssertUnwindSafe(|| s.get_float_or("key0", 1.0)));
    let _ = std::panic::take_hook();
    out.push(match cast {
        Ok(_) => "cast ok".into(),
        Err(p) => format!("cast {}", Throwable::from_panic(p.as_ref()).simple_name()),
    });
    let seq = s.get_json_typed("json-seq", Some(&r::SEQ), Some(&r::STRING), || DynList::new_value(&r::SEQ));
    let st = s.get_json("json-str", Some(&r::STRING), || Value::str("def"));
    let int = s.get_json("json-int", Some(&r::INTEGER), || Value::Int(-1));
    let missing = s.get_json("missing", Some(&r::STRING), || Value::str("def"));
    out.push(format!("json {} {} {} {}", seq.to_java_string(), st.to_java_string(), int.to_java_string(), missing.to_java_string()));

    s.clear();
    s.put("b", 1);
    s.put("a", 2);
    s.put("key20", 3);
    s.put("zzzz", 4);
    s.force_save();
    out.push(format!("cleared {}", hex(&dir.child("settings.bin").read_bytes())));

    let mut rl = Settings::new();
    rl.set_data_directory(dir.clone());
    rl.load();
    out.push(format!("reload {} {}", keys(&rl), rl.get_int_or("a", 0)));

    // compressed: Java's bytes are loaded (zlib output differs between implementations)
    let compressed_line = golden.lines().find(|l| l.starts_with("compressed ")).unwrap();
    let cb = unhex(&compressed_line["compressed ".len()..]);
    let cdir = dir.child("compressed");
    {
        // our own compressed output must read back to the same values
        let mut c = Settings::new();
        c.set_data_directory(dir.child("compressed-rs"));
        c.set_compressed(true);
        c.load();
        fill(&mut c, 10);
        c.force_save();
        let mut cr = Settings::new();
        cr.set_data_directory(dir.child("compressed-rs"));
        cr.load();
        assert_eq!(keys(&cr), keys(&c));
        assert_eq!(cr.serialize_values().unwrap(), c.serialize_values().unwrap());
        assert_eq!(dir.child("compressed-rs/settings.bin").read_bytes()[0], 0x78);
    }
    cdir.child("settings.bin").write_bytes(&cb);
    out.push(compressed_line.to_string());
    let mut cr = Settings::new();
    cr.set_data_directory(cdir.clone());
    cr.load();
    out.push(format!("creload {} {} {}", keys(&cr), cr.get_string("key4").unwrap(), float_to_string(cr.get_float_or("key3", 0.0))));

    let bdir = dir.child("backup");
    bdir.child("settings_backup.bin").write_bytes(&cdir.child("settings.bin").read_bytes());
    bdir.child("settings.bin").write_bytes(&[0, 0, 0, 0]);
    let mut b = Settings::new();
    b.set_data_directory(bdir.clone());
    b.load();
    out.push(format!("backup {} {}", b.key_size(), hex(&bdir.child("settings.bin").read_bytes()) == hex(&cb)));

    let edir = dir.child("errors");
    for h in ["0000000100016107", "000000020001610100000001", "00000001000161010000000100", ""] {
        edir.child("settings.bin").write_bytes(&unhex(h));
        let mut e = Settings::new();
        e.set_data_directory(edir.clone());
        match e.load_values_file(&edir.child("settings.bin")) {
            Ok(()) => out.push(format!("err none {}", e.key_size())),
            Err(t) => out.push(format!(
                "err {}: {} {}",
                t.simple_name(),
                t.get_message().unwrap_or("null"),
                e.key_size()
            )),
        }
    }
    s.wait_for_backups();
    rl.wait_for_backups();
    dir.delete_directory();

    let expected: Vec<&str> = golden.lines().collect();
    assert_eq!(out.len(), expected.len(), "line count");
    for (i, (a, b)) in out.iter().zip(expected.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
}
