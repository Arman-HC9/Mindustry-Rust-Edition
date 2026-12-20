// port of: Arc-160.8/arc-core/src/arc/util/noise/Noise.java

//! Perlin noise implementation. ("TODO why dos this class still exist")
//!
//! The static tables live behind a `RwLock` (they are rebuilt by `set_seed`, read everywhere else).

use std::sync::{LazyLock, RwLock};

use crate::math::mathf::{java_dmax as java_max, java_dmin as java_min};
use crate::rt::jrandom::JavaRandom;

const P: i32 = 8;
const B: i32 = 1 << P;
const M: i32 = B - 1;
const NP: i32 = 8;
const N: i32 = 1 << NP;

struct Tables {
    seed: i32,
    p: Vec<i32>,
    g2: Vec<[f64; 2]>,
    g1: Vec<f64>,
    points: [[f64; 3]; 32],
}

static TABLES: LazyLock<RwLock<Tables>> = LazyLock::new(|| {
    let mut t = Tables {
        seed: 100,
        p: vec![0; (B + B + 2) as usize],
        g2: vec![[0.0; 2]; (B + B + 2) as usize],
        g1: vec![0.0; (B + B + 2) as usize],
        points: [[0.0; 3]; 32],
    };
    init(&mut t);
    RwLock::new(t)
});

fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}

fn s_curve(t: f64) -> f64 {
    t * t * (3.0 - t - t)
}

pub struct Noise;

impl Noise {
    /// `rawNoise(double x)`
    pub fn raw_noise(x: f64) -> f64 {
        let tb = TABLES.read().unwrap();
        let t = x + N as f64;
        let bx0 = (t as i32) & M;
        let bx1 = (bx0 + 1) & M;
        let rx0 = t - (t as i32) as f64;
        let rx1 = rx0 - 1.0;

        let sx = s_curve(rx0);
        let u = rx0 * tb.g1[tb.p[bx0 as usize] as usize];
        let v = rx1 * tb.g1[tb.p[bx1 as usize] as usize];

        lerp(sx, u, v)
    }

    /// `snoise(float x, float y, float scale, float mag, float exp)`
    pub fn snoise_exp(x: f32, y: f32, scale: f32, mag: f32, exp: f32) -> f64 {
        crate::rt::fdlibm::pow(Self::raw_noise2((x / scale) as f64, (y / scale) as f64) * mag as f64, exp as f64)
    }

    /// `snoise(float x, float y, float scale, float mag)`
    pub fn snoise(x: f32, y: f32, scale: f32, mag: f32) -> f32 {
        (Self::raw_noise2((x / scale) as f64, (y / scale) as f64) * mag as f64) as f32
    }

    pub fn snoise3(x: f32, y: f32, z: f32, scale: f32, mag: f32) -> f32 {
        (Self::raw_noise3((x / scale) as f64, (y / scale) as f64, (z / scale) as f64) * mag as f64) as f32
    }

    pub fn nnoise(x: f32, y: f32, scale: f32, mag: f32) -> f32 {
        ((Self::snoise(x, y, scale, mag) + mag) as f64 / 2.0) as f32
    }

    /// `noise(float x, float y, float scale, float mag)`
    pub fn noise(x: f32, y: f32, scale: f32, mag: f32) -> f32 {
        (Self::snoise(x, y, scale, mag) as f64 / 2.0) as f32
    }

    /// `noise(float x, float y, float scale, float mag, float xp)`
    pub fn noise_exp(x: f32, y: f32, scale: f32, mag: f32, xp: f32) -> f32 {
        (Self::snoise_exp(x, y, scale, mag, xp) / 2.0) as f32
    }

    pub fn fnoise(x: f32, y: f32, scale: f32, mag: f32) -> f32 {
        (Self::raw_noise2((x / scale) as f64, (y / scale) as f64) * mag as f64) as f32
    }

    /// `rawNoise(double x, double y)`
    pub fn raw_noise2(x: f64, y: f64) -> f64 {
        let tb = TABLES.read().unwrap();
        let p = &tb.p;

        let mut t = x + N as f64;
        let bx0 = (t as i32) & M;
        let bx1 = (bx0 + 1) & M;
        let rx0 = t - (t as i32) as f64;
        let rx1 = rx0 - 1.0;

        t = y + N as f64;
        let by0 = (t as i32) & M;
        let by1 = (by0 + 1) & M;
        let ry0 = t - (t as i32) as f64;
        let ry1 = ry0 - 1.0;

        let i = p[bx0 as usize];
        let j = p[bx1 as usize];

        let b00 = p[(i + by0) as usize];
        let b10 = p[(j + by0) as usize];
        let b01 = p[(i + by1) as usize];
        let b11 = p[(j + by1) as usize];

        let sx = s_curve(rx0);
        let sy = s_curve(ry0);

        let mut q = &tb.g2[b00 as usize];
        let mut u = rx0 * q[0] + ry0 * q[1];
        q = &tb.g2[b10 as usize];
        let mut v = rx1 * q[0] + ry0 * q[1];
        let a = lerp(sx, u, v);

        q = &tb.g2[b01 as usize];
        u = rx0 * q[0] + ry1 * q[1];
        q = &tb.g2[b11 as usize];
        v = rx1 * q[0] + ry1 * q[1];
        let b = lerp(sx, u, v);

        lerp(sy, a, b)
    }

    /// `rawNoise(double x, double y, double z)`
    pub fn raw_noise3(x: f64, y: f64, z: f64) -> f64 {
        let tb = TABLES.read().unwrap();
        let p = &tb.p;
        let g = |i: i32| &tb.points[(i % 32) as usize];

        let mut bx = (x.floor() % B as f64) as i32;
        if bx < 0 {
            bx += B;
        }
        let rx0 = x - x.floor();
        let rx1 = rx0 - 1.0;

        let mut by = (y.floor() % B as f64) as i32;
        if by < 0 {
            by += B;
        }
        let ry0 = y - y.floor();
        let ry1 = ry0 - 1.0;

        let mut bz = (z.floor() % B as f64) as i32;
        if bz < 0 {
            bz += B;
        }
        let mut rz = z - z.floor();

        let b0 = p[bx as usize];

        bx += 1;

        let b1 = p[bx as usize];

        let b00 = p[(b0 + by) as usize];
        let b10 = p[(b1 + by) as usize];

        by += 1;

        let b01 = p[(b0 + by) as usize];
        let b11 = p[(b1 + by) as usize];

        let sx = s_curve(rx0);
        let sy = s_curve(ry0);
        let sz = s_curve(rz);

        let mut q = g(b00 + bz);
        let mut u = rx0 * q[0] + ry0 * q[1] + rz * q[2];
        q = g(b10 + bz);
        let mut v = rx1 * q[0] + ry0 * q[1] + rz * q[2];
        let mut a = lerp(sx, u, v);
        q = g(b01 + bz);
        u = rx0 * q[0] + ry1 * q[1] + rz * q[2];
        q = g(b11 + bz);
        v = rx1 * q[0] + ry1 * q[1] + rz * q[2];
        let mut b = lerp(sx, u, v);
        let c = lerp(sy, a, b);
        bz += 1;
        rz -= 1.0;
        q = g(b00 + bz);
        u = rx0 * q[0] + ry0 * q[1] + rz * q[2];
        q = g(b10 + bz);
        v = rx1 * q[0] + ry0 * q[1] + rz * q[2];
        a = lerp(sx, u, v);
        q = g(b01 + bz);
        u = rx0 * q[0] + ry1 * q[1] + rz * q[2];
        q = g(b11 + bz);
        v = rx1 * q[0] + ry1 * q[1] + rz * q[2];
        b = lerp(sx, u, v);
        let d = lerp(sy, a, b);

        lerp(sz, c, d)
    }

    pub fn set_seed(s: i32) {
        let mut t = TABLES.write().unwrap();
        t.seed = s;
        init(&mut t);
    }
}

fn init(t: &mut Tables) {
    let mut r = JavaRandom::with_seed(t.seed as i64);
    let mut i = 0;
    while i < B {
        let iu = i as usize;
        t.p[iu] = i;
        t.g1[iu] = 2.0 * r.next_double() - 1.0;

        let (mut u, mut v);
        loop {
            u = 2.0 * r.next_double() - 1.0;
            v = 2.0 * r.next_double() - 1.0;
            if !(u * u + v * v > 1.0
                || u.abs() > 2.5 * v.abs()
                || v.abs() > 2.5 * u.abs()
                || (u.abs() - v.abs()).abs() < 0.4)
            {
                break;
            }
        }
        t.g2[iu][0] = u;
        t.g2[iu][1] = v;
        normalize2(&mut t.g2[iu]);

        loop {
            let u = 2.0 * r.next_double() - 1.0;
            let v = 2.0 * r.next_double() - 1.0;
            let w = 2.0 * r.next_double() - 1.0;
            let uu = u.abs();
            let vv = v.abs();
            let ww = w.abs();
            let lo = java_min(uu, java_min(vv, ww));
            let hi = java_max(uu, java_max(vv, ww));
            if !(u * u + v * v + w * w > 1.0
                || hi > 4.0 * lo
                || java_min((uu - vv).abs(), java_min((uu - ww).abs(), (vv - ww).abs())) < 0.2)
            {
                break;
            }
        }
        i += 1;
    }

    loop {
        i -= 1;
        if i <= 0 {
            break;
        }
        let k = t.p[i as usize];
        let j = (r.next_long() & M as i64) as i32;
        t.p[i as usize] = t.p[j as usize];
        t.p[j as usize] = k;
    }
    for i in 0..(B + 2) as usize {
        t.p[B as usize + i] = t.p[i];
        t.g1[B as usize + i] = t.g1[i];
        for j in 0..2 {
            t.g2[B as usize + i][j] = t.g2[i][j];
        }
    }

    let points = &mut t.points;
    let s3 = (1.0f64 / 3.0).sqrt();
    points[3] = [s3, s3, s3];
    let r2 = (1.0f64 / 2.0).sqrt();
    let s = (2.0 + r2 + r2).sqrt();

    for i in 0..3 {
        for j in 0..3 {
            points[i][j] = (if i == j { 1.0 + r2 + r2 } else { r2 }) / s;
        }
    }
    for i in 0..=1 {
        for j in 0..=1 {
            for k in 0..=1 {
                let n = i + j * 2 + k * 4;
                if n > 0 {
                    for m in 0..4 {
                        points[4 * n + m][0] = (if i == 0 { 1.0 } else { -1.0 }) * points[m][0];
                        points[4 * n + m][1] = (if j == 0 { 1.0 } else { -1.0 }) * points[m][1];
                        points[4 * n + m][2] = (if k == 0 { 1.0 } else { -1.0 }) * points[m][2];
                    }
                }
            }
        }
    }
}

fn normalize2(v: &mut [f64; 2]) {
    let s = (v[0] * v[0] + v[1] * v[1]).sqrt();
    v[0] /= s;
    v[1] /= s;
}
