// port of: Arc-160.8/arc-core/src/arc/math/Mathf.java

//! Utility and fast math functions (lookup-table sin/cos, Java-exact rounding helpers, random helpers).
//!
//! Port notes: Java overloads get suffixed names (the Java signature is in each doc comment).
//! `Mathf.rand` and the internal `seedr` are per-thread (`Mathf::rand()`), matching Java's single main
//! thread usage. `java.lang.Math` functions use `libm` (fdlibm) for Java-identical results.

use std::cell::UnsafeCell;
use std::sync::OnceLock;

use super::geom::position::Position;
use super::geom::vec2::Vec2;
use super::geom::vector::Vector;
use super::rand::Rand;
use crate::util::time::Time;

pub struct Mathf;

pub const SIGNS: [i32; 2] = [-1, 1];
pub const ZERO_ONE: [i32; 2] = [0, 1];
pub const BOOLEANS: [bool; 2] = [true, false];
pub const FLOAT_ROUNDING_ERROR: f32 = 0.000001; // 32 bits
pub const PI: f32 = 3.1415927;
pub const pi: f32 = PI;
pub const halfPi: f32 = PI / 2.0;
pub const PI2: f32 = PI * 2.0;
pub const E: f32 = 2.7182818;
/// `Mathf.sqrt(2f)`
pub const sqrt2: f32 = 1.4142135;
/// `Mathf.sqrt(3f)`
pub const sqrt3: f32 = 1.7320508;
/// multiply by this to convert from radians to degrees
pub const radiansToDegrees: f32 = 180.0 / PI;
pub const radDeg: f32 = radiansToDegrees;
/// multiply by this to convert from degrees to radians
pub const degreesToRadians: f32 = PI / 180.0;
pub const degRad: f32 = degreesToRadians;
pub const doubleDegRad: f64 = 0.017453292519943295;
pub const doubleRadDeg: f64 = 57.29577951308232;

const SIN_BITS: i32 = 14; // 16KB. Adjust for accuracy.
const SIN_MASK: i32 = !(-1 << SIN_BITS);
const SIN_COUNT: i32 = SIN_MASK + 1;
const RAD_FULL: f32 = PI * 2.0;
const DEG_FULL: f32 = 360.0;
const RAD_TO_INDEX: f32 = SIN_COUNT as f32 / RAD_FULL;
const DEG_TO_INDEX: f32 = SIN_COUNT as f32 / DEG_FULL;
const BIG_ENOUGH_INT: i32 = 16 * 1024;
const BIG_ENOUGH_FLOOR: f64 = BIG_ENOUGH_INT as f64;
const CEIL: f64 = 0.9999999;
const BIG_ENOUGH_ROUND: f64 = (BIG_ENOUGH_INT as f32 + 0.5) as f64;

fn sin_table() -> &'static [f32] {
    static TABLE: OnceLock<Vec<f32>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = vec![0f32; SIN_COUNT as usize];
        for i in 0..SIN_COUNT {
            t[i as usize] = crate::rt::fdlibm::sin(((i as f32 + 0.5) / SIN_COUNT as f32 * RAD_FULL) as f64) as f32;
        }
        let mut i = 0;
        while i < 360 {
            t[((i as f32 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] =
                crate::rt::fdlibm::sin((i as f32 * degreesToRadians) as f64) as f32;
            i += 90;
        }
        t[0] = 0.0;
        t[((90.0 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] = 1.0;
        t[((180.0 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] = 0.0;
        t[((270.0 * DEG_TO_INDEX) as i32 & SIN_MASK) as usize] = -1.0;
        t
    })
}

thread_local! {
    static RAND: UnsafeCell<Rand> = UnsafeCell::new(Rand::new());
    static SEEDR: UnsafeCell<Rand> = UnsafeCell::new(Rand::new());
}

#[allow(non_upper_case_globals)]
impl Mathf {
    /// `signs`
    pub const signs: [i32; 2] = [-1, 1];
    /// `zeroOne`
    pub const zeroOne: [i32; 2] = [0, 1];
    /// `booleans`
    pub const booleans: [bool; 2] = [true, false];

    /// `Mathf.rand` (the shared random generator of this thread).
    #[allow(clippy::mut_from_ref)]
    pub fn rand() -> &'static mut Rand {
        // SAFETY: thread-local, never sent to another thread; callers don't hold it across calls that use it.
        RAND.with(|r| unsafe { &mut *r.get() })
    }

    fn seedr() -> &'static mut Rand {
        SEEDR.with(|r| unsafe { &mut *r.get() })
    }

    /// The sin lookup table (for tests).
    pub fn sin_table() -> &'static [f32] {
        sin_table()
    }

    /// Returns the sine in radians from a lookup table.
    #[inline]
    pub fn sin(radians: f32) -> f32 {
        sin_table()[((radians * RAD_TO_INDEX) as i32 & SIN_MASK) as usize]
    }

    /// Returns the cosine in radians from a lookup table.
    #[inline]
    pub fn cos(radians: f32) -> f32 {
        sin_table()[(((radians + PI / 2.0) * RAD_TO_INDEX) as i32 & SIN_MASK) as usize]
    }

    /// Returns the sine in degrees from a lookup table.
    #[inline]
    pub fn sin_deg(degrees: f32) -> f32 {
        sin_table()[((degrees * DEG_TO_INDEX) as i32 & SIN_MASK) as usize]
    }

    /// Returns the cosine in degrees from a lookup table.
    #[inline]
    pub fn cos_deg(degrees: f32) -> f32 {
        sin_table()[(((degrees + 90.0) * DEG_TO_INDEX) as i32 & SIN_MASK) as usize]
    }

    /// `absin(float scl, float mag)`: uses `Time.time`.
    pub fn absin_time(scl: f32, mag: f32) -> f32 {
        Self::absin(Time::get().time, scl, mag)
    }

    /// `absin(float in, float scl, float mag)`
    pub fn absin(r#in: f32, scl: f32, mag: f32) -> f32 {
        (Self::sin_scl(r#in, scl * 2.0, mag) + mag) / 2.0
    }

    /// `tan(float radians, float scl, float mag)`
    pub fn tan(radians: f32, scl: f32, mag: f32) -> f32 {
        (Self::sin(radians / scl)) / (Self::cos(radians / scl)) * mag
    }

    /// `sin(float scl, float mag)`: uses `Time.time`.
    pub fn sin_time(scl: f32, mag: f32) -> f32 {
        Self::sin(Time::get().time / scl) * mag
    }

    /// `sin(float radians, float scl, float mag)`
    pub fn sin_scl(radians: f32, scl: f32, mag: f32) -> f32 {
        Self::sin(radians / scl) * mag
    }

    /// `cos(float radians, float scl, float mag)`
    pub fn cos_scl(radians: f32, scl: f32, mag: f32) -> f32 {
        Self::cos(radians / scl) * mag
    }

    /// Angle in degrees [0, 360) using the approximated `atan2`.
    pub fn angle(x: f32, y: f32) -> f32 {
        let mut result = Self::atan2(x, y) * radDeg;
        if result < 0.0 {
            result += 360.0;
        }
        result
    }

    /// Angle in degrees [0, 360) using `Math.atan2`.
    pub fn angle_exact(x: f32, y: f32) -> f32 {
        let mut result = crate::rt::fdlibm::atan2(y as f64, x as f64) as f32 * radDeg;
        if result < 0.0 {
            result += 360.0;
        }
        result
    }

    /// Wraps the given angle to the range [-PI, PI].
    pub fn wrap_angle_around_zero(a: f32) -> f32 {
        if a >= 0.0 {
            let mut rotation = a % PI2;
            if rotation > PI {
                rotation -= PI2;
            }
            rotation
        } else {
            let mut rotation = -a % PI2;
            if rotation > PI {
                rotation -= PI2;
            }
            -rotation
        }
    }

    fn atn(i: f64) -> f32 {
        // We use double precision internally, because some constants need double precision.
        let n = i.abs();
        // c uses the "equally-good" formulation that permits n to be from 0 to almost infinity.
        let c = (n - 1.0) / (n + 1.0);
        // The approximation needs 6 odd powers of c.
        let c2 = c * c;
        let c3 = c * c2;
        let c5 = c3 * c2;
        let c7 = c5 * c2;
        let c9 = c7 * c2;
        let c11 = c9 * c2;
        libm::copysign(
            (std::f64::consts::PI * 0.25)
                + (0.99997726 * c - 0.33262347 * c3 + 0.19354346 * c5 - 0.11643287 * c7 + 0.05265332 * c9
                    - 0.0117212 * c11),
            i,
        ) as f32
    }

    /// Close approximation of the frequently-used trigonometric method atan2 (note the (x, y) parameter order).
    pub fn atan2(mut x: f32, y: f32) -> f32 {
        let mut n = y / x;
        if n.is_nan() {
            n = if y == x { 1.0 } else { -1.0 }; // if both y and x are infinite, n would be NaN
        } else if (n - n).is_nan() {
            x = 0.0; // if n is infinite, y is infinitely larger than x.
        }
        if x > 0.0 {
            Self::atn(n as f64)
        } else if x < 0.0 {
            if y >= 0.0 { Self::atn(n as f64) + PI } else { Self::atn(n as f64) - PI }
        } else if y > 0.0 {
            x + halfPi
        } else if y < 0.0 {
            x - halfPi
        } else {
            x + y // returns 0 for 0,0 or NaN if either y or x is NaN
        }
    }

    /// `digits(int n)`
    pub fn digits(n: i32) -> i32 {
        if n < 100000 {
            if n < 100 {
                if n < 10 { 1 } else { 2 }
            } else if n < 1000 {
                3
            } else if n < 10000 {
                4
            } else {
                5
            }
        } else if n < 10000000 {
            if n < 1000000 { 6 } else { 7 }
        } else if n < 100000000 {
            8
        } else if n < 1000000000 {
            9
        } else {
            10
        }
    }

    /// `digits(long n)`
    pub fn digits_long(n: i64) -> i32 {
        if n == 0 { 1 } else { (crate::rt::fdlibm::log10(n as f64) + 1.0) as i32 }
    }

    pub fn sqrt(x: f32) -> f32 {
        (x as f64).sqrt() as f32
    }

    pub fn sqr(x: f32) -> f32 {
        x * x
    }

    /// `map(float value, float froma, float toa, float fromb, float tob)`
    pub fn map(value: f32, froma: f32, toa: f32, fromb: f32, tob: f32) -> f32 {
        fromb + (value - froma) * (tob - fromb) / (toa - froma)
    }

    /// `map(float value, float from, float to)`: maps a value from [0, 1] to [from, to].
    pub fn map01(value: f32, from: f32, to: f32) -> f32 {
        Self::map(value, 0.0, 1.0, from, to)
    }

    /// `sign(float f)`: -1 if less than 0, 1 otherwise.
    pub fn sign(f: f32) -> i32 {
        if f < 0.0 { -1 } else { 1 }
    }

    /// `sign(boolean b)`: 1 if true, -1 if false.
    pub fn sign_bool(b: bool) -> i32 {
        if b { 1 } else { -1 }
    }

    /// 1 if true, 0 if false.
    pub fn num(b: bool) -> i32 {
        if b { 1 } else { 0 }
    }

    /// `pow(float a, float b)`
    pub fn pow(a: f32, b: f32) -> f32 {
        crate::rt::fdlibm::pow(a as f64, b as f64) as f32
    }

    /// `pow(int a, int b)`
    pub fn pow_int(a: i32, b: i32) -> i32 {
        libm::ceil(crate::rt::fdlibm::pow(a as f64, b as f64)) as i32
    }

    /// `range(float range)`
    pub fn range(range: f32) -> f32 {
        Self::random_range(-range, range)
    }

    /// `range(int range)`
    pub fn range_int(range: i32) -> i32 {
        Self::random_int_range(-range, range)
    }

    /// `range(float min, float max)`
    pub fn range_min_max(min: f32, max: f32) -> f32 {
        if Self::chance(0.5) { Self::random_range(min, max) } else { -Self::random_range(min, max) }
    }

    /// `chanceDelta(double d)`: uses `Time.delta`.
    pub fn chance_delta(d: f64) -> bool {
        (Self::rand().next_float() as f64) < d * Time::get().delta as f64
    }

    pub fn chance(d: f64) -> bool {
        d >= 1.0 || (Self::rand().next_float() as f64) < d
    }

    /// `random(int range)`: random number between 0 and range, inclusive.
    pub fn random_int(range: i32) -> i32 {
        Self::rand().next_int_n(range.wrapping_add(1))
    }

    /// `random(int start, int end)`: inclusive.
    pub fn random_int_range(start: i32, end: i32) -> i32 {
        start.wrapping_add(Self::rand().next_int_n(end.wrapping_sub(start).wrapping_add(1)))
    }

    /// `random(long range)`
    pub fn random_long(range: i64) -> i64 {
        (Self::rand().next_double() * range as f64) as i64
    }

    /// `random(long start, long end)`
    pub fn random_long_range(start: i64, end: i64) -> i64 {
        start.wrapping_add((Self::rand().next_double() * end.wrapping_sub(start) as f64) as i64)
    }

    pub fn random_boolean() -> bool {
        Self::rand().next_boolean()
    }

    /// `randomBoolean(float chance)`
    pub fn random_boolean_chance(chance: f32) -> bool {
        Self::random() < chance
    }

    /// Random number in [0, 1).
    pub fn random() -> f32 {
        Self::rand().next_float()
    }

    /// `random(float range)`: [0, range).
    pub fn random_f(range: f32) -> f32 {
        Self::rand().next_float() * range
    }

    /// `random(float start, float end)`
    pub fn random_range(start: f32, end: f32) -> f32 {
        start + Self::rand().next_float() * (end - start)
    }

    /// -1 or 1 with equal probability.
    pub fn random_sign() -> i32 {
        1 | (Self::rand().next_int() >> 31)
    }

    /// `randomSeed(long seed, int min, int max)`
    pub fn random_seed_int(seed: i64, min: i32, max: i32) -> i32 {
        let r = Self::seedr();
        r.set_seed(seed);
        if Self::is_power_of_two(max) {
            r.next_int();
        }
        r.next_int_n(max - min + 1) + min
    }

    /// `randomSeed(long seed, float min, float max)`
    pub fn random_seed_range(seed: i64, min: f32, max: f32) -> f32 {
        let r = Self::seedr();
        r.set_seed(seed);
        min + r.next_float() * (max - min)
    }

    /// `randomSeed(long seed)`
    pub fn random_seed(seed: i64) -> f32 {
        let r = Self::seedr();
        r.set_seed(seed.wrapping_mul(99999));
        r.next_float()
    }

    /// `randomSeed(long seed, float max)`
    pub fn random_seed_max(seed: i64, max: f32) -> f32 {
        let r = Self::seedr();
        r.set_seed(seed.wrapping_mul(99999));
        r.next_float() * max
    }

    /// `randomSeedRange(long seed, float range)`
    pub fn random_seed_range_sym(seed: i64, range: f32) -> f32 {
        let r = Self::seedr();
        r.set_seed(seed.wrapping_mul(99999));
        range * (r.next_float() - 0.5) * 2.0
    }

    /// Triangular distribution in (-1, 1), mode 0.
    pub fn random_triangular() -> f32 {
        let r = Self::rand();
        r.next_float() - r.next_float()
    }

    /// `randomTriangular(float max)`
    pub fn random_triangular_max(max: f32) -> f32 {
        let r = Self::rand();
        (r.next_float() - r.next_float()) * max
    }

    /// `randomTriangular(float min, float max)`
    pub fn random_triangular_min_max(min: f32, max: f32) -> f32 {
        Self::random_triangular_mode(min, max, (min + max) * 0.5)
    }

    /// `randomTriangular(float min, float max, float mode)`
    pub fn random_triangular_mode(min: f32, max: f32, mode: f32) -> f32 {
        let u = Self::rand().next_float();
        let d = max - min;
        if u <= (mode - min) / d {
            return min + ((u * d * (mode - min)) as f64).sqrt() as f32;
        }
        max - (((1.0 - u) * d * (max - mode)) as f64).sqrt() as f32
    }

    /// Returns the next power of two. Returns the specified value if it is already a power of two.
    pub fn next_power_of_two(value: i32) -> i32 {
        if value == 0 {
            return 1;
        }
        let mut value = value.wrapping_sub(1);
        value |= value >> 1;
        value |= value >> 2;
        value |= value >> 4;
        value |= value >> 8;
        value |= value >> 16;
        value.wrapping_add(1)
    }

    pub fn is_power_of_two(value: i32) -> bool {
        value != 0 && (value & value.wrapping_sub(1)) == 0
    }

    /// `clamp(int value, int min, int max)`
    pub fn clamp_int(value: i32, min: i32, max: i32) -> i32 {
        std::cmp::max(std::cmp::min(value, max), min)
    }

    /// `clamp(long value, long min, long max)`
    pub fn clamp_long(value: i64, min: i64, max: i64) -> i64 {
        std::cmp::max(std::cmp::min(value, max), min)
    }

    /// `clamp(float value, float min, float max)` (Java `Math.max/min` NaN semantics).
    pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
        java_fmax(java_fmin(value, max), min)
    }

    /// `clamp(float value)`: clamps to [0, 1].
    pub fn clamp01(value: f32) -> f32 {
        java_fmax(java_fmin(value, 1.0), 0.0)
    }

    /// `clamp(double value, double min, double max)`
    pub fn clamp_double(value: f64, min: f64, max: f64) -> f64 {
        java_dmax(java_dmin(value, max), min)
    }

    /// Returns `max(val, 0)`.
    pub fn max_zero(val: f32) -> f32 {
        java_fmax(val, 0.0)
    }

    /// Approaches a value at linear speed.
    pub fn approach(from: f32, to: f32, speed: f32) -> f32 {
        from + Self::clamp(to - from, -speed, speed)
    }

    /// Approaches a value at linear speed. Multiplied by the delta.
    pub fn approach_delta(from: f32, to: f32, speed: f32) -> f32 {
        Self::approach(from, to, Time::get().delta * speed)
    }

    /// Linearly interpolates between fromValue to toValue on progress position.
    pub fn lerp(from_value: f32, to_value: f32, progress: f32) -> f32 {
        from_value + (to_value - from_value) * progress
    }

    /// Linearly interpolates between fromValue to toValue on progress position. Multiplied by the delta.
    pub fn lerp_delta(from_value: f32, to_value: f32, progress: f32) -> f32 {
        Self::lerp(from_value, to_value, Self::clamp01(progress * Time::get().delta))
    }

    /// Linearly interpolates between two angles in radians.
    pub fn slerp_rad(from_radians: f32, to_radians: f32, progress: f32) -> f32 {
        let delta = ((to_radians - from_radians + PI2 + PI) % PI2) - PI;
        (from_radians + delta * progress + PI2) % PI2
    }

    /// Linearly interpolates between two angles in degrees.
    pub fn slerp(from_degrees: f32, to_degrees: f32, progress: f32) -> f32 {
        let delta = ((to_degrees - from_degrees + 360.0 + 180.0) % 360.0) - 180.0;
        (from_degrees + delta * progress + 360.0) % 360.0
    }

    /// Linearly interpolates between two angles in degrees. Multiplied by the delta.
    pub fn slerp_delta(from_degrees: f32, to_degrees: f32, progress: f32) -> f32 {
        Self::slerp(from_degrees, to_degrees, Self::clamp01(progress * Time::get().delta))
    }

    /// Returns the largest integer less than or equal to the specified float (for values in [-16384, ...)).
    pub fn floor(value: f32) -> i32 {
        (value as f64 + BIG_ENOUGH_FLOOR) as i32 - BIG_ENOUGH_INT
    }

    /// Returns the largest integer less than or equal to the specified float (positive values only).
    pub fn floor_positive(value: f32) -> i32 {
        value as i32
    }

    /// Returns the smallest integer greater than or equal to the specified float.
    pub fn ceil(value: f32) -> i32 {
        BIG_ENOUGH_INT - (BIG_ENOUGH_FLOOR - value as f64) as i32
    }

    /// Returns the smallest integer greater than or equal to the specified float (positive values only).
    pub fn ceil_positive(value: f32) -> i32 {
        (value as f64 + CEIL) as i32
    }

    /// Returns the closest integer to the specified float.
    pub fn round(value: f32) -> i32 {
        (value as f64 + BIG_ENOUGH_ROUND) as i32 - BIG_ENOUGH_INT
    }

    /// `round(int value, int step)`
    pub fn round_int_step(value: i32, step: i32) -> i32 {
        (value / step) * step
    }

    /// `round(float value, float step)`
    pub fn round_step(value: f32, step: f32) -> f32 {
        ((value / step) as i32) as f32 * step
    }

    /// `round(float value, int step)`
    pub fn round_step_int(value: f32, step: i32) -> i32 {
        ((value / step as f32) as i32).wrapping_mul(step)
    }

    /// Returns the closest integer to the specified float (positive values only).
    pub fn round_positive(value: f32) -> i32 {
        (value + 0.5) as i32
    }

    /// Returns true if the value is zero (using the default tolerance as upper bound).
    pub fn zero(value: f32) -> bool {
        value.abs() <= FLOAT_ROUNDING_ERROR
    }

    /// `zero(double value)`
    pub fn zero_double(value: f64) -> bool {
        value.abs() <= FLOAT_ROUNDING_ERROR as f64
    }

    /// `zero(float value, float tolerance)`
    pub fn zero_tol(value: f32, tolerance: f32) -> bool {
        value.abs() <= tolerance
    }

    /// Returns true if a is nearly equal to b.
    pub fn equal(a: f32, b: f32) -> bool {
        (a - b).abs() <= FLOAT_ROUNDING_ERROR
    }

    /// `equal(float a, float b, float tolerance)`
    pub fn equal_tol(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    /// The logarithm of value to base a.
    pub fn log(a: f32, value: f32) -> f32 {
        (crate::rt::fdlibm::log(value as f64) / crate::rt::fdlibm::log(a as f64)) as f32
    }

    /// `log2(float value)`
    pub fn log2(value: f32) -> f32 {
        Self::log(2.0, value)
    }

    /// `log2(int value)`
    pub fn log2_int(value: i32) -> i32 {
        if value == 0 { 0 } else { 31 - (value as u32).leading_zeros() as i32 }
    }

    /// `mod(float f, float n)`
    pub fn mod_(f: f32, n: f32) -> f32 {
        ((f % n) + n) % n
    }

    /// `mod(int x, int n)`
    pub fn mod_int(x: i32, n: i32) -> i32 {
        (x.wrapping_rem(n).wrapping_add(n)).wrapping_rem(n)
    }

    /// Samples a list of values at a time in [0, 1], linearly interpolated.
    pub fn sample(values: &[f32], time: f32) -> f32 {
        let time = Self::clamp01(time);
        let len = values.len() as i32;
        let pos = time * (len - 1) as f32;
        let cur = std::cmp::min((time * (len - 1) as f32) as i32, len - 1);
        let next = std::cmp::min(cur + 1, len - 1);
        let m = pos - cur as f32;
        Self::lerp(values[cur as usize], values[next as usize], m)
    }

    /// 0 to 1 to 0 as fin goes from 0 to 0.5 to 1.
    pub fn slope(fin: f32) -> f32 {
        1.0 - (fin - 0.5).abs() * 2.0
    }

    /// `curve(float f, float offset)`
    pub fn curve(f: f32, offset: f32) -> f32 {
        if f < offset { 0.0 } else { (f - offset) / (1.0 - offset) }
    }

    /// `curve(float f, float from, float to)`
    pub fn curve_range(f: f32, from: f32, to: f32) -> f32 {
        if f < from {
            0.0
        } else if f > to {
            1.0
        } else {
            (f - from) / (to - from)
        }
    }

    /// `curveMargin(float f, float margin)`
    pub fn curve_margin(f: f32, margin: f32) -> f32 {
        Self::curve_margin2(f, margin, margin)
    }

    /// `curveMargin(float f, float marginLeft, float marginRight)`
    pub fn curve_margin2(f: f32, margin_left: f32, margin_right: f32) -> f32 {
        if f < margin_left {
            return f / margin_left * 0.5;
        }
        if f > 1.0 - margin_right {
            return (f - 1.0 + margin_right) / margin_right * 0.5 + 0.5;
        }
        0.5
    }

    pub fn len(x: f32, y: f32) -> f32 {
        ((x * x + y * y) as f64).sqrt() as f32
    }

    pub fn len2(x: f32, y: f32) -> f32 {
        x * x + y * y
    }

    pub fn dot(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        x1 * x2 + y1 * y2
    }

    /// `dst(float x1, float y1)`
    pub fn dst_origin(x1: f32, y1: f32) -> f32 {
        ((x1 * x1 + y1 * y1) as f64).sqrt() as f32
    }

    /// `dst2(float x1, float y1)`
    pub fn dst2_origin(x1: f32, y1: f32) -> f32 {
        x1 * x1 + y1 * y1
    }

    /// `dst(float x1, float y1, float x2, float y2)`
    pub fn dst(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        let xd = x2 - x1;
        let yd = y2 - y1;
        ((xd * xd + yd * yd) as f64).sqrt() as f32
    }

    /// `dst2(float x1, float y1, float x2, float y2)`
    pub fn dst2(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        let xd = x2 - x1;
        let yd = y2 - y1;
        xd * xd + yd * yd
    }

    /// Manhattan distance.
    pub fn dstm(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
        (x1 - x2).abs() + (y1 - y2).abs()
    }

    /// `arrive(Position pos, Position target, Vec2 curVel, float radius, float tolerance, float speed, float smoothTime)`
    pub fn arrive_pos(
        pos: &dyn Position,
        target: &dyn Position,
        cur_vel: &Vec2,
        radius: f32,
        tolerance: f32,
        speed: f32,
        smooth_time: f32,
    ) -> Vec2 {
        Self::arrive(pos.get_x(), pos.get_y(), target.get_x(), target.get_y(), cur_vel, radius, tolerance, speed, smooth_time)
    }

    /// `arrive(float x, float y, float destX, float destY, Vec2 curVel, float radius, float tolerance, float speed, float accel)`.
    /// Java returns one of its static temporary vectors; the value is returned here.
    pub fn arrive(
        x: f32,
        y: f32,
        dest_x: f32,
        dest_y: f32,
        cur_vel: &Vec2,
        radius: f32,
        tolerance: f32,
        speed: f32,
        accel: f32,
    ) -> Vec2 {
        let mut to_target = Vec2::new(dest_x, dest_y);
        to_target.sub_xy(x, y);
        let distance = to_target.len();
        if distance <= tolerance {
            return Vec2::ZERO;
        }
        let mut target_speed = speed;
        if distance <= radius {
            target_speed *= distance / radius;
        }
        to_target.sub_xy(cur_vel.x / accel, cur_vel.y / accel).limit(target_speed);
        to_target
    }

    /// `within(float x1, float y1, float x2, float y2, float dst)`
    pub fn within(x1: f32, y1: f32, x2: f32, y2: f32, dst: f32) -> bool {
        Self::dst2(x1, y1, x2, y2) < dst * dst
    }

    /// `within(float x1, float y1, float dst)`
    pub fn within_origin(x1: f32, y1: f32, dst: f32) -> bool {
        (x1 * x1 + y1 * y1) < dst * dst
    }
}

/// `Math.max(float, float)`: NaN if either is NaN; +0.0 > -0.0.
#[inline]
pub fn java_fmax(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        return f32::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() && b.is_sign_negative() { -0.0 } else { 0.0 };
    }
    if a >= b { a } else { b }
}

/// `Math.min(float, float)`: NaN if either is NaN; -0.0 < +0.0.
#[inline]
pub fn java_fmin(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        return f32::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() || b.is_sign_negative() { -0.0 } else { 0.0 };
    }
    if a <= b { a } else { b }
}

/// `Math.max(double, double)`
#[inline]
pub fn java_dmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() && b.is_sign_negative() { -0.0 } else { 0.0 };
    }
    if a >= b { a } else { b }
}

/// `Math.min(double, double)`
#[inline]
pub fn java_dmin(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() || b.is_sign_negative() { -0.0 } else { 0.0 };
    }
    if a <= b { a } else { b }
}
