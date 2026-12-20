//! Differential test against Java (golden: oracle/golden/I18NOracle.txt): I18NBundle loading (candidate/fallback locales,
//! parent chains), lookups and formatting. Fixtures: oracle/data/i18n.
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

use arc_core::rt::locale::Locale;
use arc_core::rt::message_format::FmtArg;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::i18_n_bundle::I18NBundle;

fn panic_msg(e: Box<dyn std::any::Any + Send>) -> String {
    let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
    match s.split_once(": ") {
        Some((_, m)) => m.to_string(),
        None => s,
    }
}

fn chain(b: &I18NBundle) -> String {
    let mut sb = String::new();
    let mut c = Some(b.clone());
    while let Some(x) = c {
        sb += &format!("[{}]", x.get_locale());
        c = x.get_parent();
    }
    sb
}

fn dump(out: &mut Vec<String>, name: &str, b: &I18NBundle) {
    out.push(format!("{name} locale={} chain={}", b.get_locale(), chain(b)));
    let keys = ["greet", "count", "pct", "only.base", "only.fr", "only.ca", "only.en", "quote", "unicode", "multi", "missing", "float", "int"];
    for k in keys {
        out.push(format!(
            "{name} {k} has={} get={} or={} null={}",
            b.has(k),
            b.get(k),
            b.get_or(k, "DEF"),
            b.get_or_null(k).unwrap_or_else(|| "null".into())
        ));
    }
    let r = catch_unwind(AssertUnwindSafe(|| {
        format!(
            "{name} fmt {} | {} | {} | {} | {} | {} | {}",
            b.format("greet", &["Ana".into()]),
            b.format("count", &[3.into(), 12345.678f64.into()]),
            b.format("quote", &["x".into()]),
            b.format("float", &[1.5f32.into()]),
            b.format("int", &[2.5f64.into()]),
            b.format("int", &[3.5f64.into()]),
            b.format("count", &[FmtArg::Long(-7), 1e7f64.into()])
        )
    }));
    match r {
        Ok(s) => out.push(s),
        Err(e) => out.push(format!("{name} fmt error {}", panic_msg(e))),
    }
    // percent: rt::message_format uses the root "%" suffix for every locale
    let lang = b.get_locale().get_language().to_string();
    if lang.is_empty() || lang == "en" {
        out.push(format!("{name} pct {}", b.format("pct", &[0.256f64.into()])));
    }
    out.push(format!(
        "{name} ffloat {} | {} | {}",
        b.format_float("float", 3.14159, 2),
        b.format_float("float", 2.0, 0),
        b.format_string("{0}-{1}", &["a".into(), 1234567.into()])
    ));
    match catch_unwind(AssertUnwindSafe(|| b.get_not_null("missing"))) {
        Ok(s) => out.push(format!("{name} notnull {s}")),
        Err(e) => out.push(format!("{name} notnull error {}", panic_msg(e))),
    }
}

fn run() -> Vec<String> {
    Locale::set_default(Locale::with_country("en", "US"));
    let base = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../oracle/data/i18n/bundle"));
    let mut out = Vec::new();
    let locales = [
        Locale::root(),
        Locale::new("fr"),
        Locale::with_country("fr", "CA"),
        Locale::with_country("fr", "BE"),
        Locale::with_variant("de", "DE", "POSIX"),
        Locale::with_country("de", "AT"),
        Locale::new("in"),
        Locale::with_country("id", "ID"),
        Locale::new("ja"),
        Locale::with_country("en", "US"),
        Locale::with_country("", "CA"),
        Locale::with_variant("es", "", "X"),
    ];
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for l in &locales {
        dump(&mut out, &format!("b[{l}]"), &I18NBundle::create_bundle_locale(&base, l));
    }
    dump(&mut out, "default", &I18NBundle::create_bundle(&base));
    I18NBundle::set_simple_formatter(true);
    dump(&mut out, "simple-fr", &I18NBundle::create_bundle_locale(&base, &Locale::new("fr")));
    I18NBundle::set_simple_formatter(false);
    dump(&mut out, "empty", &I18NBundle::create_empty_bundle());
    let nothing = PathBuf::from("oracle/data/i18n/nothing");
    if let Err(e) = catch_unwind(|| I18NBundle::create_bundle_locale(&nothing, &Locale::new("fr"))) {
        out.push(format!("missing {}", panic_msg(e)));
    }
    std::panic::set_hook(prev_hook);
    let d = I18NBundle::create_bundle_locale(&base, &Locale::with_country("fr", "CA"));
    d.debug("XX");
    out.push(format!("debug {} {} {}", d.get("greet"), d.get("only.fr"), d.get("only.ca")));
    let d2 = I18NBundle::create_bundle_locale(&base, &Locale::new("de"));
    let mut props = ObjectMap::new();
    props.put("greet".to_string(), "Yo {0}".to_string());
    d2.set_properties(props);
    out.push(format!("setprops {} {}", d2.format("greet", &["Bo".into()]), d2.get("count")));
    out.push(format!("keys {}", I18NBundle::create_bundle_locale(&base, &Locale::root()).get_keys().join(" ")));
    out
}

#[test]
fn i18n_matches_java() {
    let out = run();
    let golden: Vec<&str> = include_str!("../../../oracle/golden/I18NOracle.txt").lines().collect();
    let mut failures = Vec::new();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        if a != b {
            failures.push(format!("line {}:\n rust: {}\n java: {}", i + 1, a, b));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
    assert_eq!(out.len(), golden.len());
}
