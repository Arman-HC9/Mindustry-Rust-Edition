// port of: Arc-160.8/arc-core/test/math/Vector2Test.java
use arc_core::math::geom::vec2::Vec2;

#[test]
fn test_to_string() {
    assert_eq!("(-5.0,42.00055)", Vec2::new(-5.0, 42.00055).to_string());
}

#[test]
fn test_from_string() {
    assert_eq!(Vec2::new(-5.0, 42.00055), *Vec2::default().from_string("(-5,42.00055)"));
}
