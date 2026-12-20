// port of: Arc-160.8/arc-core/test/math/Shape2DTest.java
use arc_core::math::geom::circle::Circle;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::shape2_d::Shape2D;

#[test]
fn test_circle() {
    let c1 = Circle::new(0.0, 0.0, 1.0);
    let c2 = Circle::new(0.0, 0.0, 1.0);
    let c3 = Circle::new(2.0, 0.0, 1.0);
    let c4 = Circle::new(0.0, 0.0, 2.0);

    assert!(c1.overlaps(&c1));
    assert!(c1.overlaps(&c2));
    assert!(!c1.overlaps(&c3));
    assert!(c1.overlaps(&c4));
    assert!(c4.overlaps(&c1));
    assert!(c1.contains(0.0, 1.0));
    assert!(!c1.contains(0.0, 2.0));
    assert!(c1.contains_circle(&c1));
    assert!(!c1.contains_circle(&c4));
    assert!(c4.contains_circle(&c1));
}

#[test]
fn test_rectangle() {
    let r1 = Rect::new(0.0, 0.0, 1.0, 1.0);
    let r2 = Rect::new(1.0, 0.0, 2.0, 1.0);
    assert!(r1.overlaps(&r1));
    assert!(!r1.overlaps(&r2));
    assert!(r1.contains(0.0, 0.0));
}
