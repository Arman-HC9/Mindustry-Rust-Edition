//! Differential test against Java (golden: oracle/golden/MathOracle.txt).
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::interp::{self, Interp};
use arc_core::math::mathf::{self, Mathf};
use arc_core::rt::java::{float_to_int_bits as fb, float_to_string as fs};
use arc_core::struct_::int_map::IntMap;
use arc_core::struct_::object_int_map::ObjectIntMap;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::struct_::object_set::ObjectSet;
use arc_core::struct_::seq::Seq;
use arc_core::rt::java::JavaHash;

fn run() -> Vec<String> {
    let mut out = Vec::new();
    let mut h: i64 = 0;
    for i in 0..16384 {
        let r = (i as f32 + 0.5) / 16384.0 * mathf::PI2;
        h = h.wrapping_mul(31).wrapping_add(fb(Mathf::sin(r)) as i64);
    }
    out.push(format!("sinhash {h}"));
    let vals: [f32; 13] = [0.0, 0.5, -0.5, 1.5, -1.5, 2.5, -2.5, 123.456, -987.654, 1e-3, 16000.7, -16000.7, 3.999999];
    for v in vals {
        let c = Mathf::clamp01(v);
        out.push(format!(
            "v {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            fb(v),
            Mathf::floor(v),
            Mathf::ceil(v),
            Mathf::round(v),
            fb(Mathf::sin(v)),
            fb(Mathf::cos(v)),
            fb(Mathf::sin_deg(v)),
            fb(Mathf::cos_deg(v)),
            fb(Mathf::atan2(v, 1.3)),
            fb(Mathf::atan2(-2.0, v)),
            fb(Mathf::angle(v, 2.0)),
            fb(Mathf::angle_exact(v, -3.0)),
            fb(Mathf::pow(v.abs() + 0.1, 1.7)),
            fb(Mathf::sqrt(v.abs())),
            fb(Mathf::mod_(v, 7.0)),
            fb(Mathf::slerp(v, 350.0, 0.3)),
            fb(Mathf::wrap_angle_around_zero(v)),
            fb(Mathf::log(3.0, v.abs() + 1.0)),
            fb(Mathf::clamp(v, -1.0, 1.0)),
            fb(Angles::angle_dist(v, 200.0)),
            fb(Angles::move_toward(v, 90.0, 5.0)),
            fb(Angles::angle(1.0, 2.0, v, 4.0)),
            fb(interp::pow3.apply(c)),
            fb(interp::elastic.apply(c)),
            fb(interp::bounce.apply(c)),
            fb(interp::exp10.apply(c)),
            fb(interp::circle.apply(c)),
            fb(interp::swing.apply(c)),
        ));
    }
    for s in 0..20i64 {
        out.push(format!(
            "seed {} {} {} {}",
            Mathf::random_seed_int(s, 0, 100),
            fb(Mathf::random_seed(s)),
            fb(Mathf::random_seed_range(s, 2.0, 9.0)),
            fb(Mathf::random_seed_range_sym(s, 4.0))
        ));
    }
    let mut v = Vec2::new(3.0, 4.0);
    v.rotate(33.0).scl(1.5).add_xy(1.0, -2.0).limit(4.0);
    out.push(format!("vec {} {} {} {} {}", fb(v.x), fb(v.y), fb(v.angle()), fb(v.len()), v));
    let mut v3 = Vec3::new(1.0, 2.0, 3.0);
    v3.rotate(&Vec3::Z, 45.0).nor().crs(&Vec3::new(0.3, -1.0, 2.0));
    out.push(format!("vec3 {} {} {} {}", fb(v3.x), fb(v3.y), fb(v3.z), v3));
    let mut sb = String::from("rlv");
    Angles::rand_len_vectors(42, 5, 10.0, |x, y| sb += &format!(" {},{}", fb(x), fb(y)));
    out.push(sb);
    out.push(format!(
        "floats {} {} {} {} {} {} {} {}",
        fs(1.0),
        fs(0.1),
        fs(1e-4),
        fs(12345678.0),
        fs(-0.0),
        fs(3.4028235e38),
        fs(1.4e-45),
        fs(100.0 / 3.0)
    ));

    let mut map: ObjectMap<String, i32> = ObjectMap::new();
    for i in 0..200 {
        map.put(format!("key{}", i * 7919 % 1000), i);
    }
    let mut i = 0;
    while i < 200 {
        map.remove(&format!("key{}", i * 7919 % 1000));
        i += 3;
    }
    let mut ms = String::from("map");
    for (k, v) in map.entries() {
        ms += &format!(" {k}={v}");
    }
    out.push(ms);
    let mut set: ObjectSet<i32> = ObjectSet::new();
    let mut i = -100;
    while i < 300 {
        set.add(i * 31);
        i += 7;
    }
    let mut i = 0;
    while i < 100 {
        set.remove(&(i * 31));
        i += 5;
    }
    let mut ss = String::from("set");
    for x in set.iter() {
        ss += &format!(" {x}");
    }
    out.push(ss);
    let mut im: IntMap<String> = IntMap::new();
    let mut i = -50;
    while i < 150 {
        im.put(i * 13, format!("v{i}"));
        i += 3;
    }
    let mut is = String::from("intmap");
    for (k, v) in im.entries() {
        is += &format!(" {k}={v}");
    }
    out.push(is);
    let mut oim: ObjectIntMap<String> = ObjectIntMap::new();
    for i in 0..60 {
        oim.increment_by(format!("w{}", i % 17), i);
    }
    let mut os = String::from("oim");
    for (k, v) in oim.iter() {
        os += &format!(" {k}={v}");
    }
    out.push(os);
    let mut seq: Seq<i32> = Seq::with_ordered_capacity(false, 16);
    for i in 0..40 {
        seq.add(i * 3 % 17);
    }
    seq.remove(3);
    seq.remove_value(&5);
    seq.remove_all_by(|x| x % 4 == 0);
    seq.insert(2, 99);
    out.push(format!("seq {seq}"));
    seq.ordered = true;
    seq.sort();
    out.push(format!("sorted {} {}", seq, seq.java_hash()));
    out.push(format!("distinct {}", seq.copy().distinct()));
    let mut cp: ObjectMap<String, i32> = ObjectMap::new();
    cp.put_all(&map);
    let mut cs = String::from("putall");
    for k in cp.keys() {
        cs += &format!(" {k}");
    }
    out.push(cs);
    let it = Seq::with(["a", "bb", "c", "dd", "e", "ff"].map(String::from));
    let mut m2: ObjectMap<String, i32> = ObjectMap::new();
    for s in &it {
        m2.put(s.clone(), s.len() as i32);
    }
    let mut rs = String::from("iterremove");
    m2.iterate_remove(|k, v| {
        rs += &format!(" {k}");
        *v == 2
    });
    rs += " |";
    for k in m2.keys() {
        rs += &format!(" {k}");
    }
    out.push(rs);
    out
}

#[test]
fn math_and_collections_match_java() {
    let out = run();
    let golden: Vec<&str> = include_str!("../../../oracle/golden/MathOracle.txt").lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        if a != b {
            let ap: Vec<&str> = a.split(' ').collect();
            let bp: Vec<&str> = b.split(' ').collect();
            let first = ap.iter().zip(bp.iter()).position(|(x, y)| x != y);
            panic!("line {} differs at token {:?}:\n rust: {}\n java: {}", i + 1, first, a, b);
        }
    }
    assert_eq!(out.len(), golden.len());
}
