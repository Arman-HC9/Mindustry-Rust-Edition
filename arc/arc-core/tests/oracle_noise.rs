//! Oracle for arc.util.noise and java.util.Random (golden: oracle/golden/NoiseOracle.txt).
use arc_core::rt::java::{double_to_string, float_to_string};
use arc_core::rt::jrandom::JavaRandom;
use arc_core::util::noise::noise::Noise;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::noise::voronoi_noise::VoronoiNoise;

struct H(i64);
impl H {
    fn new() -> H {
        H(1125899906842597)
    }
    fn d(&mut self, d: f64) {
        self.0 = self.0.wrapping_mul(31).wrapping_add((if d.is_nan() { f64::NAN } else { d }).to_bits() as i64);
    }
    fn f(&mut self, f: f32) {
        self.0 = self.0.wrapping_mul(31).wrapping_add((if f.is_nan() { f32::NAN } else { f }).to_bits() as i32 as i64);
    }
}

#[test]
fn noise_matches_java() {
    let mut out = Vec::new();
    let mut r = JavaRandom::with_seed(-42);
    let mut sb = format!(
        "{} {} {} {} {} {} {} {} {} {}",
        r.next_int(),
        r.next_int_bound(100),
        r.next_int_bound(64),
        r.next_int_bound(1000000007),
        r.next_long(),
        double_to_string(r.next_double()),
        float_to_string(r.next_float()),
        r.next_boolean(),
        double_to_string(r.next_gaussian()),
        double_to_string(r.next_gaussian())
    );
    let mut bytes = [0u8; 7];
    r.next_bytes(&mut bytes);
    for b in bytes {
        sb.push_str(&format!(" {}", b as i8));
    }
    out.push(format!("random {sb}"));

    for pass in 0..2 {
        if pass == 1 {
            Noise::set_seed(12345);
        }
        let mut h = H::new();
        for i in 0..400 {
            let i = i as f64;
            let x = (i * 7.31) - 1200.5;
            let y = (i * -3.17) + 41.25;
            let z = i * 0.913 - 77.0;
            h.d(Noise::raw_noise(x / 10.0));
            h.d(Noise::raw_noise2(x / 13.0, y / 9.0));
            h.d(Noise::raw_noise3(x / 11.0, y / 7.0, z / 5.0));
            h.f(Noise::snoise(x as f32, y as f32, 30.0, 2.0));
            h.f(Noise::nnoise(x as f32, y as f32, 20.0, 1.5));
            h.f(Noise::noise_exp(x as f32, y as f32, 40.0, 3.0, 1.7));
            h.f(Noise::snoise3(x as f32, y as f32, z as f32, 25.0, 1.0));
        }
        out.push(format!("noise{pass} {}", h.0));
    }

    let mut h = H::new();
    for i in 0..400i32 {
        let fi = i as f64;
        let x = (fi * 7.31) - 1200.5;
        let y = (fi * -3.17) + 41.25;
        let z = fi * 0.913 - 77.0;
        let w = fi * 1.7 - 300.0;
        h.d(Simplex::raw2d(i * 31, x / 17.0, y / 13.0));
        h.d(Simplex::raw3d(-i, x / 17.0, y / 13.0, z / 11.0));
        h.d(Simplex::raw4d(x / 17.0, y / 13.0, z / 11.0, w / 7.0));
        h.f(Simplex::noise2d(i, 3.5, 0.6, 1.0 / 40.0, x, y));
        h.f(Simplex::noise3d(i, 4.0, 0.5, 1.0 / 60.0, x, y, z));
        h.f(Simplex::noise4d(2.0, 0.5, 1.0 / 30.0, x, y, z, w));
        h.d(Simplex::raw_tiled(x, y, 3.0, 4.0, 200.0, 150.0, 30.0));
    }
    out.push(format!("simplex {}", h.0));

    let mut h = H::new();
    for i in 0..400i32 {
        let fi = i as f64;
        let x = (fi * 7.31) - 1200.5;
        let y = (fi * -3.17) + 41.25;
        let z = fi * 0.913 - 77.0;
        h.f(Ridged::noise2d(i, x, y, 1.0 / 50.0));
        h.f(Ridged::noise2d_octaves((i * 3).wrapping_add(i32::MAX - 200), x, y, 4, 1.0 / 70.0));
        h.f(Ridged::noise2d_full(-i, x * 1e7, y * 3e8, 3, 0.7, 1.0 / 20.0));
        h.f(Ridged::noise3d(i, x, y, z, 1.0 / 50.0));
        h.f(Ridged::noise3d_octaves(i, x, y, z, 5, 1.0 / 33.0));
    }
    out.push(format!("ridged {}", h.0));

    let mut h = H::new();
    let mut v = VoronoiNoise::new(987654321, false);
    let mut vm = VoronoiNoise::new(-5, true);
    vm.set_use_distance(true);
    for i in 0..300 {
        let fi = i as f64;
        let x = (fi * 7.31) - 1200.5;
        let y = (fi * -3.17) + 41.25;
        let z = fi * 0.913 - 77.0;
        h.d(v.noise(x, y, 1.0 / 20.0));
        h.d(v.noise3(x, y, z, 1.0 / 25.0));
        h.d(vm.noise(x, y, 1.0 / 20.0));
        h.d(vm.noise3(x, y, z, 1.0 / 25.0));
        v.set_use_distance(i % 2 == 0);
    }
    out.push(format!("voronoi {}", h.0));

    let golden: Vec<&str> = include_str!("../../../oracle/golden/NoiseOracle.txt").lines().collect();
    assert_eq!(out.len(), golden.len());
    for (a, b) in out.iter().zip(golden.iter()) {
        assert_eq!(a, b);
    }
}
