// port of: Arc-160.8/arc-core/src/arc/util/noise/Ridged.java

//! Ridged perlin noise implementation.

use crate::util::noise::vector_table::RANDOM_VECTORS;

const X_NOISE_GEN: i32 = 1619;
const Y_NOISE_GEN: i32 = 31337;
const Z_NOISE_GEN: i32 = 6971;
const SEED_NOISE_GEN: i32 = 1013;
const SHIFT_NOISE_GEN: i32 = 8;
const QUALITY: i32 = 2;

pub struct Ridged;

fn s_curve(a: f64) -> f64 {
    match QUALITY {
        0 => a,          // fast
        1 => scurve3(a), // STD
        _ => scurve5(a), // best
    }
}

impl Ridged {
    /// `noise2d(int seed, double x, double y, double frequency)`
    pub fn noise2d(seed: i32, x: f64, y: f64, frequency: f64) -> f32 {
        Self::noise2d_octaves(seed, x, y, 1, frequency)
    }

    /// `noise2d(int seed, double x, double y, int octaves, double frequency)`
    pub fn noise2d_octaves(seed: i32, x: f64, y: f64, octaves: i32, frequency: f64) -> f32 {
        Self::noise2d_full(seed, x, y, octaves, 0.5, frequency)
    }

    /// `noise2d(int seed, double x, double y, int octaves, double persistence, double frequency)`
    pub fn noise2d_full(seed: i32, x: f64, y: f64, octaves: i32, persistence: f64, frequency: f64) -> f32 {
        let mut x1 = x * frequency;
        let mut y1 = y * frequency;
        let mut signal;
        let mut value = 0.0;
        let mut weight = 1.0;
        let offset = 1.0;
        let gain = 2.0;
        let mut sweight = 1.0;

        for cur_octave in 0..octaves {
            let nx = range(x1);
            let ny = range(y1);

            // Get the coherent-noise value.
            // Create a unit-length cube aligned along an integer boundary. This cube surrounds the input point.
            let x0 = if nx > 0.0 { nx as i32 } else { (nx as i32).wrapping_sub(1) };
            let x11 = x0.wrapping_add(1);
            let y0 = if ny > 0.0 { ny as i32 } else { (ny as i32).wrapping_sub(1) };
            let y11 = y0.wrapping_add(1);

            // Map the difference between the coordinates of the input value and the
            // coordinates of the cube's outer-lower-left vertex onto an S-curve.
            let xs = s_curve(nx - x0 as f64);
            let ys = s_curve(ny - y0 as f64);

            // Now calculate the noise values at each vertex of the cube. To generate
            // the coherent-noise value at the input point, interpolate these eight
            // noise values using the S-curve value as the interpolant (trilinear
            // interpolation.)
            let s = seed.wrapping_add(cur_octave) & 0x7fffffff;
            let mut n0 = gradient_noise(nx, ny, x0, y0, s);
            let mut n1 = gradient_noise(nx, ny, x11, y0, s);
            let ix0 = lerp(n0, n1, xs);
            n0 = gradient_noise(nx, ny, x0, y11, s);
            n1 = gradient_noise(nx, ny, x11, y11, s);
            let ix1 = lerp(n0, n1, xs);
            let iy0 = lerp(ix0, ix1, ys);

            signal = iy0;

            // Make the ridges.
            signal = signal.abs();
            signal = offset - signal;

            // Square the signal to increase the sharpness of the ridges.
            signal *= signal;

            // The weighting from the previous octave is applied to the signal.
            // Larger values have higher weights, producing sharp points along the ridges.
            signal *= weight;

            // Weight successive contributions by the previous signal.
            weight = signal * gain;
            if weight > 1.0 {
                weight = 1.0;
            }
            if weight < 0.0 {
                weight = 0.0;
            }

            // Add the signal to the output value.
            value += signal * sweight;
            sweight *= persistence;

            // Go to the next octave.
            x1 *= 2.0;
            y1 *= 2.0;
        }

        ((value * 1.25) - 1.0) as f32
    }

    /// `noise3d(int seed, double x, double y, double z, float frequency)`
    pub fn noise3d(seed: i32, x: f64, y: f64, z: f64, frequency: f32) -> f32 {
        Self::noise3d_octaves(seed, x, y, z, 1, frequency)
    }

    /// `noise3d(int seed, double x, double y, double z, int octaves, float frequency)`
    pub fn noise3d_octaves(seed: i32, x: f64, y: f64, z: f64, octaves: i32, frequency: f32) -> f32 {
        let mut x1 = x * frequency as f64;
        let mut y1 = y * frequency as f64;
        let mut z1 = z * frequency as f64;
        let mut signal;
        let mut value = 0.0;
        let mut weight = 1.0;
        let offset = 1.0;
        let gain = 2.0;
        let scaling = 0.5;
        let mut sweight = 1.0;

        for cur_octave in 0..octaves {
            let nx = range(x1);
            let ny = range(y1);
            let nz = range(z1);

            // Get the coherent-noise value.
            // Create a unit-length cube aligned along an integer boundary. This cube surrounds the input point.
            let x0 = if nx > 0.0 { nx as i32 } else { (nx as i32).wrapping_sub(1) };
            let x11 = x0.wrapping_add(1);
            let y0 = if ny > 0.0 { ny as i32 } else { (ny as i32).wrapping_sub(1) };
            let y11 = y0.wrapping_add(1);
            let z0 = if nz > 0.0 { nz as i32 } else { (nz as i32).wrapping_sub(1) };
            let z11 = z0.wrapping_add(1);

            // Map the difference between the coordinates of the input value and the
            // coordinates of the cube's outer-lower-left vertex onto an S-curve.
            let xs = s_curve(nx - x0 as f64);
            let ys = s_curve(ny - y0 as f64);
            let zs = s_curve(nz - z0 as f64);

            // Now calculate the noise values at each vertex of the cube. To generate
            // the coherent-noise value at the input point, interpolate these eight
            // noise values using the S-curve value as the interpolant (trilinear
            // interpolation.)
            let s = seed.wrapping_add(cur_octave) & 0x7fffffff;
            let mut n0 = gradient_noise3d(nx, ny, nz, x0, y0, z0, s);
            let mut n1 = gradient_noise3d(nx, ny, nz, x11, y0, z0, s);
            let mut ix0 = lerp(n0, n1, xs);
            n0 = gradient_noise3d(nx, ny, nz, x0, y11, z0, s);
            n1 = gradient_noise3d(nx, ny, nz, x11, y11, z0, s);
            let mut ix1 = lerp(n0, n1, xs);
            let iy0 = lerp(ix0, ix1, ys);
            n0 = gradient_noise3d(nx, ny, nz, x0, y0, z11, s);
            n1 = gradient_noise3d(nx, ny, nz, x11, y0, z11, s);
            ix0 = lerp(n0, n1, xs);
            n0 = gradient_noise3d(nx, ny, nz, x0, y11, z11, s);
            n1 = gradient_noise3d(nx, ny, nz, x11, y11, z11, s);
            ix1 = lerp(n0, n1, xs);
            let iy1 = lerp(ix0, ix1, ys);
            signal = lerp(iy0, iy1, zs);

            // Make the ridges.
            signal = signal.abs();
            signal = offset - signal;

            // Square the signal to increase the sharpness of the ridges.
            signal *= signal;

            // The weighting from the previous octave is applied to the signal.
            // Larger values have higher weights, producing sharp points along the ridges.
            signal *= weight;

            // Weight successive contributions by the previous signal.
            weight = signal * gain;
            if weight > 1.0 {
                weight = 1.0;
            }
            if weight < 0.0 {
                weight = 0.0;
            }

            // Add the signal to the output value.
            value += signal * sweight;
            sweight *= scaling;

            // Go to the next octave.
            x1 *= 2.0;
            y1 *= 2.0;
            z1 *= 2.0;
        }

        ((value * 1.25) - 1.0) as f32
    }
}

fn range(n: f64) -> f64 {
    if n >= 1073741824.0 {
        (2.0 * (n % 1073741824.0)) - 1073741824.0
    } else if n <= -1073741824.0 {
        (2.0 * (n % 1073741824.0)) + 1073741824.0
    } else {
        n
    }
}

fn gradient_noise3d(fx: f64, fy: f64, fz: f64, ix: i32, iy: i32, iz: i32, seed: i32) -> f64 {
    let mut vector_index = X_NOISE_GEN
        .wrapping_mul(ix)
        .wrapping_add(Y_NOISE_GEN.wrapping_mul(iy))
        .wrapping_add(Z_NOISE_GEN.wrapping_mul(iz))
        .wrapping_add(SEED_NOISE_GEN.wrapping_mul(seed));
    vector_index ^= vector_index >> SHIFT_NOISE_GEN;
    vector_index &= 0xff;
    vector_index *= 3;

    let xv_gradient = RANDOM_VECTORS[vector_index as usize];
    let yv_gradient = RANDOM_VECTORS[vector_index as usize + 1];
    let zv_gradient = RANDOM_VECTORS[vector_index as usize + 2];

    // Set up us another vector equal to the distance between the two
    // vectors passed to this function.
    let xv_point = fx - ix as f64;
    let yv_point = fy - iy as f64;
    let zv_point = fz - iz as f64;

    // Now compute the dot product of the gradient vector with the distance
    // vector. The resulting value is gradient noise. Apply a scaling value
    // so that this noise value ranges from -1.0 to 1.0.
    ((xv_gradient * xv_point) + (yv_gradient * yv_point) + (zv_gradient * zv_point)) * 2.12
}

fn gradient_noise(fx: f64, fy: f64, ix: i32, iy: i32, seed: i32) -> f64 {
    let mut vector_index =
        X_NOISE_GEN.wrapping_mul(ix).wrapping_add(Y_NOISE_GEN.wrapping_mul(iy)).wrapping_add(SEED_NOISE_GEN.wrapping_mul(seed));
    vector_index ^= vector_index >> SHIFT_NOISE_GEN;
    vector_index &= 0xff;
    vector_index *= 3;

    let xv_gradient = RANDOM_VECTORS[vector_index as usize];
    let yv_gradient = RANDOM_VECTORS[vector_index as usize + 1];

    // Set up us another vector equal to the distance between the two
    // vectors passed to this function.
    let xv_point = fx - ix as f64;
    let yv_point = fy - iy as f64;

    // Now compute the dot product of the gradient vector with the distance
    // vector. The resulting value is gradient noise. Apply a scaling value
    // so that this noise value ranges from -1.0 to 1.0.
    ((xv_gradient * xv_point) + (yv_gradient * yv_point)) * 2.12
}

fn lerp(n0: f64, n1: f64, a: f64) -> f64 {
    ((1.0 - a) * n0) + (a * n1)
}

fn scurve3(a: f64) -> f64 {
    a * a * (3.0 - 2.0 * a)
}

fn scurve5(a: f64) -> f64 {
    let a3 = a * a * a;
    let a4 = a3 * a;
    let a5 = a4 * a;
    (6.0 * a5) - (15.0 * a4) + (10.0 * a3)
}
