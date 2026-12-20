//! Differential test against the Java implementation (golden: oracle/golden/RandOracle.txt).
use arc_core::math::rand::Rand;
use arc_core::rt::java::{double_to_long_bits, float_to_int_bits};

#[test]
fn rand_matches_java() {
    let mut out = String::new();
    let seeds: [i64; 5] = [0, 1, 1234, -99999999999, i64::MAX];
    for s in seeds {
        let mut r = Rand::with_seed(s);
        out += &format!("seed {} {} {}\n", s, r.seed0, r.seed1);
        for _ in 0..5 { out += &format!("long {}\n", r.next_long()); }
        for _ in 0..5 { out += &format!("int {}\n", r.next_int()); }
        for _ in 0..5 { out += &format!("intn {}\n", r.next_int_n(1000)); }
        for _ in 0..5 { out += &format!("float {}\n", float_to_int_bits(r.next_float())); }
        for _ in 0..5 { out += &format!("double {}\n", double_to_long_bits(r.next_double())); }
        for _ in 0..5 { out += &format!("bool {}\n", r.next_boolean()); }
        for _ in 0..5 { out += &format!("gauss {}\n", double_to_long_bits(r.next_gaussian())); }
        for _ in 0..5 {
            let a = float_to_int_bits(r.range(3.5));
            let b = r.range_int(7);
            let c = r.random_int_range(2, 9);
            let d = r.random_int(5);
            out += &format!("range {a} {b} {c} {d}\n");
        }
        let mut b = [0i8; 11];
        r.next_bytes(&mut b);
        out += "bytes";
        for x in b { out += &format!(" {x}"); }
        out += "\n";
    }
    let golden = include_str!("../../../oracle/golden/RandOracle.txt");
    for (i, (a, b)) in out.lines().zip(golden.lines()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.lines().count(), golden.lines().count());
}
