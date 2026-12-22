// port of: Arc-160.8/arc-core/src/arc/math/Rand.java

use crate::rt::java::lushr;

/// Normalization constant for double.
const NORM_DOUBLE: f64 = 1.0 / (1i64 << 53) as f64;
/// Normalization constant for float.
const NORM_FLOAT: f64 = 1.0 / (1i64 << 24) as f64;

/// This class implements the xorshift128+ algorithm that is a very fast, top-quality 64-bit pseudo-random number generator.
/// Its cycle length is 2^128 - 1. Instances are not thread-safe.
///
/// Also carries the `java.util.Random` superclass state used by `nextGaussian`.
#[derive(Clone, Debug)]
pub struct Rand {
    /// The first half of the internal state of this pseudo-random number generator.
    pub seed0: i64,
    /// The second half of the internal state of this pseudo-random number generator.
    pub seed1: i64,
    next_next_gaussian: f64,
    have_next_next_gaussian: bool,
}

impl Default for Rand {
    fn default() -> Self {
        Self::new()
    }
}

impl Rand {
    /// Creates a new random number generator with a seed very likely to be distinct from any other invocation.
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicI64, Ordering};
        // java.util.Random(): seedUniquifier ^ System.nanoTime()
        static UNIQ: AtomicI64 = AtomicI64::new(8682522807148012);
        let u = UNIQ
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| Some(v.wrapping_mul(1181783497276652981)))
            .unwrap()
            .wrapping_mul(1181783497276652981);
        let seed = u ^ crate::rt::java::nano_time() ^ crate::rt::java::current_time_millis().wrapping_mul(0x5DEECE66D);
        Self::with_seed(seed)
    }

    /// Creates a new random number generator using a single `long` seed.
    pub fn with_seed(seed: i64) -> Self {
        let mut r = Rand { seed0: 0, seed1: 0, next_next_gaussian: 0.0, have_next_next_gaussian: false };
        r.set_seed(seed);
        r
    }

    /// Creates a new random number generator using two `long` seeds.
    pub fn with_state(seed0: i64, seed1: i64) -> Self {
        let mut r = Rand { seed0: 0, seed1: 0, next_next_gaussian: 0.0, have_next_next_gaussian: false };
        r.set_state(seed0, seed1);
        r
    }

    fn murmur_hash3(mut x: i64) -> i64 {
        x ^= lushr(x, 33);
        x = x.wrapping_mul(0xff51afd7ed558ccdu64 as i64);
        x ^= lushr(x, 33);
        x = x.wrapping_mul(0xc4ceb9fe1a85ec53u64 as i64);
        x ^= lushr(x, 33);
        x
    }

    /// Returns the next pseudo-random, uniformly distributed `long` value.
    pub fn next_long(&mut self) -> i64 {
        #[cfg(debug_assertions)]
        crate::rt::scene_dump::trace_random(self);
        let mut s1 = self.seed0;
        let s0 = self.seed1;
        self.seed0 = s0;
        s1 ^= s1.wrapping_shl(23);
        self.seed1 = s1 ^ s0 ^ lushr(s1, 17) ^ lushr(s0, 26);
        self.seed1.wrapping_add(s0)
    }

    /// `protected final int next(int bits)`
    pub fn next(&mut self, bits: i32) -> i32 {
        (self.next_long() & (1i64.wrapping_shl(bits as u32).wrapping_sub(1))) as i32
    }

    /// Returns the next pseudo-random, uniformly distributed `int` value.
    pub fn next_int(&mut self) -> i32 {
        self.next_long() as i32
    }

    /// Returns a pseudo-random `int` between 0 (inclusive) and `n` (exclusive).
    pub fn next_int_n(&mut self, n: i32) -> i32 {
        self.next_long_n(n as i64) as i32
    }

    /// Returns a pseudo-random `long` between 0 (inclusive) and `n` (exclusive).
    /// Panics (IllegalArgumentException) if `n <= 0`.
    pub fn next_long_n(&mut self, n: i64) -> i64 {
        if n <= 0 {
            panic!("n must be positive");
        }
        loop {
            let bits = lushr(self.next_long(), 1);
            let value = bits % n;
            if bits.wrapping_sub(value).wrapping_add(n - 1) >= 0 {
                return value;
            }
        }
    }

    /// Returns a pseudo-random `double` between 0.0 and 1.0.
    pub fn next_double(&mut self) -> f64 {
        lushr(self.next_long(), 11) as f64 * NORM_DOUBLE
    }

    /// Returns a pseudo-random `float` between 0.0 and 1.0.
    pub fn next_float(&mut self) -> f32 {
        (lushr(self.next_long(), 40) as f64 * NORM_FLOAT) as f32
    }

    /// Returns a pseudo-random `boolean`.
    pub fn next_boolean(&mut self) -> bool {
        (self.next_long() & 1) != 0
    }

    /// Generates random bytes and places them into a user-supplied byte array.
    pub fn next_bytes(&mut self, bytes: &mut [i8]) {
        let mut i = bytes.len();
        while i != 0 {
            let mut n = if i < 8 { i } else { 8 };
            let mut bits = self.next_long();
            while n != 0 {
                n -= 1;
                i -= 1;
                bytes[i] = bits as i8;
                bits >>= 8;
            }
        }
    }

    /// Inherited from `java.util.Random.nextGaussian()` (polar method, StrictMath).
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
                let multiplier = crate::rt::fdlibm::sqrt(-2.0 * crate::rt::fdlibm::log(s) / s);
                self.next_next_gaussian = v2 * multiplier;
                self.have_next_next_gaussian = true;
                return v1 * multiplier;
            }
        }
    }

    /// Sets the internal seed of this generator based on the given `long` value (hashed twice).
    /// A zero seed is replaced by `Long.MIN_VALUE`.
    pub fn set_seed(&mut self, seed: i64) {
        let seed0 = Self::murmur_hash3(if seed == 0 { i64::MIN } else { seed });
        self.set_state(seed0, Self::murmur_hash3(seed0));
        // java.util.Random.setSeed also clears the gaussian cache
        self.have_next_next_gaussian = false;
    }

    pub fn chance(&mut self, chance: f64) -> bool {
        self.next_double() < chance
    }

    /// `range(float amount)`
    pub fn range(&mut self, amount: f32) -> f32 {
        self.next_float() * amount * 2.0 - amount
    }

    /// `random(float max)`
    pub fn random(&mut self, max: f32) -> f32 {
        self.next_float() * max
    }

    /// `random(int max)`, inclusive.
    pub fn random_int(&mut self, max: i32) -> i32 {
        self.next_int_n(max.wrapping_add(1))
    }

    /// `random(float min, float max)`
    pub fn random_range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_float()
    }

    /// `range(int amount)`
    pub fn range_int(&mut self, amount: i32) -> i32 {
        self.next_int_n(amount.wrapping_mul(2).wrapping_add(1)) - amount
    }

    /// `random(int min, int max)`, inclusive.
    pub fn random_int_range(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        min + self.next_int_n(max - min + 1)
    }

    /// Sets the internal state of this generator.
    pub fn set_state(&mut self, seed0: i64, seed1: i64) {
        self.seed0 = seed0;
        self.seed1 = seed1;
    }

    /// Returns the internal seeds to allow state saving (`seed` must be 0 or 1).
    pub fn get_state(&self, seed: i32) -> i64 {
        if seed == 0 { self.seed0 } else { self.seed1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic() {
        let mut a = Rand::with_seed(1234);
        let mut b = Rand::with_seed(1234);
        for _ in 0..100 {
            assert_eq!(a.next_long(), b.next_long());
        }
        let f = a.next_float();
        assert!((0.0..1.0).contains(&f));
        let i = a.next_int_n(10);
        assert!((0..10).contains(&i));
    }
}
