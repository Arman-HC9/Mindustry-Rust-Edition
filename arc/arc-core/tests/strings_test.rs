// port of: Arc-160.8/arc-core/test/StringsTest.java
use arc_core::rt::java;
use arc_core::util::strings::Strings;

/// JUnit `assertEquals(message, double expected, double actual, double delta)` (NaN equals NaN, infinities compare exactly).
fn assert_close(message: &str, expected: f64, actual: f64, delta: f64) {
    if expected.to_bits() == actual.to_bits() || (expected.is_nan() && actual.is_nan()) {
        return;
    }
    assert!((expected - actual).abs() <= delta, "{message} expected:<{expected}> but was:<{actual}>");
}

#[test]
fn test_sanitize_filename() {
    assert_eq!(Strings::sanitize_filename("test"), "test");
    assert_eq!(Strings::sanitize_filename("test.txt"), "test.txt");
    assert_eq!(Strings::sanitize_filename("test/test"), "test_test");
    assert_eq!(Strings::sanitize_filename("CON"), "_CON");
    assert_eq!(Strings::sanitize_filename("CON.a/test"), "_CON.a_test");
    assert_eq!(Strings::sanitize_filename("."), "_");
    assert_eq!(Strings::sanitize_filename(".."), "__");
    assert_eq!(Strings::sanitize_filename("..txt"), "..txt");
}

#[test]
fn test_fixed() {
    let values: &[(i32, f32, &str)] = &[
        (3, 1.327, "1.327"),
        (2, 1.327, "1.32"),
        (1, 1.327, "1.3"),
        (0, 1.327, "1"),
        (3, 1.3005, "1.3"),
        (2, 0.0001, "0"),
        (4, 0.0001, "0.0001"),
        (3, 0.0001, "0"),
        (2, 2.435, "2.43"),
        (2, 2.99, "2.99"),
        (2, 2.99999, "3"),
        (2, 0.0, "0"),
    ];

    for &(max, value, expected) in values {
        assert_eq!(expected, Strings::auto_fixed(value, max));
    }
}

#[test]
fn test_integer_parse() {
    for v in [
        "0",
        "+0",
        "-0",
        "235235",
        "99424",
        "1234",
        "1",
        "-24242",
        "170589",
        "-289157",
        "4246",
        "19284",
        "-672396",
        "-42412042040945",
        "1592835012852095",
        "9999999999999999999",
        "99999999999",
    ] {
        check_integer(v);
    }
}

#[test]
fn test_invalid_float() {
    //parseFloat uses parseDouble and casts, so make sure the default value is returned correctly
    for f in [f32::NAN, f32::NEG_INFINITY, f32::INFINITY, f32::MAX, f32::from_bits(1)] {
        assert_close(&format!("For value: {}", java::float_to_string(f)), f as f64, Strings::parse_float_or("garbage", f) as f64, 0.001);
    }
}

#[test]
fn test_double_float_parse() {
    for v in [
        "0", "0.0", "123.456", "123f", "145.6", "1e10", "-512515", "-535.646", "999.9344", "0.24324", ".325235", "3424324.", "+.31245",
        "-.51354", ".0", "-.0", "+.0", "0.000002", "200000.2000", "2000.00004", "-0.5", "1e10", "1e154", "1.5e3", "1.32e-6", "6e10",
        //decimal + exponent together
        "1.5e10", "-1.5e10", "1.5E10", "-1.5E-10", "3.14e2", "-3.14e-2", "2.5e0", "0.5e5", "-0.5e-5",
        //trailing dot combined with exponent / suffix
        "1.e5", "-1.e5", "5.e-3", "3.f", "-3.f", "10.F",
        //leading-dot combined with exponent
        ".5e3", "-.5e3", "+.5e-3",
        //plain signed integers/decimals
        "+123.456", "+5", "5", "-5", "1234567890.123456", "-1234567890.123456",
        //zero variants
        "0e0", "-0e0", "0.0e0", "0e10", "0.000e5",
        //small/negative exponents
        "1.32E-6", "9.999e-3", "-9.999e-3",
        //multi-digit exponents
        "1.234e12", "-1.234e12", "5.5e20", "-5.5e20",
        //ridiculous precision values
        "4.000000000000000000000000000000000000000005",
        "3.32798573289759823759832759382758392753275975239",
        "1.5e99999", "000123.4500",
        "7325897598275927589",
    ] {
        check_float(v);
    }
}

fn check_float(value: &str) {
    let message = format!("For value: {value}");
    assert_close(&message, java::parse_double(value).unwrap(), Strings::parse_double(value, f64::NAN), 0.00001);
    assert_close(&message, java::parse_float(value).unwrap() as f64, Strings::parse_float_or(value, f32::NAN) as f64, 0.00001);
}

fn check_integer(value: &str) {
    //out-of-range values should fail, so retain the placedholder 'wrong' value (essentially, checks if both failed)
    let expected_long = java::parse_long(value, 10).unwrap_or(67);

    assert_eq!(expected_long, Strings::parse_long_or(value, 67), "Long parse: {value}");

    let expected = java::parse_int(value, 10).unwrap_or(67);

    assert_eq!(expected, Strings::parse_int_or(value, 67), "Int parse: {value}");
}
