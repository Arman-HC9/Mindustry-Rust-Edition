//! Oracle for rt::jregex (golden: oracle/golden/RegexOracle.txt).
use arc_core::rt::jregex::{self, Pattern};

const GOLDEN: &str = include_str!("../../../oracle/golden/RegexOracle.txt");

#[test]
fn regex_matches_java() {
    let mut out: Vec<String> = Vec::new();
    let mut split = |s: &str, regex: &str, limit: i32| {
        let parts = jregex::split_limit(s, regex, limit);
        out.push(format!("split {s} / {regex} / {limit} = [{}] {}", parts.join("|"), parts.len()));
    };
    split("a,b,,c,,", ",", 0);
    split("a,b,,c,,", ",", -1);
    split("boo:and:foo", "o", 0);
    split("boo:and:foo", "o", 2);
    split("boo:and:foo", "o", -2);
    split("abc", "", 0);
    split(" a  b ", "\\s+", 0);
    split("a:b:c", ":", 2);
    split("", ",", 0);
    split(",a", ",", 0);
    split("x1y22z", "\\d*", 0);
    split("key = value = v2", "\\s*=\\s*", 2);

    out.push(jregex::replace_all("hello.world.png", "(.*)\\..*", "$1"));
    out.push(jregex::replace_all("x1y22", "\\d+", "<$0>"));
    out.push(jregex::replace_all("cost: 5 and 7", "(\\d)", "\\$$1"));
    out.push(jregex::replace_first("aaa", "a", "b"));
    out.push(jregex::replace_all("abc", "", "-"));
    out.push(jregex::replace_all("a1b2", "([a-z])(\\d)", "$2$1$10"));

    let q = Pattern::quote("a.b");
    out.push(format!("{q} {} {}", jregex::matches("a.b", &q), jregex::matches("axb", &q)));
    let q = Pattern::quote("x\\Ey");
    out.push(format!("{q} {}", jregex::matches("x\\Ey", &q)));
    let png = format!("(?i).*{}", Pattern::quote(".png"));
    out.push(format!("{} {}", jregex::matches("file.PnG", &png), jregex::matches("file.jpg", &png)));
    out.push(format!("{} {}", jregex::matches("pack.json", "pack\\.json"), jregex::matches("pack.jsonx", "pack\\.json")));
    out.push(format!(
        "{} {} {}",
        jregex::matches("abcXYZ", "\\p{Alpha}+"),
        jregex::matches("ab1", "\\p{Alpha}+"),
        jregex::matches("a b", "\\p{Lower}\\p{Space}\\p{Lower}")
    ));

    let p = Pattern::compile("(.*?)(\\d+)$");
    let mut m = p.matcher("frame12");
    out.push(format!("{} {} {} {}", m.matches(), m.group(1).unwrap(), m.group(2).unwrap(), m.group_count()));
    let mut m = p.matcher("frame");
    out.push(format!("{}", m.matches()));
    let p = Pattern::compile("\\d+");
    let mut m = p.matcher("a1b22c333");
    let mut b = String::new();
    while m.find() {
        b.push_str(&format!("{}@{}-{} ", m.group0(), m.start(), m.end()));
    }
    out.push(b);
    let p = Pattern::compile("(a)?b");
    let mut m = p.matcher("b");
    out.push(format!("{} {}", m.matches(), m.group(1).unwrap_or("null")));
    let p = Pattern::compile("ab");
    let mut m = p.matcher("abc");
    let la = m.looking_at();
    out.push(format!("{la} {}", m.matches()));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}

#[test]
fn string_compare_to_matches_java() {
    use arc_core::rt::java::string_compare_to as c;
    assert_eq!(c("a", "b"), -1);
    assert_eq!(c("abc", "ab"), 1);
    assert_eq!(c("ab", "abcd"), -2);
    assert_eq!(c("", ""), 0);
    // UTF-16 order: a supplementary character (surrogate 0xD83D) sorts before U+FF21.
    assert!(c("\u{1F600}", "\u{FF21}") < 0);
}
