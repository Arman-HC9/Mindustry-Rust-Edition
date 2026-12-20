// port of: Arc-160.8/arc-core/test/math/MathfTest.java
use arc_core::math::mathf::Mathf;

fn assert_close(expected: f32, actual: f32, delta: f32) {
    assert!((expected - actual).abs() <= delta, "expected {expected} but was {actual}");
}

#[test]
fn lerp_angle_deg() {
    assert_close(10.0, Mathf::slerp(10.0, 30.0, 0.0), 0.01);
    assert_close(20.0, Mathf::slerp(10.0, 30.0, 0.5), 0.01);
    assert_close(30.0, Mathf::slerp(10.0, 30.0, 1.0), 0.01);
}

#[test]
fn lerp_angle_deg_crossing_zero() {
    assert_close(350.0, Mathf::slerp(350.0, 10.0, 0.0), 0.01);
    assert_close(0.0, Mathf::slerp(350.0, 10.0, 0.5), 0.01);
    assert_close(10.0, Mathf::slerp(350.0, 10.0, 1.0), 0.01);
}

#[test]
fn lerp_angle_deg_crossing_zero_backwards() {
    assert_close(10.0, Mathf::slerp(10.0, 350.0, 0.0), 0.01);
    assert_close(0.0, Mathf::slerp(10.0, 350.0, 0.5), 0.01);
    assert_close(350.0, Mathf::slerp(10.0, 350.0, 1.0), 0.01);
}
