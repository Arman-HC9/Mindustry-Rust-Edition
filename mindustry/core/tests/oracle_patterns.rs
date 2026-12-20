//! Oracle for the shoot patterns (golden: oracle/golden/PatternsOracle.txt): offsets, rotations and delays of the
//! shots, before and after `flip()` on a copy (the original must stay unchanged).
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::float_to_string;
use mindustry::entities::mover::Mover;
use mindustry::entities::pattern::shoot_alternate::ShootAlternate;
use mindustry::entities::pattern::shoot_barrel::ShootBarrel;
use mindustry::entities::pattern::shoot_helix::ShootHelix;
use mindustry::entities::pattern::shoot_multi::ShootMulti;
use mindustry::entities::pattern::shoot_pattern::{ShootPattern, ShootPatternT};
use mindustry::entities::pattern::shoot_sine::ShootSine;
use mindustry::entities::pattern::shoot_spread::ShootSpread;
use mindustry::entities::pattern::shoot_summon::ShootSummon;

const GOLDEN: &str = include_str!("../../../oracle/golden/PatternsOracle.txt");

fn run(out: &mut Vec<String>, name: &str, p: &dyn ShootPatternT) {
    for total in 0..4 {
        let mut sb = format!("{name} {total}:");
        let mut barrel = 0;
        {
            let mut handler = |x: f32, y: f32, rot: f32, delay: f32, mover: Option<Mover>| {
                sb.push_str(&format!(
                    " {},{},{},{}{}",
                    float_to_string(x),
                    float_to_string(y),
                    float_to_string(rot),
                    float_to_string(delay),
                    if mover.is_none() { "" } else { "m" }
                ));
            };
            let mut inc = || barrel += 1;
            p.shoot_barrel(total, &mut handler, Some(&mut inc));
        }
        out.push(format!("{sb} b={barrel}"));
    }
}

#[test]
fn oracle_patterns() {
    Mathf::rand().set_seed(7);
    let p0 = ShootPattern::new();
    p0.shots.set(3);
    p0.shot_delay.set(2.0);
    p0.first_shot_delay.set(1.0);
    let p1 = ShootAlternate::new_spread(7.0);
    p1.shoot_pattern.shots.set(3);
    p1.barrels.set(3);
    p1.barrel_offset.set(1);
    let p2 = ShootBarrel::new();
    *p2.barrels.borrow_mut() = vec![1.0, 2.0, 3.0, -4.0, 5.0, -6.0];
    p2.shoot_pattern.shots.set(3);
    p2.shoot_pattern.shot_delay.set(4.0);
    let p3 = ShootHelix::new_scl_mag(3.0, 2.0);
    p3.shoot_pattern.shots.set(2);
    let p4 = ShootMulti::new_source_dest(ShootAlternate::new_spread(3.0), vec![ShootSpread::new_shots_spread(3, 10.0), ShootHelix::new()]);
    let p5 = ShootSine::new();
    p5.shoot_pattern.shots.set(5);
    let p6 = ShootSpread::new_shots_spread(4, 15.0);
    p6.shoot_pattern.shot_delay.set(1.5);
    let p7 = ShootSpread::circle(6);
    let p8 = ShootSummon::new_with(1.0, 2.0, 30.0, 10.0);
    p8.shoot_pattern.shots.set(3);
    let ps: [&'static dyn ShootPatternT; 9] = [p0, p1, p2, p3, p4, p5, p6, p7, p8];

    let mut out = Vec::new();
    for (i, p) in ps.iter().enumerate() {
        run(&mut out, &format!("p{i}"), *p);
        let c = p.copy();
        c.flip();
        run(&mut out, &format!("p{i}f"), c);
        run(&mut out, &format!("p{i}o"), *p);
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
