// port of: Arc-160.8/arc-core/test/math/RectangleTest.java
use arc_core::math::geom::rect::Rect;

#[test]
fn test_to_string() {
    assert_eq!("[5.0,-4.1,0.03,-0.02]", Rect::new(5.0, -4.1, 0.03, -0.02).to_string());
}

#[test]
fn test_from_string() {
    assert_eq!(Rect::new(5.0, -4.1, 0.03, -0.02), *Rect::default().from_string("[5.0,-4.1,0.03,-0.02]"));
}
