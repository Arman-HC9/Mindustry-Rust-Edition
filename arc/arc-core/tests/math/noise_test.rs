// port of: Arc-160.8/arc-core/test/math/NoiseTest.java
use arc_core::util::log::Log;
use arc_core::util::noise::noise::Noise;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::time::Time;

/// `Math.random()`
fn random() -> f64 {
    arc_core::math::mathf::Mathf::random() as f64
}

/// A performance comparison (it only logs timings).
#[test]
fn perfcomp() {
    let iterations = 1000000;

    for _ in 0..iterations {
        Simplex::raw2d(1, random(), random());
        Noise::raw_noise2(random(), random());
    }

    Time::mark();

    for _ in 0..iterations {
        Noise::raw_noise2(random(), random());
    }

    Log::info("Perlin: @", &[&Time::elapsed()]);

    Time::mark();

    for _ in 0..iterations {
        Simplex::raw2d(1, random(), random());
    }

    Log::info("Simplex: @", &[&Time::elapsed()]);
}
