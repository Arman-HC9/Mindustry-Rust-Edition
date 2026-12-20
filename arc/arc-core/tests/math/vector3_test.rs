// port of: Arc-160.8/arc-core/test/math/Vector3Test.java
use arc_core::math::geom::vec3::Vec3;

#[test]
fn test_to_string() {
    assert_eq!("(-5.0,42.00055,44444.32)", Vec3::new(-5.0, 42.00055, 44444.32).to_string());
}

#[test]
fn test_from_string() {
    assert_eq!(Vec3::new(-5.0, 42.00055, 44444.32), *Vec3::new(0.0, 0.0, 0.0).from_string("(-5,42.00055,44444.32)"));
}
