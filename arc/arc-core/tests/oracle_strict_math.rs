//! Oracle for rt::fdlibm against java.lang.StrictMath (golden: oracle/golden/StrictMathOracle.txt).
use arc_core::rt::fdlibm as F;
use arc_core::rt::jrandom::JavaRandom;

/// `Double.doubleToLongBits` (canonical NaN)
fn bits(d: f64) -> i64 {
    if d.is_nan() { 0x7ff8000000000000 } else { d.to_bits() as i64 }
}

#[test]
fn fdlibm_matches_strict_math() {
    let mut r = JavaRandom::with_seed(7);
    let n = 20000;
    let mut inp = vec![0.0; n];
    let mut inp2 = vec![0.0; n];
    for i in 0..n {
        inp[i] = match i % 5 {
            0 => (r.next_double() - 0.5) * 20.0,
            1 => (r.next_double() - 0.5) * 2000.0,
            2 => (r.next_double() - 0.5) * 1e9,
            3 => (r.next_double() - 0.5) * 1e-3,
            _ => f64::from_bits(r.next_long() as u64),
        };
        inp2[i] = (r.next_double() - 0.5) * 50.0;
    }
    let names = ["sin", "cos", "tan", "asin", "acos", "atan", "atan2", "exp", "log", "log10", "pow", "sqrt", "cbrt", "sinh", "cosh", "tanh", "expm1", "log1p", "hypot"];
    let mut hash = [0i64; 19];
    for i in 0..n {
        let (x, y) = (inp[i], inp2[i]);
        let ax = x.abs();
        let res = [
            F::sin(x), F::cos(x), F::tan(x), F::asin(x / 1e9), F::acos(x / 1e9), F::atan(x), F::atan2(x, y), F::exp(y * 10.0), F::log(ax), F::log10(ax),
            F::pow(ax, y), F::sqrt(ax), F::cbrt(x), F::sinh(y), F::cosh(y), F::tanh(y), F::expm1(y), F::log1p(ax), F::hypot(x, y),
        ];
        for k in 0..19 {
            hash[k] = hash[k].wrapping_mul(31).wrapping_add(bits(res[k]));
        }
    }
    let golden: Vec<&str> = include_str!("../../../oracle/golden/StrictMathOracle.txt").lines().collect();
    for k in 0..19 {
        assert_eq!(format!("{} {}", names[k], hash[k]), golden[k]);
    }
}
