//! `java.util.Random`: the 48-bit linear congruential generator, bit-exact with the JDK.

use crate::rt::java::lushr;

const MULTIPLIER: i64 = 0x5DEECE66D;
const ADDEND: i64 = 0xB;
const MASK: i64 = (1i64 << 48) - 1;
const DOUBLE_UNIT: f64 = 1.0 / (1i64 << 53) as f64;

#[derive(Clone, Debug)]
pub struct JavaRandom {
    seed: i64,
    next_next_gaussian: f64,
    have_next_next_gaussian: bool,
}

impl Default for JavaRandom {
    fn default() -> Self {
        Self::new()
    }
}

impl JavaRandom {
    /// `new Random()`: a seed likely to be distinct from any other invocation.
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicI64, Ordering};
        static UNIQ: AtomicI64 = AtomicI64::new(8682522807148012);
        let u = UNIQ
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.wrapping_mul(1181783497276652981)))
            .unwrap()
            .wrapping_mul(1181783497276652981);
        Self::with_seed(u ^ crate::rt::java::nano_time())
    }

    /// `new Random(long seed)`
    pub fn with_seed(seed: i64) -> Self {
        JavaRandom { seed: (seed ^ MULTIPLIER) & MASK, next_next_gaussian: 0.0, have_next_next_gaussian: false }
    }

    pub fn set_seed(&mut self, seed: i64) {
        self.seed = (seed ^ MULTIPLIER) & MASK;
        self.have_next_next_gaussian = false;
    }

    /// `next(int bits)`
    pub fn next(&mut self, bits: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(MULTIPLIER).wrapping_add(ADDEND) & MASK;
        lushr(self.seed, 48 - bits) as i32
    }

    pub fn next_int(&mut self) -> i32 {
        self.next(32)
    }

    /// `nextInt(int bound)`
    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            panic!("IllegalArgumentException: bound must be positive");
        }
        let mut r = self.next(31);
        let m = bound - 1;
        if (bound & m) == 0 {
            r = ((bound as i64 * r as i64) >> 31) as i32;
        } else {
            let mut u = r;
            loop {
                r = u % bound;
                if u.wrapping_sub(r).wrapping_add(m) >= 0 {
                    break;
                }
                u = self.next(31);
            }
        }
        r
    }

    pub fn next_long(&mut self) -> i64 {
        ((self.next(32) as i64) << 32).wrapping_add(self.next(32) as i64)
    }

    pub fn next_boolean(&mut self) -> bool {
        self.next(1) != 0
    }

    pub fn next_float(&mut self) -> f32 {
        self.next(24) as f32 / (1 << 24) as f32
    }

    pub fn next_double(&mut self) -> f64 {
        (((self.next(26) as i64) << 27) + self.next(27) as i64) as f64 * DOUBLE_UNIT
    }

    /// `nextBytes(byte[])`
    pub fn next_bytes(&mut self, bytes: &mut [u8]) {
        let len = bytes.len();
        let mut i = 0;
        while i < len {
            let mut rnd = self.next_int();
            let mut n = std::cmp::min(len - i, 4);
            while n > 0 {
                bytes[i] = rnd as u8;
                i += 1;
                rnd >>= 8;
                n -= 1;
            }
        }
    }

    /// `nextGaussian()`: the polar method with `StrictMath.log`/`sqrt`.
    pub fn next_gaussian(&mut self) -> f64 {
        if self.have_next_next_gaussian {
            self.have_next_next_gaussian = false;
            return self.next_next_gaussian;
        }
        loop {
            let v1 = 2.0 * self.next_double() - 1.0;
            let v2 = 2.0 * self.next_double() - 1.0;
            let s = v1 * v1 + v2 * v2;
            if s < 1.0 && s != 0.0 {
                let multiplier = (-2.0 * crate::rt::fdlibm::log(s) / s).sqrt();
                self.next_next_gaussian = v2 * multiplier;
                self.have_next_next_gaussian = true;
                return v1 * multiplier;
            }
        }
    }
}

