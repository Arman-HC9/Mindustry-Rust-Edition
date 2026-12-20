//! Oracle for the geometry of `Placement` (golden: oracle/golden/PlacementOracle.txt).
use arc_core::math::geom::point2::Point2;
use arc_core::math::rand::Rand;
use arc_core::struct_::seq::Seq;
use mindustry::input::placement::Placement;

const GOLDEN: &str = include_str!("../../../oracle/golden/PlacementOracle.txt");

fn pts(s: &Seq<Point2>) -> String {
    let mut b = String::new();
    for i in 0..s.size() {
        let p = s.get(i);
        b.push_str(&format!(" {},{}", p.x, p.y));
    }
    b
}

#[test]
fn placement_matches_java() {
    let mut r = Rand::with_seed(42);
    let mut out = Vec::new();
    for _ in 0..40 {
        let (sx, sy, ex, ey) = (r.random_int_range(-20, 20), r.random_int_range(-20, 20), r.random_int_range(-20, 20), r.random_int_range(-20, 20));
        out.push(format!("line {sx} {sy} {ex} {ey}:{}", pts(&Placement::normalize_line(sx, sy, ex, ey))));
        out.push(format!("path {sx} {sy} {ex} {ey}:{}", pts(&Placement::pathfind_line(false, sx, sy, ex, ey))));
        let bs = r.random_int_range(1, 4);
        out.push(format!("rect {bs}:{}", pts(&Placement::normalize_rectangle(sx, sy, ex, ey, bs))));
        let snap = r.chance(0.5);
        let max = r.random_int_range(0, 12);
        let rot = r.random_int_range(0, 3);
        let n = Placement::normalize_area(sx, sy, ex, ey, rot, snap, max);
        out.push(format!("area {snap} {max} {rot}: {} {} {} {} {}", n.x, n.y, n.x2, n.y2, n.rotation));
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
