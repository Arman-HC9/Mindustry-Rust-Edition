// no Java equivalent: compares what the JSON mod oracle/modcheck/mod becomes with what the original game makes of it

//! The mod covers the syntaxes of the content files and their mistakes. `oracle/golden/ModContent.txt` holds the messages and the content of the
//! original game, written by `tools/content-compare.sh --golden <Mindustry.jar>`; run that script without `--golden` to see every difference.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use arc_core::rt::locale::Locale;
use arc_core::util::log::{Log, LogLevel};
use mindustry_tools::tools::dump_content;

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() { copy_dir(&entry.path(), &target) } else { std::fs::copy(entry.path(), target).map(|_| ()).unwrap() }
    }
}

/// The addresses of `Object.toString()` are not compared.
fn without_addresses(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        let digits = rest[at + 1..].bytes().take_while(|c| c.is_ascii_hexdigit()).count();
        let ends = !rest[at + 1 + digits..].starts_with(|c: char| c.is_alphanumeric() || c == '_');
        out.push_str(&rest[..=at]);
        if digits > 0 && ends && rest[..at].ends_with(|c: char| c.is_ascii_alphabetic()) {
            out.push('#');
            rest = &rest[at + 1 + digits..];
        } else {
            rest = &rest[at + 1..];
        }
    }
    out + rest
}

/// The lines of a stack trace: `\tat …` (`printStackTrace`), `file.rs: line` (`Strings.neatError`).
fn is_stack_frame(line: &str) -> bool {
    line.starts_with("\tat ") || line.split_once(".rs: ").is_some_and(|(file, number)| !file.contains(' ') && number.parse::<u32>().is_ok())
}

/// The differences that the port accepts: Java gives a nested status effect its raw name after its registration.
fn accepted(java: &str, port: &str) -> bool {
    ["slowed-status", "nested-status"].iter().any(|name| java == format!("status:{name}") && port == format!("status:parser-check-{name}"))
}

#[test]
fn json_mod_matches_the_original_game() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../oracle");
    let data = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mod_content_{}", std::process::id()));
    copy_dir(&Path::new(root).join("modcheck/mod"), &data.join("mods/mod"));

    let messages = Arc::new(Mutex::new(String::new()));
    let log = messages.clone();
    Log::set_logger(move |level: LogLevel, text: &str| {
        if level != LogLevel::debug {
            let mut log = log.lock().unwrap();
            log.push_str(text);
            log.push('\n');
        }
    });
    // the golden file is in English
    Locale::set_default(Locale::new("en"));
    let folder = data.to_str().unwrap().to_string();
    let dump = dump_content::dump(&folder);
    std::fs::remove_dir_all(&data).unwrap();

    let golden = std::fs::read_to_string(format!("{root}/golden/ModContent.txt")).unwrap();
    let expected: Vec<&str> = golden.lines().filter_map(|l| l.strip_prefix("# ")).collect();
    let messages = without_addresses(&messages.lock().unwrap().replace(&format!("{folder}/"), ""));
    let actual: Vec<&str> = messages.lines().filter(|l| !is_stack_frame(l)).collect();
    let first = (0..expected.len().max(actual.len())).find(|&i| expected.get(i) != actual.get(i));
    if let Some(i) = first {
        panic!("message {i}\n  java: {:?}\n  port: {:?}", expected.get(i), actual.get(i));
    }

    let values: BTreeMap<&str, &str> = dump.lines().filter_map(|l| l.split_once(" = ")).collect();
    let mut compared = 0;
    let mut wrong = Vec::new();
    for (path, java) in golden.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(" = ")) {
        // (a value that the port does not dump: see the last line of the script)
        let Some(port) = values.get(path).filter(|v| !v.starts_with('?')) else { continue };
        compared += 1;
        let port = if path.starts_with("error:") { without_addresses(port) } else { port.to_string() };
        if port != java && !path.ends_with(".blendGroup") && !accepted(java, &port) && !close(java, &port) {
            wrong.push(format!("{path}\n  java: {java}\n  port: {port}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {compared} values differ:\n{}", wrong.len(), wrong.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    assert!(compared > 4500, "only {compared} values compared");
}

/// The sampled functions are printed with three decimals, rounded differently by the two languages.
fn close(java: &str, port: &str) -> bool {
    let (mut a, mut b) = (java.split(' '), port.split(' '));
    if !matches!(a.next(), Some("progress" | "interp")) || !matches!(b.next(), Some("progress" | "interp")) {
        return false;
    }
    let numbers = |i: std::str::Split<char>| i.filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>();
    let (a, b) = (numbers(a), numbers(b));
    a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 0.0015)
}
