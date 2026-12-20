//! Oracle for LogicOp and ConditionOp (golden: oracle/golden/LogicOpOracle.txt).
use mindustry::logic::condition_op::ConditionOp;
use mindustry::logic::logic_op::LogicOp;

const GOLDEN: &str = include_str!("../../../oracle/golden/LogicOpOracle.txt");

fn h(r: f64) -> String {
    if r.is_nan() { "nan".into() } else { format!("{:x}", r.to_bits()) }
}

#[test]
fn oracle_logic_op() {
    let vals = [
        0.0, -0.0, 1.0, -1.0, 2.5, -2.5, 3.0, 7.0, -7.0, 0.1, 1e-7, 45.0, 90.0, 180.0, 360.0, 1e10, -1e10, 64.0, 65.0, 1e19, -1e19,
        f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.5, -0.5, 1.5, 123456789.987, std::f64::consts::PI,
    ];
    let mut out = Vec::new();
    for &op in LogicOp::all {
        if op == LogicOp::rand {
            continue;
        }
        out.push(format!("# {} {} unary={} func={} obj={}", op.name(), op.to_string_(), op.unary(), op.func(), op.has_obj_function2()));
        for &a in &vals {
            if op.unary() {
                out.push(h(op.function1(a).unwrap()));
            } else {
                out.push(vals.iter().map(|&b| h(op.function2(a, b).unwrap())).collect::<Vec<_>>().join(" "));
            }
        }
    }
    for &op in ConditionOp::all {
        let mut s = format!("# cond {} {} ", op.name(), op.to_string_());
        for &a in &vals {
            for &b in &vals {
                s.push(if op.function(a, b) { '1' } else { '0' });
            }
        }
        out.push(s);
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
}
