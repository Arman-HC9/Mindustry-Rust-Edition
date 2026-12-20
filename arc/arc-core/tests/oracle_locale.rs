//! Oracle for MessageFormat/NumberFormat/TextFormatter (golden: oracle/golden/LocaleOracle.txt).
use std::panic::{AssertUnwindSafe, catch_unwind};

use arc_core::rt::locale::Locale;
use arc_core::rt::message_format::FmtArg;
use arc_core::util::text_formatter::TextFormatter;

fn locale(tag: &str) -> Locale {
    match tag.split_once('_') {
        Some((l, c)) => Locale::with_country(l, c),
        None => Locale::new(tag),
    }
}

fn caught(f: impl FnOnce() -> String) -> String {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = catch_unwind(AssertUnwindSafe(f));
    std::panic::set_hook(prev);
    match r {
        Ok(s) => format!("[{s}]"),
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
            format!("java.lang.{msg}")
        }
    }
}

#[test]
fn locale_formatting_matches_java() {
    let golden: Vec<&str> = include_str!("../../../oracle/golden/LocaleOracle.txt").lines().collect();
    let values: Vec<FmtArg> = vec![
        0.into(),
        7.into(),
        (-7).into(),
        1234.into(),
        (-1234567).into(),
        1234567890123i64.into(),
        0.5f32.into(),
        0.1f32.into(),
        2.0625f64.into(),
        1.0005f64.into(),
        0.0625f64.into(),
        (-0.0001f64).into(),
        (-0.0f64).into(),
        1e20f64.into(),
        123456.7891f64.into(),
        f64::NAN.into(),
        f64::INFINITY.into(),
        f32::NEG_INFINITY.into(),
        300i16.into(),
        (-5i8).into(),
        "str".into(),
        FmtArg::Null,
    ];
    let mut out = Vec::new();
    for line in &golden {
        if let Some(rest) = line.strip_prefix("fmt [") {
            let tag = &rest[..rest.find(']').unwrap()];
            let mut tf = TextFormatter::new(locale(tag), true);
            let mut b = String::new();
            for v in &values {
                b.push_str(&tf.format("{0}", std::slice::from_ref(v)));
                b.push_str(" ; ");
            }
            out.push(format!("fmt [{tag}] {b}"));
        }
    }
    let fmt_golden: Vec<&str> = golden.iter().copied().filter(|l| l.starts_with("fmt [")).collect();
    assert_eq!(out.len(), fmt_golden.len());
    for (a, b) in out.iter().zip(fmt_golden.iter()) {
        assert_eq!(a.trim_end(), b.trim_end());
    }

    let patterns = [
        "a {0} b {1} c",
        "it's {0}",
        "{{0}} {{{0}}} {{{{",
        "'{0}' '' x",
        "{2} {0}",
        "{ 0 }",
        "no args",
        "{1}{0}{1}",
        "brace } alone",
        "{0,number}",
        "{0,number,integer}",
        "{0,number,percent}",
    ];
    let mut mf_out = Vec::new();
    let mut tf = TextFormatter::new(Locale::root(), true);
    for pat in patterns {
        let r = caught(|| tf.format(pat, &[3.75f64.into(), "x".into()]));
        mf_out.push(format!("mf [{pat}] -> {r}"));
    }
    let spatterns = ["a {0} b {1} c", "it's {0}", "{{0}} {{{0}}}", "no args", "{1}{0}", "{", "{}", "{a}", "{5}"];
    let mut sf = TextFormatter::new(Locale::root(), false);
    for pat in spatterns {
        let r = caught(|| sf.format(pat, &[3.75f64.into(), FmtArg::Null]));
        mf_out.push(format!("sf [{pat}] -> {r}"));
    }
    let rest: Vec<&str> = golden.iter().copied().filter(|l| l.starts_with("mf [") || l.starts_with("sf [")).collect();
    assert_eq!(mf_out.len(), rest.len());
    for (a, b) in mf_out.iter().zip(rest.iter()) {
        assert_eq!(a, b);
    }
}
