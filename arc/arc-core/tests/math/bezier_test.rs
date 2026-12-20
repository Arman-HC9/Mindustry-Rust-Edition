// port of: Arc-160.8/arc-core/test/math/BezierTest.java
//! The parameterized JUnit test runs `testLinear2D` for every import type (Arc `Seq`, Java array range, varargs) with the
//! constructor and with the setter.
use arc_core::math::geom::bezier::Bezier;
use arc_core::math::geom::path::Path;
use arc_core::math::geom::vec2::Vec2;
use arc_core::struct_::seq::Seq;

const EPSILON: f32 = f32::MIN_POSITIVE;
const EPSILON_APPRIMATIONS: f32 = 1e-6;

#[derive(Clone, Copy, Debug)]
enum ImportType {
    ArcArrays,
    JavaArrays,
    JavaVarArgs,
}

fn create(type_: ImportType, use_setter: bool, points: &[Vec2]) -> Bezier<Vec2> {
    if use_setter {
        let mut bezier = Bezier::default();
        match type_ {
            ImportType::ArcArrays => {
                bezier.set_seq_range(&Seq::with(points.iter().copied()), 0, points.len() as i32);
            }
            ImportType::JavaArrays => {
                bezier.set_range(points, 0, points.len() as i32);
            }
            ImportType::JavaVarArgs => {
                bezier.set(points);
            }
        }
        bezier
    } else {
        match type_ {
            ImportType::ArcArrays => {
                let mut b = Bezier::default();
                b.set_seq_range(&Seq::with(points.iter().copied()), 0, points.len() as i32);
                b
            }
            ImportType::JavaArrays => {
                let mut b = Bezier::default();
                b.set_range(points, 0, points.len() as i32);
                b
            }
            ImportType::JavaVarArgs => Bezier::new(points),
        }
    }
}

fn assert_close(expected: f32, actual: f32, delta: f32) {
    assert!((expected - actual).abs() <= delta, "expected {expected} but was {actual}");
}

#[test]
fn test_linear_2d() {
    for type_ in [ImportType::ArcArrays, ImportType::JavaArrays, ImportType::JavaVarArgs] {
        for use_setter in [true, false] {
            let bezier = create(type_, use_setter, &[Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0)]);

            let len = bezier.approx_length(2);
            assert_close(2f32.sqrt(), len, EPSILON_APPRIMATIONS);

            let d = *bezier.derivative_at(&mut Vec2::default(), 0.5);
            assert_close(1.0, d.x, EPSILON);
            assert_close(1.0, d.y, EPSILON);

            let v = *bezier.value_at(&mut Vec2::default(), 0.5);
            assert_close(0.5, v.x, EPSILON);
            assert_close(0.5, v.y, EPSILON);

            let t = bezier.approximate(&Vec2::new(0.5, 0.5));
            assert_close(0.5, t, EPSILON_APPRIMATIONS);

            let _l = bezier.locate(&Vec2::new(0.5, 0.5));
            assert_close(0.5, t, EPSILON);
        }
    }
}
