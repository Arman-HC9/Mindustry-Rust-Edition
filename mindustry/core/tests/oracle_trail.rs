//! Oracle for Trail (golden: oracle/golden/TrailOracle.txt).
use arc_core::rt::java::float_to_string as f;
use arc_core::util::time::Time;
use mindustry::graphics::trail::Trail;

const GOLDEN: &str = include_str!("../../../oracle/golden/TrailOracle.txt");

fn print(step: &str, t: &Trail, out: &mut Vec<String>) {
    let mut s = format!("{step} size={} w={} pts=", t.size(), f(t.width()));
    for i in 0..t.points.size {
        s += &format!("{},", f(t.points.get(i)));
    }
    s += &format!(" lastX={} lastY={} lastAngle={} counter={} lastW={}", f(t.last_x), f(t.last_y), f(t.last_angle), f(t.counter), f(t.last_w));
    out.push(s);
}

#[test]
fn oracle_trail() {
    let mut out = Vec::new();
    let mut t = Trail::new(6);
    let deltas = [1.0f32, 0.4, 0.7, 2.5, 1.0, 3.0, 0.25, 1.0, 9.0, 1.0, 1.0];
    for (i, d) in deltas.iter().enumerate() {
        Time::get().delta = *d;
        let fi = i as f32;
        t.update_width(fi * 3.5, fi * -1.25 + (i % 3) as f32, 1.0 - fi * 0.05);
        print(&format!("u{i}"), &t, &mut out);
    }
    let c = t.copy();
    print("copy", &c, &mut out);
    Time::get().delta = 2.6;
    t.shorten();
    print("s1", &t, &mut out);
    Time::get().delta = 0.5;
    t.shorten();
    print("s2", &t, &mut out);
    t.shorten();
    print("s3", &t, &mut out);
    Time::get().delta = 1.0;
    t.update(5.0, 5.0);
    print("u", &t, &mut out);
    t.clear();
    print("clear", &t, &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
