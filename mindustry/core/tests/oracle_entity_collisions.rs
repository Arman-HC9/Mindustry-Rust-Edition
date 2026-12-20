//! Oracle for EntityCollisions.collide (golden: oracle/golden/EntityCollisionsOracle.txt).
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string;
use arc_core::rt::jrandom::JavaRandom;
use mindustry::entities::entity_collisions::EntityCollisions;

const GOLDEN: &str = include_str!("../../../oracle/golden/EntityCollisionsOracle.txt");

#[test]
fn oracle_entity_collisions() {
    let mut r = JavaRandom::with_seed(42);
    let mut out = Vec::new();
    for _ in 0..2000 {
        let mut v = [0f32; 12];
        for (j, x) in v.iter_mut().enumerate() {
            *x = if r.next_int_bound(5) == 0 {
                0.0
            } else {
                (r.next_float() - 0.5) * (if j % 6 < 2 { 40.0 } else if j % 6 < 4 { 12.0 } else { 8.0 })
            };
        }
        v[2] = v[2].abs() + 1.0;
        v[3] = v[3].abs() + 1.0;
        v[8] = v[8].abs() + 1.0;
        v[9] = v[9].abs() + 1.0;
        let mut o = Vec2::new(-1.0, -1.0);
        let c = EntityCollisions::collide(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], &mut o);
        out.push(format!("{} {} {}", c, float_to_string(o.x), float_to_string(o.y)));
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
}
