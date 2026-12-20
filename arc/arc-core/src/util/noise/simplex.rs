// port of: Arc-160.8/arc-core/src/arc/util/noise/Simplex.java

//! Simplex noise (2D/3D seeded, 4D unseeded).
//!
//! Original notes ("TODO this class a disaster"):
//! - nobody knows what range functions return
//! - generally bizarre outputs
//! - bad parameter inputs, have to use 1/scale
//! - may need a replacement with a completely different class
//! - should use float instead of double, nobody needs this sort of precision

use crate::math::mathf::{PI, PI2};
use crate::rt::java::ushr;

static GRAD3: [[i32; 3]; 12] = [
    [1, 1, 0], [-1, 1, 0], [1, -1, 0], [-1, -1, 0],
    [1, 0, 1], [-1, 0, 1], [1, 0, -1], [-1, 0, -1],
    [0, 1, 1], [0, -1, 1], [0, 1, -1], [0, -1, -1],
];

static GRAD4: [[i32; 4]; 32] = [
    [0, 1, 1, 1], [0, 1, 1, -1], [0, 1, -1, 1], [0, 1, -1, -1],
    [0, -1, 1, 1], [0, -1, 1, -1], [0, -1, -1, 1], [0, -1, -1, -1],
    [1, 0, 1, 1], [1, 0, 1, -1], [1, 0, -1, 1], [1, 0, -1, -1],
    [-1, 0, 1, 1], [-1, 0, 1, -1], [-1, 0, -1, 1], [-1, 0, -1, -1],
    [1, 1, 0, 1], [1, 1, 0, -1], [1, -1, 0, 1], [1, -1, 0, -1],
    [-1, 1, 0, 1], [-1, 1, 0, -1], [-1, -1, 0, 1], [-1, -1, 0, -1],
    [1, 1, 1, 0], [1, 1, -1, 0], [1, -1, 1, 0], [1, -1, -1, 0],
    [-1, 1, 1, 0], [-1, 1, -1, 0], [-1, -1, 1, 0], [-1, -1, -1, 0],
];

static SIMPLEX: [[i32; 4]; 64] = [
    [0, 1, 2, 3], [0, 1, 3, 2], [0, 0, 0, 0], [0, 2, 3, 1], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [1, 2, 3, 0],
    [0, 2, 1, 3], [0, 0, 0, 0], [0, 3, 1, 2], [0, 3, 2, 1], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [1, 3, 2, 0],
    [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0],
    [1, 2, 0, 3], [0, 0, 0, 0], [1, 3, 0, 2], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [2, 3, 0, 1], [2, 3, 1, 0],
    [1, 0, 2, 3], [1, 0, 3, 2], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [2, 0, 3, 1], [0, 0, 0, 0], [2, 1, 3, 0],
    [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0],
    [2, 0, 1, 3], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [3, 0, 1, 2], [3, 0, 2, 1], [0, 0, 0, 0], [3, 1, 2, 0],
    [2, 1, 0, 3], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [3, 1, 0, 2], [0, 0, 0, 0], [3, 2, 0, 1], [3, 2, 1, 0],
];

pub struct Simplex;

impl Simplex {
    /// 2D Multi-octave Simplex noise.
    ///
    /// For each octave, a higher frequency/lower amplitude function will be added to the original.
    /// The higher the persistence [0-1], the more of each succeeding octave will be added.
    pub fn noise2d(seed: i32, octaves: f64, persistence: f64, scale: f64, x: f64, y: f64) -> f32 {
        let mut total = 0.0;
        let mut frequency = scale;
        let mut amplitude = 1.0;

        // We have to keep track of the largest possible amplitude,
        // because each octave adds more, and we need a value in [-1, 1].
        let mut max_amplitude = 0.0;

        let mut i = 0;
        while (i as f64) < octaves {
            total += (Self::raw2d(seed, x * frequency, y * frequency) + 1.0) / 2.0 * amplitude;

            frequency *= 2.0;
            max_amplitude += amplitude;
            amplitude *= persistence;
            i += 1;
        }

        (total / max_amplitude) as f32
    }

    /// 3D Multi-octave Simplex noise.
    ///
    /// For each octave, a higher frequency/lower amplitude function will be added to the original.
    /// The higher the persistence [0-1], the more of each succeeding octave will be added.
    pub fn noise3d(seed: i32, octaves: f64, persistence: f64, scale: f64, x: f64, y: f64, z: f64) -> f32 {
        let mut total = 0.0;
        let mut frequency = scale;
        let mut amplitude = 1.0;
        let mut max_amplitude = 0.0;

        let mut i = 0;
        while (i as f64) < octaves {
            total += (Self::raw3d(seed, x * frequency, y * frequency, z * frequency) + 1.0) / 2.0 * amplitude;

            frequency *= 2.0;
            max_amplitude += amplitude;
            amplitude *= persistence;
            i += 1;
        }

        (total / max_amplitude) as f32
    }

    /// 4D Multi-octave Simplex noise.
    ///
    /// For each octave, a higher frequency/lower amplitude function will be added to the original.
    /// The higher the persistence [0-1], the more of each succeeding octave will be added.
    pub fn noise4d(octaves: f64, persistence: f64, scale: f64, x: f64, y: f64, z: f64, w: f64) -> f32 {
        let mut total = 0.0;
        let mut frequency = scale;
        let mut amplitude = 1.0;
        let mut max_amplitude = 0.0;

        let mut i = 0;
        while (i as f64) < octaves {
            total += Self::raw4d(x * frequency, y * frequency, z * frequency, w * frequency) * amplitude;

            frequency *= 2.0;
            max_amplitude += amplitude;
            amplitude *= persistence;
            i += 1;
        }

        (total / max_amplitude) as f32
    }

    /// 2D raw Simplex noise
    pub fn raw2d(seed: i32, x: f64, y: f64) -> f64 {
        // Noise contributions from the three corners
        let n0;
        let n1;
        let n2;

        // Skew the input space to determine which simplex cell we're in
        let f2 = 0.5 * (3.0f64.sqrt() - 1.0);
        // Hairy factor for 2D
        let s = (x + y) * f2;
        let i = fastfloor(x + s);
        let j = fastfloor(y + s);

        let g2 = (3.0 - 3.0f64.sqrt()) / 6.0;
        let t = i.wrapping_add(j) as f64 * g2;
        // Unskew the cell origin back to (x,y) space
        let x0_ = i as f64 - t;
        let y0_ = j as f64 - t;
        // The x,y distances from the cell origin
        let x0 = x - x0_;
        let y0 = y - y0_;

        // For the 2D case, the simplex shape is an equilateral triangle.
        // Determine which simplex we are in.
        // Offsets for second (middle) corner of simplex in (i,j) coords
        let (i1, j1) = if x0 > y0 {
            (1, 0) // lower triangle, XY order: (0,0)->(1,0)->(1,1)
        } else {
            (0, 1) // upper triangle, YX order: (0,0)->(0,1)->(1,1)
        };

        // A step of (1,0) in (i,j) means a step of (1-c,-c) in (x,y), and
        // a step of (0,1) in (i,j) means a step of (-c,1-c) in (x,y), where
        // c = (3-sqrt(3))/6
        let x1 = x0 - i1 as f64 + g2; // Offsets for middle corner in (x,y) unskewed coords
        let y1 = y0 - j1 as f64 + g2;
        let x2 = x0 - 1.0 + 2.0 * g2; // Offsets for last corner in (x,y) unskewed coords
        let y2 = y0 - 1.0 + 2.0 * g2;

        // Work out the hashed gradient indices of the three simplex corners
        let ii = i & 255;
        let jj = j & 255;
        let gi0 = (perm(seed, ii + perm(seed, jj)) % 12) as usize;
        let gi1 = (perm(seed, ii + i1 + perm(seed, jj + j1)) % 12) as usize;
        let gi2 = (perm(seed, ii + 1 + perm(seed, jj + 1)) % 12) as usize;

        // Calculate the contribution from the three corners
        let mut t0 = 0.5 - x0 * x0 - y0 * y0;
        if t0 < 0.0 {
            n0 = 0.0;
        } else {
            t0 *= t0;
            n0 = t0 * t0 * dot2(&GRAD3[gi0], x0, y0); // (x,y) of grad3 used for 2D gradient
        }

        let mut t1 = 0.5 - x1 * x1 - y1 * y1;
        if t1 < 0.0 {
            n1 = 0.0;
        } else {
            t1 *= t1;
            n1 = t1 * t1 * dot2(&GRAD3[gi1], x1, y1);
        }

        let mut t2 = 0.5 - x2 * x2 - y2 * y2;
        if t2 < 0.0 {
            n2 = 0.0;
        } else {
            t2 *= t2;
            n2 = t2 * t2 * dot2(&GRAD3[gi2], x2, y2);
        }

        // Add contributions from each corner to get the final noise value.
        // The result is scaled to return values in the interval [-1,1].
        70.0 * (n0 + n1 + n2)
    }

    /// 3D raw Simplex noise
    pub fn raw3d(seed: i32, x: f64, y: f64, z: f64) -> f64 {
        let n0;
        let n1;
        let n2;
        let n3; // Noise contributions from the four corners

        // Skew the input space to determine which simplex cell we're in
        let f3 = 1.0 / 3.0;
        let s = (x + y + z) * f3; // Very nice and simple skew factor for 3D
        let i = fastfloor(x + s);
        let j = fastfloor(y + s);
        let k = fastfloor(z + s);

        let g3 = 1.0 / 6.0; // Very nice and simple unskew factor, too
        let t = i.wrapping_add(j).wrapping_add(k) as f64 * g3;
        let x0_ = i as f64 - t; // Unskew the cell origin back to (x,y,z) space
        let y0_ = j as f64 - t;
        let z0_ = k as f64 - t;
        let x0 = x - x0_; // The x,y,z distances from the cell origin
        let y0 = y - y0_;
        let z0 = z - z0_;

        // For the 3D case, the simplex shape is a slightly irregular tetrahedron.
        // Determine which simplex we are in.
        // Offsets for second corner of simplex in (i,j,k) coords
        // Offsets for third corner of simplex in (i,j,k) coords
        let (i1, j1, k1, i2, j2, k2);

        if x0 >= y0 {
            if y0 >= z0 {
                (i1, j1, k1, i2, j2, k2) = (1, 0, 0, 1, 1, 0); // X Y Z order
            } else if x0 >= z0 {
                (i1, j1, k1, i2, j2, k2) = (1, 0, 0, 1, 0, 1); // X Z Y order
            } else {
                (i1, j1, k1, i2, j2, k2) = (0, 0, 1, 1, 0, 1); // Z X Y order
            }
        } else {
            // x0<y0
            if y0 < z0 {
                (i1, j1, k1, i2, j2, k2) = (0, 0, 1, 0, 1, 1); // Z Y X order
            } else if x0 < z0 {
                (i1, j1, k1, i2, j2, k2) = (0, 1, 0, 0, 1, 1); // Y Z X order
            } else {
                (i1, j1, k1, i2, j2, k2) = (0, 1, 0, 1, 1, 0); // Y X Z order
            }
        }

        // A step of (1,0,0) in (i,j,k) means a step of (1-c,-c,-c) in (x,y,z),
        // a step of (0,1,0) in (i,j,k) means a step of (-c,1-c,-c) in (x,y,z), and
        // a step of (0,0,1) in (i,j,k) means a step of (-c,-c,1-c) in (x,y,z), where
        // c = 1/6.
        let x1 = x0 - i1 as f64 + g3; // Offsets for second corner in (x,y,z) coords
        let y1 = y0 - j1 as f64 + g3;
        let z1 = z0 - k1 as f64 + g3;
        let x2 = x0 - i2 as f64 + 2.0 * g3; // Offsets for third corner in (x,y,z) coords
        let y2 = y0 - j2 as f64 + 2.0 * g3;
        let z2 = z0 - k2 as f64 + 2.0 * g3;
        let x3 = x0 - 1.0 + 3.0 * g3; // Offsets for last corner in (x,y,z) coords
        let y3 = y0 - 1.0 + 3.0 * g3;
        let z3 = z0 - 1.0 + 3.0 * g3;

        // Work out the hashed gradient indices of the four simplex corners
        let ii = i & 255;
        let jj = j & 255;
        let kk = k & 255;
        let gi0 = (perm(seed, ii + perm(seed, jj + perm(seed, kk))) % 12) as usize;
        let gi1 = (perm(seed, ii + i1 + perm(seed, jj + j1 + perm(seed, kk + k1))) % 12) as usize;
        let gi2 = (perm(seed, ii + i2 + perm(seed, jj + j2 + perm(seed, kk + k2))) % 12) as usize;
        let gi3 = (perm(seed, ii + 1 + perm(seed, jj + 1 + perm(seed, kk + 1))) % 12) as usize;

        // Calculate the contribution from the four corners
        let mut t0 = 0.6 - x0 * x0 - y0 * y0 - z0 * z0;
        if t0 < 0.0 {
            n0 = 0.0;
        } else {
            t0 *= t0;
            n0 = t0 * t0 * dot3(&GRAD3[gi0], x0, y0, z0);
        }

        let mut t1 = 0.6 - x1 * x1 - y1 * y1 - z1 * z1;
        if t1 < 0.0 {
            n1 = 0.0;
        } else {
            t1 *= t1;
            n1 = t1 * t1 * dot3(&GRAD3[gi1], x1, y1, z1);
        }

        let mut t2 = 0.6 - x2 * x2 - y2 * y2 - z2 * z2;
        if t2 < 0.0 {
            n2 = 0.0;
        } else {
            t2 *= t2;
            n2 = t2 * t2 * dot3(&GRAD3[gi2], x2, y2, z2);
        }

        let mut t3 = 0.6 - x3 * x3 - y3 * y3 - z3 * z3;
        if t3 < 0.0 {
            n3 = 0.0;
        } else {
            t3 *= t3;
            n3 = t3 * t3 * dot3(&GRAD3[gi3], x3, y3, z3);
        }

        // Add contributions from each corner to get the final noise value.
        // The result is scaled to stay just inside [-1,1]
        32.0 * (n0 + n1 + n2 + n3)
    }

    /// 4D raw Simplex noise
    pub fn raw4d(x: f64, y: f64, z: f64, w: f64) -> f64 {
        // The skewing and unskewing factors are hairy again for the 4D case
        let f4 = (5.0f64.sqrt() - 1.0) / 4.0;
        let g4 = (5.0 - 5.0f64.sqrt()) / 20.0;
        let n0;
        let n1;
        let n2;
        let n3;
        let n4; // Noise contributions from the five corners

        // Skew the (x,y,z,w) space to determine which cell of 24 simplices we're in
        let s = (x + y + z + w) * f4; // Factor for 4D skewing
        let i = fastfloor(x + s);
        let j = fastfloor(y + s);
        let k = fastfloor(z + s);
        let l = fastfloor(w + s);
        let t = i.wrapping_add(j).wrapping_add(k).wrapping_add(l) as f64 * g4; // Factor for 4D unskewing
        let x0_ = i as f64 - t; // Unskew the cell origin back to (x,y,z,w) space
        let y0_ = j as f64 - t;
        let z0_ = k as f64 - t;
        let w0_ = l as f64 - t;

        let x0 = x - x0_; // The x,y,z,w distances from the cell origin
        let y0 = y - y0_;
        let z0 = z - z0_;
        let w0 = w - w0_;

        // For the 4D case, the simplex is a 4D shape I won't even try to describe.
        // To find out which of the 24 possible simplices we're in, we need to
        // determine the magnitude ordering of x0, y0, z0 and w0.
        // The method below is a good way of finding the ordering of x,y,z,w and
        // then find the correct traversal order for the simplex we're in.
        // First, six pair-wise comparisons are performed between each possible pair
        // of the four coordinates, and the results are used to add up binary bits
        // for an integer index.
        let c1 = if x0 > y0 { 32 } else { 0 };
        let c2 = if x0 > z0 { 16 } else { 0 };
        let c3 = if y0 > z0 { 8 } else { 0 };
        let c4 = if x0 > w0 { 4 } else { 0 };
        let c5 = if y0 > w0 { 2 } else { 0 };
        let c6 = if z0 > w0 { 1 } else { 0 };
        let c = c1 + c2 + c3 + c4 + c5 + c6;
        let sc = &SIMPLEX[c];

        // simplex[c] is a 4-vector with the numbers 0, 1, 2 and 3 in some order.
        // Many values of c will never occur, since e.g. x>y>z>w makes x<z, y<w and x<w
        // impossible. Only the 24 indices which have non-zero entries make any sense.
        // We use a thresholding to set the coordinates in turn from the largest magnitude.
        // The number 3 in the "simplex" array is at the position of the largest coordinate.
        let b = |v: i32, th: i32| if v >= th { 1 } else { 0 };
        let (i1, j1, k1, l1) = (b(sc[0], 3), b(sc[1], 3), b(sc[2], 3), b(sc[3], 3));
        // The number 2 in the "simplex" array is at the second largest coordinate.
        let (i2, j2, k2, l2) = (b(sc[0], 2), b(sc[1], 2), b(sc[2], 2), b(sc[3], 2));
        // The number 1 in the "simplex" array is at the second smallest coordinate.
        let (i3, j3, k3, l3) = (b(sc[0], 1), b(sc[1], 1), b(sc[2], 1), b(sc[3], 1));
        // The fifth corner has all coordinate offsets = 1, so no need to look that up.

        let x1 = x0 - i1 as f64 + g4; // Offsets for second corner in (x,y,z,w) coords
        let y1 = y0 - j1 as f64 + g4;
        let z1 = z0 - k1 as f64 + g4;
        let w1 = w0 - l1 as f64 + g4;
        let x2 = x0 - i2 as f64 + 2.0 * g4; // Offsets for third corner in (x,y,z,w) coords
        let y2 = y0 - j2 as f64 + 2.0 * g4;
        let z2 = z0 - k2 as f64 + 2.0 * g4;
        let w2 = w0 - l2 as f64 + 2.0 * g4;
        let x3 = x0 - i3 as f64 + 3.0 * g4; // Offsets for fourth corner in (x,y,z,w) coords
        let y3 = y0 - j3 as f64 + 3.0 * g4;
        let z3 = z0 - k3 as f64 + 3.0 * g4;
        let w3 = w0 - l3 as f64 + 3.0 * g4;
        let x4 = x0 - 1.0 + 4.0 * g4; // Offsets for last corner in (x,y,z,w) coords
        let y4 = y0 - 1.0 + 4.0 * g4;
        let z4 = z0 - 1.0 + 4.0 * g4;
        let w4 = w0 - 1.0 + 4.0 * g4;

        // Work out the hashed gradient indices of the five simplex corners
        let ii = i & 255;
        let jj = j & 255;
        let kk = k & 255;
        let ll = l & 255;
        let gi0 = ((ii + (jj + (kk + ll))) % 32) as usize;
        let gi1 = ((ii + i1 + (jj + j1 + (kk + k1 + (ll + l1)))) % 32) as usize;
        let gi2 = ((ii + i2 + (jj + j2 + (kk + k2 + (ll + l2)))) % 32) as usize;
        let gi3 = ((ii + i3 + (jj + j3 + (kk + k3 + (ll + l3)))) % 32) as usize;
        let gi4 = ((ii + 1 + (jj + 1 + (kk + 1 + (ll + 1)))) % 32) as usize;

        // Calculate the contribution from the five corners
        let mut t0 = 0.6 - x0 * x0 - y0 * y0 - z0 * z0 - w0 * w0;
        if t0 < 0.0 {
            n0 = 0.0;
        } else {
            t0 *= t0;
            n0 = t0 * t0 * dot4(&GRAD4[gi0], x0, y0, z0, w0);
        }

        let mut t1 = 0.6 - x1 * x1 - y1 * y1 - z1 * z1 - w1 * w1;
        if t1 < 0.0 {
            n1 = 0.0;
        } else {
            t1 *= t1;
            n1 = t1 * t1 * dot4(&GRAD4[gi1], x1, y1, z1, w1);
        }

        let mut t2 = 0.6 - x2 * x2 - y2 * y2 - z2 * z2 - w2 * w2;
        if t2 < 0.0 {
            n2 = 0.0;
        } else {
            t2 *= t2;
            n2 = t2 * t2 * dot4(&GRAD4[gi2], x2, y2, z2, w2);
        }

        let mut t3 = 0.6 - x3 * x3 - y3 * y3 - z3 * z3 - w3 * w3;
        if t3 < 0.0 {
            n3 = 0.0;
        } else {
            t3 *= t3;
            n3 = t3 * t3 * dot4(&GRAD4[gi3], x3, y3, z3, w3);
        }

        let mut t4 = 0.6 - x4 * x4 - y4 * y4 - z4 * z4 - w4 * w4;
        if t4 < 0.0 {
            n4 = 0.0;
        } else {
            t4 *= t4;
            n4 = t4 * t4 * dot4(&GRAD4[gi4], x4, y4, z4, w4);
        }

        // Sum up and scale the result to cover the range [-1,1]
        27.0 * (n0 + n1 + n2 + n3 + n4)
    }

    pub fn raw_tiled(mut x: f64, mut y: f64, x1: f64, y1: f64, mut w: f64, mut h: f64, scl: f64) -> f64 {
        x /= scl;
        y /= scl;
        w /= scl;
        h /= scl;

        let x2 = x1 + w;
        let y2 = y1 + h;

        let s = x / w;
        let t = y / h;
        let dx = x2 - x1;
        let dy = y2 - y1;

        let pi = PI as f64;
        let pi2 = PI2 as f64;
        let nx = x1 + crate::rt::fdlibm::cos(s * 2.0 * pi) * dx / pi2;
        let ny = y1 + crate::rt::fdlibm::cos(t * 2.0 * pi) * dy / pi2;
        let nz = x1 + crate::rt::fdlibm::sin(s * 2.0 * pi) * dx / pi2;
        let nw = y1 + crate::rt::fdlibm::sin(t * 2.0 * pi) * dy / pi2;

        Self::raw4d(nx, ny, nz, nw)
    }
}

/// hash function: seed (any) + x (will be masked to fit in 0-255) -> 0-255
/// thanks to TEttinger on Discord for the negative coordinate discontinuity fix
pub(crate) fn perm(seed: i32, x: i32) -> i32 {
    let mut x = (x & 255).wrapping_mul(0x45d9f3b);
    x = (ushr(x, 16) ^ x).wrapping_mul(0x45d9f3b_i32.wrapping_add(seed));
    x = ushr(x, 16) ^ x;
    x & 0xff
}

fn fastfloor(x: f64) -> i32 {
    if x > 0.0 { x as i32 } else { (x as i32).wrapping_sub(1) }
}

fn dot2(g: &[i32], x: f64, y: f64) -> f64 {
    g[0] as f64 * x + g[1] as f64 * y
}

fn dot3(g: &[i32], x: f64, y: f64, z: f64) -> f64 {
    g[0] as f64 * x + g[1] as f64 * y + g[2] as f64 * z
}

fn dot4(g: &[i32], x: f64, y: f64, z: f64, w: f64) -> f64 {
    g[0] as f64 * x + g[1] as f64 * y + g[2] as f64 * z + g[3] as f64 * w
}
