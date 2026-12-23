//! Helpers reproducing Java language/library semantics exactly.
//! Integer ops must use these (or `wrapping_*`) so overflow behaves like Java.

/// Java `x >>> n` on int.
#[inline]
pub const fn ushr(x: i32, n: i32) -> i32 {
    ((x as u32) >> (n & 31)) as i32
}
/// Java `x >>> n` on long.
#[inline]
pub const fn lushr(x: i64, n: i32) -> i64 {
    ((x as u64) >> (n & 63)) as i64
}
/// Java `x << n` on int (shift count masked, wrapping).
#[inline]
pub const fn shl(x: i32, n: i32) -> i32 {
    x.wrapping_shl((n & 31) as u32)
}
/// Java `x >> n` on int.
#[inline]
pub const fn shr(x: i32, n: i32) -> i32 {
    x.wrapping_shr((n & 31) as u32)
}
#[inline]
pub const fn lshl(x: i64, n: i32) -> i64 {
    x.wrapping_shl((n & 63) as u32)
}
#[inline]
pub const fn lshr(x: i64, n: i32) -> i64 {
    x.wrapping_shr((n & 63) as u32)
}

/// Java int division (truncating, `MIN / -1 == MIN`). Panics on zero like ArithmeticException.
#[inline]
pub fn idiv(a: i32, b: i32) -> i32 {
    a.wrapping_div(b)
}
/// Java int remainder (sign of dividend).
#[inline]
pub fn irem(a: i32, b: i32) -> i32 {
    a.wrapping_rem(b)
}
#[inline]
pub fn ldiv(a: i64, b: i64) -> i64 {
    a.wrapping_div(b)
}
#[inline]
pub fn lrem(a: i64, b: i64) -> i64 {
    a.wrapping_rem(b)
}

/// Java `(int)f`: NaN -> 0, saturating. Same as Rust `as`, kept for documentation.
#[inline]
pub fn f2i(f: f32) -> i32 {
    f as i32
}
#[inline]
pub fn d2i(d: f64) -> i32 {
    d as i32
}
#[inline]
pub fn f2l(f: f32) -> i64 {
    f as i64
}
#[inline]
pub fn d2l(d: f64) -> i64 {
    d as i64
}

/// `Math.round(float)`: round half up, exact for every float (JDK 8+ bit-level algorithm).
pub fn math_round_f(a: f32) -> i32 {
    let int_bits = a.to_bits() as i32;
    let biased_exp = (int_bits & 0x7F80_0000) >> 23;
    let shift = (22 + 127) - biased_exp;
    if (shift & -32) == 0 {
        let mut r = (int_bits & 0x007F_FFFF) | 0x0080_0000;
        if int_bits < 0 {
            r = -r;
        }
        ((r >> shift) + 1) >> 1
    } else {
        a as i32
    }
}

/// `Math.round(double)`
pub fn math_round_d(a: f64) -> i64 {
    let long_bits = a.to_bits() as i64;
    let biased_exp = (long_bits & 0x7FF0_0000_0000_0000) >> 52;
    let shift = (51 + 1023) - biased_exp;
    if (shift & -64) == 0 {
        let mut r = (long_bits & 0x000F_FFFF_FFFF_FFFF) | 0x0010_0000_0000_0000;
        if long_bits < 0 {
            r = -r;
        }
        ((r >> shift) + 1) >> 1
    } else {
        a as i64
    }
}

/// Java float `%` (fmod semantics, same as Rust `%` on floats).
#[inline]
pub fn frem(a: f32, b: f32) -> f32 {
    a % b
}

/// `Float.floatToIntBits` (canonical NaN).
#[inline]
pub fn float_to_int_bits(f: f32) -> i32 {
    if f.is_nan() { 0x7fc00000 } else { f.to_bits() as i32 }
}
/// `Float.floatToRawIntBits`.
#[inline]
pub fn float_to_raw_int_bits(f: f32) -> i32 {
    f.to_bits() as i32
}
#[inline]
pub fn int_bits_to_float(i: i32) -> f32 {
    f32::from_bits(i as u32)
}
/// `Double.doubleToLongBits` (canonical NaN).
#[inline]
pub fn double_to_long_bits(d: f64) -> i64 {
    if d.is_nan() { 0x7ff8000000000000 } else { d.to_bits() as i64 }
}
#[inline]
pub fn double_to_raw_long_bits(d: f64) -> i64 {
    d.to_bits() as i64
}

/// `Double.longBitsToDouble`
pub fn long_bits_to_double(l: i64) -> f64 {
    f64::from_bits(l as u64)
}

/// `String.split` with a single character: the empty strings at the end are removed.
pub fn split_char(s: &str, separator: char) -> Vec<&str> {
    if s.is_empty() {
        return vec![""];
    }
    let mut parts: Vec<&str> = s.split(separator).collect();
    while parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts
}

/// `String.hashCode()` (UTF-16 based).
pub fn string_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for c in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(c as i32);
    }
    h
}
/// `String.compareTo(String)`: lexicographic on UTF-16 code units; the difference of the first differing units, else
/// of the lengths.
pub fn string_compare_to(a: &str, b: &str) -> i32 {
    let mut ia = a.encode_utf16();
    let mut ib = b.encode_utf16();
    let (mut la, mut lb) = (0i32, 0i32);
    loop {
        match (ia.next(), ib.next()) {
            (Some(x), Some(y)) => {
                if x != y {
                    return x as i32 - y as i32;
                }
                la += 1;
                lb += 1;
            }
            (Some(_), None) => return (la + 1 + ia.count() as i32) - lb,
            (None, Some(_)) => return la - (lb + 1 + ib.count() as i32),
            (None, None) => return la - lb,
        }
    }
}

/// `Integer.hashCode`
#[inline]
pub fn int_hash(i: i32) -> i32 {
    i
}
/// `Long.hashCode`
#[inline]
pub fn long_hash(l: i64) -> i32 {
    (l ^ lushr(l, 32)) as i32
}
/// `Float.hashCode`
#[inline]
pub fn float_hash(f: f32) -> i32 {
    float_to_int_bits(f)
}
/// `Boolean.hashCode`
#[inline]
pub fn bool_hash(b: bool) -> i32 {
    if b { 1231 } else { 1237 }
}

/// `Integer.numberOfLeadingZeros`
#[inline]
pub fn nlz(i: i32) -> i32 {
    (i as u32).leading_zeros() as i32
}
/// `Integer.numberOfTrailingZeros`
#[inline]
pub fn ntz(i: i32) -> i32 {
    (i as u32).trailing_zeros() as i32
}
#[inline]
pub fn lntz(l: i64) -> i32 {
    (l as u64).trailing_zeros() as i32
}
#[inline]
pub fn lnlz(l: i64) -> i32 {
    (l as u64).leading_zeros() as i32
}
/// `Integer.bitCount`
#[inline]
pub fn bit_count(i: i32) -> i32 {
    (i as u32).count_ones() as i32
}
/// `Integer.highestOneBit`
#[inline]
pub fn highest_one_bit(i: i32) -> i32 {
    if i == 0 { 0 } else { ((1u32 << 31) >> (i as u32).leading_zeros()) as i32 }
}
/// `Integer.rotateLeft`
#[inline]
pub fn rotl(i: i32, d: i32) -> i32 {
    (i as u32).rotate_left((d & 31) as u32) as i32
}

/// Encodes a string to Java's modified UTF-8 (as used by `DataOutputStream.writeUTF`).
pub fn to_modified_utf8(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.encode_utf16() {
        match c {
            0x0001..=0x007f => out.push(c as u8),
            0x0000 | 0x0080..=0x07ff => {
                out.push((0xc0 | ((c >> 6) & 0x1f)) as u8);
                out.push((0x80 | (c & 0x3f)) as u8);
            }
            _ => {
                out.push((0xe0 | ((c >> 12) & 0x0f)) as u8);
                out.push((0x80 | ((c >> 6) & 0x3f)) as u8);
                out.push((0x80 | (c & 0x3f)) as u8);
            }
        }
    }
    out
}

/// Decodes Java modified UTF-8. Invalid input returns `Err` (UTFDataFormatException).
pub fn from_modified_utf8(b: &[u8]) -> Result<String, String> {
    let mut units: Vec<u16> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as u16;
        match c >> 4 {
            0..=7 => {
                units.push(c);
                i += 1;
            }
            12 | 13 => {
                if i + 1 >= b.len() || b[i + 1] & 0xc0 != 0x80 {
                    return Err(format!("malformed input around byte {i}"));
                }
                units.push(((c & 0x1f) << 6) | (b[i + 1] as u16 & 0x3f));
                i += 2;
            }
            14 => {
                if i + 2 >= b.len() || b[i + 1] & 0xc0 != 0x80 || b[i + 2] & 0xc0 != 0x80 {
                    return Err(format!("malformed input around byte {i}"));
                }
                units.push(((c & 0x0f) << 12) | ((b[i + 1] as u16 & 0x3f) << 6) | (b[i + 2] as u16 & 0x3f));
                i += 3;
            }
            _ => return Err(format!("malformed input around byte {i}")),
        }
    }
    Ok(String::from_utf16_lossy(&units))
}

/// Java `String.length()` (UTF-16 code units).
#[inline]
pub fn str_len(s: &str) -> i32 {
    s.encode_utf16().count() as i32
}

/// `Seq.removeAll(Boolf)` for the `Vec` of an unordered `Seq` (`new Seq<>(false)`): the last element takes the place of a removed one.
pub fn remove_all_unordered<T>(list: &mut Vec<T>, mut remove: impl FnMut(&T) -> bool) {
    let mut i = 0;
    while i < list.len() {
        if remove(&list[i]) {
            list.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

/// `System.nanoTime()` equivalent (monotonic).
pub fn nano_time() -> i64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as i64
}

/// `System.currentTimeMillis()`
pub fn current_time_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn java_semantics() {
        assert_eq!(ushr(-1, 28), 15);
        assert_eq!(shl(1, 33), 2);
        assert_eq!(idiv(i32::MIN, -1), i32::MIN);
        assert_eq!(irem(-7, 3), -1);
        assert_eq!(string_hash("hello"), 99162322);
        assert_eq!(string_hash(""), 0);
        assert_eq!(f2i(f32::NAN), 0);
        assert_eq!(f2i(1e20), i32::MAX);
        assert_eq!(long_hash(1i64 << 32), 1);
        assert_eq!(highest_one_bit(100), 64);
        let s = "a\0é€😀";
        let enc = to_modified_utf8(s);
        assert_eq!(&enc[..3], &[b'a', 0xc0, 0x80]);
        assert_eq!(enc.len(), 1 + 2 + 2 + 3 + 6);
        assert_eq!(from_modified_utf8(&enc).unwrap(), s);
    }
}

/// Java `hashCode()` contract, needed by hash-based collections that must iterate in Java order.
pub trait JavaHash {
    fn java_hash(&self) -> i32;
}
impl JavaHash for i32 {
    fn java_hash(&self) -> i32 { *self }
}
impl JavaHash for i64 {
    fn java_hash(&self) -> i32 { long_hash(*self) }
}
impl JavaHash for i16 {
    fn java_hash(&self) -> i32 { *self as i32 }
}
impl JavaHash for i8 {
    fn java_hash(&self) -> i32 { *self as i32 }
}
impl JavaHash for u16 {
    fn java_hash(&self) -> i32 { *self as i32 }
}
impl JavaHash for f32 {
    fn java_hash(&self) -> i32 { float_hash(*self) }
}
impl JavaHash for f64 {
    fn java_hash(&self) -> i32 { long_hash(double_to_long_bits(*self)) }
}
impl JavaHash for bool {
    fn java_hash(&self) -> i32 { bool_hash(*self) }
}
impl JavaHash for str {
    fn java_hash(&self) -> i32 { string_hash(self) }
}
impl JavaHash for String {
    fn java_hash(&self) -> i32 { string_hash(self) }
}
impl<T: JavaHash + ?Sized> JavaHash for &T {
    fn java_hash(&self) -> i32 { (**self).java_hash() }
}
impl<T: JavaHash + ?Sized> JavaHash for Box<T> {
    fn java_hash(&self) -> i32 { (**self).java_hash() }
}
impl<T: JavaHash + ?Sized> JavaHash for std::rc::Rc<T> {
    fn java_hash(&self) -> i32 { (**self).java_hash() }
}
impl<T: JavaHash> JavaHash for Option<T> {
    /// `Objects.hashCode(null) == 0`
    fn java_hash(&self) -> i32 { self.as_ref().map_or(0, |v| v.java_hash()) }
}

/// `java.util.Comparator<T>`: negative, zero or positive.
pub type Comparator<T> = std::rc::Rc<dyn Fn(&T, &T) -> i32>;

/// `Float.compare` (total order: -0.0 < 0.0, NaN above everything).
pub fn float_compare(a: f32, b: f32) -> i32 {
    if a < b { return -1; }
    if a > b { return 1; }
    let ab = float_to_int_bits(a);
    let bb = float_to_int_bits(b);
    if ab == bb { 0 } else if ab < bb { -1 } else { 1 }
}
/// `Double.compare`
pub fn double_compare(a: f64, b: f64) -> i32 {
    if a < b { return -1; }
    if a > b { return 1; }
    let ab = double_to_long_bits(a);
    let bb = double_to_long_bits(b);
    if ab == bb { 0 } else if ab < bb { -1 } else { 1 }
}
/// `Integer.compare` / `Long.compare` / `Boolean.compare`
pub fn int_compare<T: Ord>(a: T, b: T) -> i32 {
    match a.cmp(&b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}
/// Converts a Java comparator result to an `Ordering`.
#[inline]
pub fn ord(c: i32) -> std::cmp::Ordering {
    c.cmp(&0)
}

/// Java arithmetic on primitives: int-like types wrap, floats are IEEE.
pub trait JavaNum: Copy {
    fn jadd(self, o: Self) -> Self;
    fn jsub(self, o: Self) -> Self;
    fn jmul(self, o: Self) -> Self;
}
macro_rules! java_num_int {
    ($($t:ty),*) => {$(
        impl JavaNum for $t {
            #[inline] fn jadd(self, o: Self) -> Self { self.wrapping_add(o) }
            #[inline] fn jsub(self, o: Self) -> Self { self.wrapping_sub(o) }
            #[inline] fn jmul(self, o: Self) -> Self { self.wrapping_mul(o) }
        }
    )*};
}
java_num_int!(i8, i16, i32, i64, u16);
macro_rules! java_num_float {
    ($($t:ty),*) => {$(
        impl JavaNum for $t {
            #[inline] fn jadd(self, o: Self) -> Self { self + o }
            #[inline] fn jsub(self, o: Self) -> Self { self - o }
            #[inline] fn jmul(self, o: Self) -> Self { self * o }
        }
    )*};
}
java_num_float!(f32, f64);

/// Java `String.valueOf(x)` formatting.
pub trait JavaToString {
    fn java_to_string(&self) -> String;
}
macro_rules! java_to_string_display {
    ($($t:ty),*) => {$(
        impl JavaToString for $t {
            fn java_to_string(&self) -> String { self.to_string() }
        }
    )*};
}
java_to_string_display!(i8, i16, i32, i64, bool, String, str);
impl JavaToString for u16 {
    /// `char`
    fn java_to_string(&self) -> String {
        String::from_utf16_lossy(&[*self])
    }
}
impl JavaToString for f32 {
    fn java_to_string(&self) -> String {
        float_to_string(*self)
    }
}
impl JavaToString for f64 {
    fn java_to_string(&self) -> String {
        double_to_string(*self)
    }
}

fn java_fp_format(sci: String, negative: bool) -> String {
    // sci is Rust's shortest `{:e}` form of the absolute value, e.g. "1.2345e3", "1e-5"
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let digits = match digits.trim_end_matches('0') {
        "" => "0".to_string(),
        t => t.to_string(),
    };
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    if (-3..7).contains(&exp) {
        // plain notation: at least one digit after the point
        if exp >= 0 {
            let int_len = (exp + 1) as usize;
            if digits.len() <= int_len {
                out.push_str(&digits);
                out.extend(std::iter::repeat_n('0', int_len - digits.len()));
                out.push_str(".0");
            } else {
                out.push_str(&digits[..int_len]);
                out.push('.');
                out.push_str(&digits[int_len..]);
            }
        } else {
            out.push_str("0.");
            out.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
            out.push_str(&digits);
        }
    } else {
        out.push_str(&digits[..1]);
        out.push('.');
        if digits.len() > 1 {
            out.push_str(&digits[1..]);
        } else {
            out.push('0');
        }
        out.push('E');
        out.push_str(&exp.to_string());
    }
    out
}

/// `Float.toString(f)` (shortest round-trip digits, Java layout: "1.0", "1.0E10", "1.0E-5").
pub fn float_to_string(f: f32) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if f == 0.0 {
        return if f.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let a = f.abs();
    let rt = |t: &str| t.parse::<f32>().ok() == Some(a);
    let shortest = java_tie_even(format!("{a:e}"), &format!("{:.160e}", a as f64), rt);
    java_fp_format(java_shortest(shortest, format!("{a:.1e}"), rt), f < 0.0)
}

/// JDK rule for two shortest decimals equally close to the exact value: the one whose last digit is even
/// (`54.8828125f` is `54.882812`; Rust's formatter rounds the tie up). `exact` is the value's exact decimal
/// expansion in the same `{:e}` notation.
fn java_tie_even(shortest: String, exact: &str, round_trips: impl Fn(&str) -> bool) -> String {
    let (m, e) = shortest.split_once('e').unwrap();
    let digits: String = m.chars().filter(|c| *c != '.').collect();
    let n = digits.len();
    let (xm, xe) = exact.split_once('e').unwrap();
    if xe != e {
        return shortest;
    }
    let xd: Vec<u8> = xm.bytes().filter(|c| *c != b'.').collect();
    if xd.len() <= n || xd[n] != b'5' || xd[n + 1..].iter().any(|c| *c != b'0') {
        return shortest;
    }
    // tie between the truncation and the truncation + 1 unit
    let mut lower: Vec<u8> = xd[..n].to_vec();
    let mut exp: i32 = e.parse().unwrap();
    let pick = if (lower[n - 1] - b'0').is_multiple_of(2) {
        lower
    } else {
        let mut i = n;
        loop {
            if i == 0 {
                lower.insert(0, b'1');
                lower.pop();
                exp += 1;
                break;
            }
            i -= 1;
            if lower[i] == b'9' {
                lower[i] = b'0';
            } else {
                lower[i] += 1;
                break;
            }
        }
        lower
    };
    let mut cand = String::new();
    cand.push(pick[0] as char);
    if pick.len() > 1 {
        cand.push('.');
        cand.extend(pick[1..].iter().map(|c| *c as char));
    }
    let cand = format!("{cand}e{exp}");
    if round_trips(&cand) { cand } else { shortest }
}

/// JDK 19+ `toString` rule: when the shortest decimal has only one digit, Java picks instead the
/// 2-digit decimal closest to the exact value among those that still round to it (`1.4E-45`, not `1E-45`).
fn java_shortest(shortest: String, two_digits: String, round_trips: impl Fn(&str) -> bool) -> String {
    let mantissa = shortest.split('e').next().unwrap_or("");
    if !mantissa.contains('.') && round_trips(&two_digits) {
        two_digits
    } else {
        shortest
    }
}

/// `Double.toString(d)`
pub fn double_to_string(d: f64) -> String {
    if d.is_nan() {
        return "NaN".into();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if d == 0.0 {
        return if d.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let a = d.abs();
    let rt = |t: &str| t.parse::<f64>().ok() == Some(a);
    let shortest = java_tie_even(format!("{a:e}"), &format!("{a:.800e}"), rt);
    java_fp_format(java_shortest(shortest, format!("{a:.1e}"), rt), d < 0.0)
}

#[cfg(test)]
mod fmt_tests {
    use super::*;
    #[test]
    fn float_strings() {
        assert_eq!(float_to_string(1.0), "1.0");
        assert_eq!(float_to_string(-2.5), "-2.5");
        assert_eq!(float_to_string(0.001), "0.001");
        assert_eq!(float_to_string(0.0001), "1.0E-4");
        assert_eq!(float_to_string(1234567.0), "1234567.0");
        assert_eq!(float_to_string(12345678.0), "1.2345678E7");
        assert_eq!(float_to_string(0.1), "0.1");
        assert_eq!(float_to_string(100.0), "100.0");
        assert_eq!(double_to_string(1e21), "1.0E21");
        assert_eq!(float_to_string(f32::from_bits(1)), "1.4E-45");
        assert_eq!(double_to_string(f64::from_bits(1)), "4.9E-324");
        assert_eq!(float_to_string(2e-3), "0.002");
        assert_eq!(double_to_string(0.30000000000000004), "0.30000000000000004");
        assert_eq!(float_to_string(54.8828125), "54.882812");
    }
}

/// `Float.parseFloat`: trims ASCII whitespace/control chars, accepts an `f`/`F`/`d`/`D` suffix,
/// "NaN", "Infinity" with optional sign, and hex floats are rejected (rare in Arc data).
pub fn parse_float(s: &str) -> Result<f32, String> {
    let t = s.trim_matches(|c: char| c <= ' ');
    let core = t.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(t);
    match core {
        "NaN" | "+NaN" | "-NaN" => return Ok(f32::NAN),
        "Infinity" | "+Infinity" => return Ok(f32::INFINITY),
        "-Infinity" => return Ok(f32::NEG_INFINITY),
        _ => {}
    }
    if t.is_empty() {
        return Err("NumberFormatException: empty String".into());
    }
    // (the error message shows the untrimmed input)
    if core.is_empty() || core.contains(|c: char| c.is_ascii_alphabetic() && c != 'e' && c != 'E') {
        return Err(format!("NumberFormatException: For input string: \"{s}\""));
    }
    // Java parses to the nearest float directly (not via double); Rust's f32 parser does the same.
    core.parse::<f32>().map_err(|_| format!("NumberFormatException: For input string: \"{s}\""))
}

/// `Double.parseDouble`
pub fn parse_double(s: &str) -> Result<f64, String> {
    let t = s.trim_matches(|c: char| c <= ' ');
    let core = t.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(t);
    match core {
        "NaN" | "+NaN" | "-NaN" => return Ok(f64::NAN),
        "Infinity" | "+Infinity" => return Ok(f64::INFINITY),
        "-Infinity" => return Ok(f64::NEG_INFINITY),
        _ => {}
    }
    if t.is_empty() {
        return Err("NumberFormatException: empty String".into());
    }
    // (the error message shows the untrimmed input)
    if core.is_empty() || core.contains(|c: char| c.is_ascii_alphabetic() && c != 'e' && c != 'E') {
        return Err(format!("NumberFormatException: For input string: \"{s}\""));
    }
    core.parse::<f64>().map_err(|_| format!("NumberFormatException: For input string: \"{s}\""))
}

/// `Integer.parseInt(s, radix)`
pub fn parse_int(s: &str, radix: u32) -> Result<i32, String> {
    i32::from_str_radix(s, radix).map_err(|_| format!("NumberFormatException: For input string: \"{s}\""))
}

/// `Long.parseLong(s, radix)`
pub fn parse_long(s: &str, radix: u32) -> Result<i64, String> {
    i64::from_str_radix(s, radix).map_err(|_| format!("NumberFormatException: For input string: \"{s}\""))
}

/// `Byte.parseByte(s)`
pub fn parse_byte(s: &str) -> Result<i8, String> {
    let i = parse_int(s, 10)?;
    if !(-128..=127).contains(&i) {
        return Err(format!("NumberFormatException: Value out of range. Value:\"{s}\" Radix:10"));
    }
    Ok(i as i8)
}

/// `Short.parseShort(s)`
pub fn parse_short(s: &str) -> Result<i16, String> {
    let i = parse_int(s, 10)?;
    if !(-32768..=32767).contains(&i) {
        return Err(format!("NumberFormatException: Value out of range. Value:\"{s}\" Radix:10"));
    }
    Ok(i as i16)
}

/// `String.equalsIgnoreCase`: UTF-16 unit by unit, upper-case then lower-case comparison.
pub fn equals_ignore_case(a: &str, b: &str) -> bool {
    let (a, b) = (utf16(a), utf16(b));
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(&x, &y)| {
            if x == y {
                return true;
            }
            let (ux, uy) = (char_to_upper(x), char_to_upper(y));
            ux == uy || char_to_lower(ux) == char_to_lower(uy)
        })
}

/// A Java `enum`: Rust enums that stand for one implement this to expose `ordinal()`
/// (and `values()` order through `ALL`).
pub trait JavaEnum: Copy + PartialEq + 'static {
    /// All constants in declaration order (`values()`).
    const ALL: &'static [Self];

    /// `ordinal()`
    fn ordinal(self) -> i32 {
        Self::ALL.iter().position(|v| *v == self).unwrap() as i32
    }

    /// `name()`
    fn java_name(self) -> &'static str;
}

/// Zero code points of the BMP Unicode decimal digit (Nd) ranges, each followed by 9 more digits.
const ND_ZEROS: &[u16] = &[
    0x0030, 0x0660, 0x06F0, 0x07C0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6, 0x0D66, 0x0DE6,
    0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x1090, 0x17E0, 0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90, 0x1B50, 0x1BB0, 0x1C40,
    0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10,
];

/// Value of a Unicode decimal digit (`Character.getNumericValue` restricted to Nd), or -1.
fn nd_value(c: u16) -> i32 {
    for &z in ND_ZEROS {
        if c >= z && c < z + 10 {
            return (c - z) as i32;
        }
    }
    -1
}

/// `Character.isDigit(char)`
pub fn char_is_digit(c: u16) -> bool {
    nd_value(c) >= 0
}

/// `Character.isLetterOrDigit(char)`: a letter (Lu, Ll, Lt, Lm, Lo; approximated by `char::is_alphabetic`, which also
/// accepts letter numbers and combining marks with the Alphabetic property) or a decimal digit.
pub fn char_is_letter_or_digit(c: u16) -> bool {
    char_is_digit(c) || char::from_u32(c as u32).is_some_and(|ch| ch.is_alphabetic())
}

/// `Character.digit(char, radix)`: decimal digits of any script, ASCII and fullwidth Latin letters.
pub fn char_digit(c: u16, radix: i32) -> i32 {
    if !(2..=36).contains(&radix) {
        return -1;
    }
    let v = match c {
        0x41..=0x5A => (c - 0x41) as i32 + 10,
        0x61..=0x7A => (c - 0x61) as i32 + 10,
        0xFF21..=0xFF3A => (c - 0xFF21) as i32 + 10,
        0xFF41..=0xFF5A => (c - 0xFF41) as i32 + 10,
        _ => nd_value(c),
    };
    if v >= 0 && v < radix { v } else { -1 }
}

/// `Character.isSpaceChar(char)`: Unicode space, line or paragraph separator (Zs, Zl, Zp).
pub fn char_is_space_char(c: u16) -> bool {
    matches!(c, 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000)
}

/// `Character.isWhitespace(char)`: separators except the non-breaking ones, plus ASCII controls
/// `\t \n \u000B \f \r \u001C-\u001F`.
pub fn char_is_whitespace(c: u16) -> bool {
    (char_is_space_char(c) && !matches!(c, 0x00A0 | 0x2007 | 0x202F)) || matches!(c, 0x09..=0x0D | 0x1C..=0x1F)
}

/// `Character.isUpperCase(char)`
pub fn char_is_upper_case(c: u16) -> bool {
    char::from_u32(c as u32).is_some_and(|ch| ch.is_uppercase())
}

/// `Character.toUpperCase(char)` (simple, single-char mapping).
pub fn char_to_upper(c: u16) -> u16 {
    match char::from_u32(c as u32) {
        Some(ch) => {
            let mut up = ch.to_uppercase();
            match (up.next(), up.next()) {
                (Some(u), None) if (u as u32) <= 0xFFFF => u as u32 as u16,
                _ => c,
            }
        }
        None => c,
    }
}

/// `Character.toLowerCase(char)` (simple, single-char mapping).
pub fn char_to_lower(c: u16) -> u16 {
    match char::from_u32(c as u32) {
        Some(ch) => {
            let mut low = ch.to_lowercase();
            match (low.next(), low.next()) {
                (Some(l), None) if (l as u32) <= 0xFFFF => l as u32 as u16,
                _ => c,
            }
        }
        None => c,
    }
}

/// A Java string as UTF-16 code units (for code that indexes with `charAt`/`length()`).
pub fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Back from UTF-16 code units (unpaired surrogates become U+FFFD).
pub fn from_utf16(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// `s.substring(start, end)` with UTF-16 indices.
pub fn substring(s: &str, start: i32, end: i32) -> String {
    let u = utf16(s);
    from_utf16(&u[start as usize..end as usize])
}

/// `String.format("%.Nf", d)`: Java rounds HALF_UP on the shortest decimal form of the value
/// (so 0.25 -> "0.3" and 1.005 -> "1.01"), unlike Rust's exact-value formatting.
pub fn format_fixed(d: f64, precision: usize) -> String {
    if d.is_nan() {
        return "NaN".into();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    let negative = d.is_sign_negative();
    let sci = format!("{:e}", d.abs());
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let mut digits: Vec<u8> = mant.bytes().filter(|c| *c != b'.').map(|c| c - b'0').collect();
    // value = 0.d1d2d3... * 10^(exp+1): integer part has (exp+1) digits.
    let mut int_len = exp + 1;
    // pad so that all needed fraction digits exist
    let needed = (int_len + precision as i32).max(0) as usize;
    if int_len <= 0 {
        let pad = (-int_len) as usize;
        let mut v = vec![0u8; pad];
        v.extend(digits);
        digits = v;
        int_len = 0;
    }
    let needed = needed.max(int_len as usize + precision);
    let round_up = digits.len() > needed && digits[needed] >= 5;
    digits.resize(needed.max(digits.len()), 0);
    digits.truncate(needed);
    if round_up {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                int_len += 1;
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let il = int_len as usize;
    let mut out = String::new();
    let int_part: String = digits[..il].iter().map(|d| (b'0' + d) as char).collect();
    let all_zero = digits.iter().all(|d| *d == 0);
    if negative && !all_zero {
        out.push('-');
    } else if negative && all_zero {
        // Java keeps the sign of negative values that round to zero ("-0.0")
        out.push('-');
    }
    out.push_str(if int_part.is_empty() { "0" } else { &int_part });
    if precision > 0 {
        out.push('.');
        out.extend(digits[il..il + precision].iter().map(|d| (b'0' + d) as char));
    }
    out
}

#[cfg(test)]
mod format_tests {
    use super::*;
    #[test]
    fn fixed() {
        assert_eq!(format_fixed(0.25, 1), "0.3");
        assert_eq!(format_fixed(1.005, 2), "1.01");
        assert_eq!(format_fixed(999.95, 1), "1000.0");
        assert_eq!(format_fixed(0.0, 1), "0.0");
        assert_eq!(format_fixed(1.5, 0), "2");
        assert_eq!(format_fixed(0.04, 1), "0.0");
        assert_eq!(format_fixed(123.456, 2), "123.46");
        assert_eq!(format_fixed(-2.5, 0), "-3");
        assert_eq!(format_fixed(1e-7, 3), "0.000");
    }
}

/// Declares a Java `enum` with its constants' Java names (kept as-is so `name()`/`valueOf` and
/// serialized forms match), implementing `JavaEnum`, `name()`, `value_of()`, `values()` and
/// `Display` (= `toString()` = `name()`).
#[macro_export]
macro_rules! java_enum {
    ($(#[$m:meta])* $vis:vis enum $name:ident { $($(#[$vm:meta])* $variant:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[allow(non_camel_case_types)]
        $vis enum $name { $($(#[$vm])* $variant),* }

        impl $crate::rt::java::JavaEnum for $name {
            const ALL: &'static [$name] = &[$($name::$variant),*];
            fn ordinal(self) -> i32 {
                self as i32
            }
            fn java_name(self) -> &'static str {
                self.name()
            }
        }

        #[allow(dead_code)]
        impl $name {
            /// `values()`
            pub fn values() -> &'static [$name] {
                <$name as $crate::rt::java::JavaEnum>::ALL
            }

            /// `ordinal()`
            pub fn ordinal(self) -> i32 {
                self as i32
            }

            /// `name()`
            pub fn name(self) -> &'static str {
                // (a Rust keyword constant is written `r#name`)
                match self { $($name::$variant => stringify!($variant).trim_start_matches("r#")),* }
            }

            /// `valueOf(String)`; `None` where Java throws `IllegalArgumentException`.
            pub fn value_of(name: &str) -> Option<$name> {
                Self::values().iter().copied().find(|__value| __value.name() == name)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

/// `Math.random()`: one process-wide `java.util.Random`, created on first use like the JDK's.
pub fn math_random() -> f64 {
    static RANDOM: std::sync::LazyLock<std::sync::Mutex<crate::rt::jrandom::JavaRandom>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(crate::rt::jrandom::JavaRandom::new()));
    RANDOM.lock().unwrap().next_double()
}

/// `Boolean.parseBoolean(String s)`
pub fn parse_boolean(s: &str) -> bool {
    s.eq_ignore_ascii_case("true")
}

/// A Java `Object` slot holding arbitrary data (`Effect.data`, `Building.config()`…): a shared, type-erased value
/// (`instanceof` = `downcast_ref`).
pub type AnyObj = std::rc::Rc<dyn std::any::Any>;
