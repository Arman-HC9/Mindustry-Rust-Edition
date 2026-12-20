// port of: Arc-160.8/arc-core/src/arc/util/noise/VoronoiNoise.java

//! Noise module that outputs Voronoi cells.
//!
//! In mathematics, a *Voronoi cell* is a region containing all the
//! points that are closer to a specific *seed point* than to any
//! other seed point.  These cells mesh with one another, producing
//! polygon-like formations.
//!
//! By default, this noise module randomly places a seed point within
//! each unit cube.  By modifying the *frequency* of the seed points,
//! an application can change the distance between seed points.  The
//! higher the frequency, the closer together this noise module places
//! the seed points, which reduces the size of the cells.
//!
//! This noise module assigns each Voronoi cell with a random constant
//! value from a coherent-noise function.
//!
//! This noise module can optionally add the distance from the nearest
//! seed to the output value.  To enable this feature, call
//! `set_use_distance(true)`.  This causes the points in the Voronoi cells
//! to increase in value the further away that point is from the nearest
//! seed point.

use crate::math::rand::Rand;
use crate::rt::jrandom::JavaRandom;

//for speed, we can approximate the sqrt term in the distance funtions
const SQRT_2: f64 = 1.4142135623730950488;
const SQRT_3: f64 = 1.7320508075688772935;

#[derive(Clone, Debug)]
pub struct VoronoiNoise {
    //You can either use the feature point height (for biomes or solid pillars), or the distance to the feature point
    use_distance: bool,
    seed: i64,
    use_manhattan: bool,
    rnd: Rand,
}

impl VoronoiNoise {
    pub fn new(seed: i64, use_manhattan: bool) -> Self {
        VoronoiNoise { use_distance: false, seed, use_manhattan, rnd: Rand::new() }
    }

    /// To avoid having to store the feature points, we use a hash function
    /// of the coordinates and the seed instead. Those big scary numbers are
    /// arbitrary primes.
    pub fn value_noise2d(x: i32, z: i32, seed: i64) -> f64 {
        let mut n: i64 = ((1619i32.wrapping_mul(x).wrapping_add(6971i32.wrapping_mul(z))) as i64).wrapping_add(1013i64.wrapping_mul(seed)) & 0x7fffffff;
        n = (n >> 13) ^ n;
        1.0 - ((n.wrapping_mul(n.wrapping_mul(n).wrapping_mul(60493).wrapping_add(19990303)).wrapping_add(1376312589) & 0x7fffffff) as f64 / 1073741824.0)
    }

    pub fn value_noise3d(x: i32, y: i32, z: i32, seed: i64) -> f64 {
        let mut n: i64 = ((1619i32.wrapping_mul(x).wrapping_add(31337i32.wrapping_mul(y)).wrapping_add(6971i32.wrapping_mul(z))) as i64)
            .wrapping_add(1013i64.wrapping_mul(seed))
            & 0x7fffffff;
        n = (n >> 13) ^ n;
        1.0 - ((n.wrapping_mul(n.wrapping_mul(n).wrapping_mul(60493).wrapping_add(19990303)).wrapping_add(1376312589) & 0x7fffffff) as f64 / 1073741824.0)
    }

    fn get_distance2(&self, x_dist: f64, z_dist: f64) -> f64 {
        if self.use_manhattan { x_dist + z_dist } else { (x_dist * x_dist + z_dist * z_dist).sqrt() / SQRT_2 }
    }

    fn get_distance3(&self, x_dist: f64, y_dist: f64, z_dist: f64) -> f64 {
        if self.use_manhattan {
            x_dist + y_dist + z_dist
        } else {
            (x_dist * x_dist + y_dist * y_dist + z_dist * z_dist).sqrt() / SQRT_3
        }
    }

    pub fn is_use_distance(&self) -> bool {
        self.use_distance
    }

    pub fn set_use_distance(&mut self, use_distance: bool) {
        self.use_distance = use_distance;
    }

    pub fn get_seed(&self) -> i64 {
        self.seed
    }

    pub fn set_seed(&mut self, seed: i64) {
        self.seed = seed;
    }

    /// `noise(double x, double z, double frequency)`
    pub fn noise(&mut self, mut x: f64, mut z: f64, frequency: f64) -> f64 {
        x *= frequency;
        z *= frequency;
        self.rnd.set_seed(self.seed);
        let result = self.rnd.next_long();
        let x_int = if x > 0.0 { x as i32 } else { (x as i32).wrapping_sub(1) };
        let z_int = if z > 0.0 { z as i32 } else { (z as i32).wrapping_sub(1) };
        let mut min_dist = 32000000.0;
        let mut x_candidate = 0.0;
        let mut z_candidate = 0.0;
        for z_cur in z_int - 2..=z_int + 2 {
            for x_cur in x_int - 2..=x_int + 2 {
                let x_pos = x_cur as f64 + Self::value_noise2d(x_cur, z_cur, self.seed);
                let z_pos = z_cur as f64 + Self::value_noise2d(x_cur, z_cur, result);
                let x_dist = x_pos - x;
                let z_dist = z_pos - z;
                let dist = x_dist * x_dist + z_dist * z_dist;
                if dist < min_dist {
                    min_dist = dist;
                    x_candidate = x_pos;
                    z_candidate = z_pos;
                }
            }
        }
        if self.use_distance {
            let x_dist = x_candidate - x;
            let z_dist = z_candidate - z;
            self.get_distance2(x_dist, z_dist)
        } else {
            Self::value_noise2d(x_candidate.floor() as i32, z_candidate.floor() as i32, self.seed)
        }
    }

    /// `noise(double x, double y, double z, double frequency)`
    pub fn noise3(&self, mut x: f64, mut y: f64, mut z: f64, frequency: f64) -> f64 {
        // Inside each unit cube, there is a seed point at a random position.  Go
        // through each of the nearby cubes until we find a cube with a seed point
        // that is closest to the specified position.
        x *= frequency;
        y *= frequency;
        z *= frequency;
        let x_int = if x > 0.0 { x as i32 } else { (x as i32).wrapping_sub(1) };
        let y_int = if y > 0.0 { y as i32 } else { (y as i32).wrapping_sub(1) };
        let z_int = if z > 0.0 { z as i32 } else { (z as i32).wrapping_sub(1) };
        let mut min_dist = 32000000.0;
        let mut x_candidate = 0.0;
        let mut y_candidate = 0.0;
        let mut z_candidate = 0.0;
        let mut rand = JavaRandom::with_seed(self.seed);
        for z_cur in z_int - 2..=z_int + 2 {
            for y_cur in y_int - 2..=y_int + 2 {
                for x_cur in x_int - 2..=x_int + 2 {
                    // Calculate the position and distance to the seed point inside of
                    // this unit cube.
                    let x_pos = x_cur as f64 + Self::value_noise3d(x_cur, y_cur, z_cur, self.seed);
                    let y_pos = y_cur as f64 + Self::value_noise3d(x_cur, y_cur, z_cur, rand.next_long());
                    let z_pos = z_cur as f64 + Self::value_noise3d(x_cur, y_cur, z_cur, rand.next_long());
                    let x_dist = x_pos - x;
                    let y_dist = y_pos - y;
                    let z_dist = z_pos - z;
                    let dist = x_dist * x_dist + y_dist * y_dist + z_dist * z_dist;
                    if dist < min_dist {
                        // This seed point is closer to any others found so far, so record
                        // this seed point.
                        min_dist = dist;
                        x_candidate = x_pos;
                        y_candidate = y_pos;
                        z_candidate = z_pos;
                    }
                }
            }
        }
        if self.use_distance {
            let x_dist = x_candidate - x;
            let y_dist = y_candidate - y;
            let z_dist = z_candidate - z;
            self.get_distance3(x_dist, y_dist, z_dist)
        } else {
            Self::value_noise3d(x_candidate.floor() as i32, y_candidate.floor() as i32, z_candidate.floor() as i32, self.seed)
        }
    }
}
