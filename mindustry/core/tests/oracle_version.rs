//! Oracle for Version.isAtLeast (golden: oracle/golden/VersionOracle.txt).
use mindustry::core::version::Version;

const GOLDEN: &str = include_str!("../../../oracle/golden/VersionOracle.txt");

#[test]
fn oracle_version() {
    let strs = [None, Some(""), Some("120"), Some("120.1"), Some("146.0"), Some("146"), Some("146.2"), Some("abc"), Some("146.x"), Some(".5"), Some("7."), Some("160.8"), Some("161")];
    let vs = [(0, 0), (-1, 0), (120, 0), (120, 1), (146, 0), (146, 1), (146, 3), (160, 8), (161, 0)];
    let mut out = Vec::new();
    for (b, r) in vs {
        for s in strs {
            out.push(format!("{} {} {} {}", b, r, s.unwrap_or("null"), Version::is_at_least_build(b, r, s)));
        }
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}
