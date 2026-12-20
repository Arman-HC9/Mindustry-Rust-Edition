//! Oracle for Voronoi (golden: oracle/golden/VoronoiOracle.txt).
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string as f;
use arc_core::rt::jrandom::JavaRandom;
use mindustry::graphics::voronoi::Voronoi;

const GOLDEN: &str = include_str!("../../../oracle/golden/VoronoiOracle.txt");

fn run(name: &str, pts: &[Vec2], w: f32, h: f32, out: &mut Vec<String>) {
    let edges = Voronoi::generate(pts, 0.0, w, 0.0, h);
    out.push(format!("{name}: n={} edges={}", pts.len(), edges.size()));
    for e in edges.iter() {
        out.push(format!("  {}-{} {},{} {},{}", e.site1, e.site2, f(e.x1), f(e.y1), f(e.x2), f(e.y2)));
    }
}

#[test]
fn oracle_voronoi() {
    let mut out = Vec::new();
    for seed in 1..=6i64 {
        let mut r = JavaRandom::with_seed(seed);
        let n = 5 + seed as usize * 9;
        let mut pts = Vec::new();
        for _ in 0..n {
            let x = r.next_float() * 400.0;
            let y = r.next_float() * 300.0;
            pts.push(Vec2::new(x, y));
        }
        run(&format!("rand{seed}"), &pts, 400.0, 300.0, &mut out);
    }
    let grid: Vec<Vec2> = (0..30).map(|i| Vec2::new((i % 6) as f32 * 50.0 + 10.0, (i / 6) as f32 * 40.0 + 5.0)).collect();
    run("grid", &grid, 320.0, 220.0, &mut out);
    let dup = [Vec2::new(10.0, 10.0), Vec2::new(10.0, 10.0), Vec2::new(100.0, 80.0), Vec2::new(60.0, 200.0), Vec2::new(250.0, 40.0), Vec2::new(250.5, 40.5), Vec2::new(200.0, 150.0)];
    run("dup", &dup, 300.0, 300.0, &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, line) in out.iter().enumerate() {
        assert_eq!(line, golden[i], "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
