//! Stand-in for `java.text.MessageFormat` and the default `NumberFormat`/`DecimalFormat`
//! (`#,##0.###`, HALF_EVEN), as used by `arc.util.TextFormatter` / `I18NBundle`.
//!
//! Arguments are `FmtArg`s, which keep the Java runtime type that `MessageFormat` dispatches on
//! (a `Number` is formatted with the locale, anything else with `toString()`).
//! Supported format types: none, and `number` with no style, `integer` or `percent`. The other types
//! (`date`, `time`, `choice`, number patterns, `currency`) do not appear in Arc/Mindustry and
//! panic with `IllegalArgumentException`. Percent uses the root `%` suffix for every locale.
//!
//! Number digits come from the shortest representation of the double (Rust `Display`), which
//! matches the JDK's `FloatingDecimal` digits except in rare cases where the old JDK algorithm
//! emits one more digit; rounding follows `java.text.DigitList` (HALF_EVEN with the
//! "already rounded"/"exact" flags computed against the exact binary value).

use crate::rt::java::{double_to_string, float_to_string};
use crate::rt::locale::{Locale, NumberSymbols};

/// A `MessageFormat` argument with its Java runtime type.
#[derive(Clone, Debug, PartialEq)]
pub enum FmtArg {
    Null,
    /// `Byte`, `Short`, `Integer`, `Long`
    Long(i64),
    Float(f32),
    Double(f64),
    Str(String),
    /// Any other object, by its `toString()`
    Obj(String),
}

impl FmtArg {
    /// `String.valueOf(arg)`
    pub fn to_java_string(&self) -> String {
        match self {
            FmtArg::Null => "null".into(),
            FmtArg::Long(v) => v.to_string(),
            FmtArg::Float(v) => float_to_string(*v),
            FmtArg::Double(v) => double_to_string(*v),
            FmtArg::Str(s) | FmtArg::Obj(s) => s.clone(),
        }
    }

    /// An object argument formatted by its `toString()` (e.g. `Boolean`, `Character`, content).
    pub fn obj(v: impl std::fmt::Display) -> FmtArg {
        FmtArg::Obj(v.to_string())
    }
}

macro_rules! from_int {
    ($($t:ty),*) => {$(
        impl From<$t> for FmtArg {
            fn from(v: $t) -> Self { FmtArg::Long(v as i64) }
        }
    )*};
}
from_int!(i8, i16, i32, i64, u8, u16, u32);

impl From<f32> for FmtArg {
    fn from(v: f32) -> Self {
        FmtArg::Float(v)
    }
}
impl From<f64> for FmtArg {
    fn from(v: f64) -> Self {
        FmtArg::Double(v)
    }
}
impl From<&str> for FmtArg {
    fn from(v: &str) -> Self {
        FmtArg::Str(v.into())
    }
}
impl From<String> for FmtArg {
    fn from(v: String) -> Self {
        FmtArg::Str(v)
    }
}
impl From<&String> for FmtArg {
    fn from(v: &String) -> Self {
        FmtArg::Str(v.clone())
    }
}
impl From<bool> for FmtArg {
    fn from(v: bool) -> Self {
        FmtArg::Obj(v.to_string())
    }
}
impl From<char> for FmtArg {
    fn from(v: char) -> Self {
        FmtArg::Obj(v.to_string())
    }
}
impl<T: Into<FmtArg>> From<Option<T>> for FmtArg {
    fn from(v: Option<T>) -> Self {
        v.map_or(FmtArg::Null, Into::into)
    }
}

/// Builds a `Vec<FmtArg>` from heterogeneous values: `fmt_args![1, 2.5f32, "x"]`.
#[macro_export]
macro_rules! fmt_args {
    ($($e:expr),* $(,)?) => { vec![$($crate::rt::message_format::FmtArg::from($e)),*] };
}

// ----------------------------------------------------------------------------------------------
// DecimalFormat

#[derive(Clone, Copy, Debug, PartialEq)]
enum NumberStyle {
    /// `NumberFormat.getInstance`: `#,##0.###`
    Default,
    /// `NumberFormat.getIntegerInstance`: `#,##0`
    Integer,
    /// `NumberFormat.getPercentInstance`: `#,##0%`
    Percent,
}

impl NumberStyle {
    fn max_fraction(self) -> i32 {
        match self {
            NumberStyle::Default => 3,
            _ => 0,
        }
    }

    fn multiplier(self) -> i64 {
        if self == NumberStyle::Percent {
            100
        } else {
            1
        }
    }

    fn suffix(self) -> &'static str {
        if self == NumberStyle::Percent {
            "%"
        } else {
            ""
        }
    }
}

/// Compares two non-negative plain decimal strings ("123.45").
fn cmp_decimal(a: &str, b: &str) -> std::cmp::Ordering {
    let (ai, af) = a.split_once('.').unwrap_or((a, ""));
    let (bi, bf) = b.split_once('.').unwrap_or((b, ""));
    let ai = ai.trim_start_matches('0');
    let bi = bi.trim_start_matches('0');
    ai.len().cmp(&bi.len()).then_with(|| ai.cmp(bi)).then_with(|| {
        let n = af.len().max(bf.len());
        let pa = format!("{af:0<n$}");
        let pb = format!("{bf:0<n$}");
        pa.cmp(&pb)
    })
}

/// `java.text.DigitList` for a non-negative finite double, in fixed-point mode.
struct DigitList {
    digits: Vec<u8>,
    decimal_at: i32,
}

impl DigitList {
    fn from_double(x: f64, maximum_fraction: i32) -> DigitList {
        let shortest = format!("{x}");
        let (ip, fp) = shortest.split_once('.').unwrap_or((&shortest, ""));
        let mut digits: Vec<u8> = Vec::new();
        let mut decimal_at;
        if ip.trim_start_matches('0').is_empty() {
            let lead = fp.len() - fp.trim_start_matches('0').len();
            decimal_at = -(lead as i32);
            digits.extend(fp.trim_start_matches('0').bytes());
        } else {
            let ip = ip.trim_start_matches('0');
            decimal_at = ip.len() as i32;
            digits.extend(ip.bytes());
            digits.extend(fp.bytes());
        }
        while digits.last() == Some(&b'0') {
            digits.pop();
        }
        if digits.is_empty() {
            decimal_at = 0;
        }
        let mut dl = DigitList { digits, decimal_at };
        // The flags of FloatingDecimal: were the digits rounded up, are they exact?
        let flags = || {
            let exact = format!("{x:.1100}");
            match cmp_decimal(&shortest, &exact) {
                std::cmp::Ordering::Equal => (false, true),
                std::cmp::Ordering::Greater => (true, false),
                std::cmp::Ordering::Less => (false, false),
            }
        };
        if dl.digits.is_empty() {
            return dl;
        }
        if -dl.decimal_at > maximum_fraction {
            dl.digits.clear();
            return dl;
        } else if -dl.decimal_at == maximum_fraction {
            if dl.should_round_up(0, flags) {
                dl.digits = vec![b'1'];
                dl.decimal_at += 1;
            } else {
                dl.digits.clear();
            }
            return dl;
        }
        let maximum_digits = maximum_fraction + dl.decimal_at;
        dl.round(maximum_digits, flags);
        dl
    }

    fn should_round_up(&self, maximum_digits: i32, flags: impl Fn() -> (bool, bool)) -> bool {
        let m = maximum_digits as usize;
        let count = self.digits.len();
        if self.digits[m] == b'5' {
            if m == count - 1 {
                let (already_rounded, value_exact_as_decimal) = flags();
                if already_rounded {
                    return false;
                }
                if !value_exact_as_decimal {
                    return true;
                }
                return m > 0 && !(self.digits[m - 1] - b'0').is_multiple_of(2);
            } else {
                for i in m + 1..count {
                    if self.digits[i] != b'0' {
                        return true;
                    }
                }
            }
        } else if self.digits[m] > b'5' {
            return true;
        }
        false
    }

    fn round(&mut self, mut maximum_digits: i32, flags: impl Fn() -> (bool, bool)) {
        if maximum_digits >= 0 && (maximum_digits as usize) < self.digits.len() {
            if self.should_round_up(maximum_digits, flags) {
                loop {
                    maximum_digits -= 1;
                    if maximum_digits < 0 {
                        self.digits[0] = b'1';
                        self.decimal_at += 1;
                        maximum_digits = 0;
                        break;
                    }
                    self.digits[maximum_digits as usize] += 1;
                    if self.digits[maximum_digits as usize] <= b'9' {
                        break;
                    }
                }
                maximum_digits += 1;
            }
            self.digits.truncate(maximum_digits as usize);
            while self.digits.last() == Some(&b'0') {
                self.digits.pop();
            }
        }
    }
}

fn group_integer(int_digits: &[u8], sym: &NumberSymbols, out: &mut String) {
    let n = int_digits.len();
    for (i, &d) in int_digits.iter().enumerate() {
        if i > 0 && (n - i).is_multiple_of(3) {
            out.push(sym.grouping_separator);
        }
        out.push(char::from_u32(sym.zero_digit as u32 + (d - b'0') as u32).unwrap());
    }
}

fn format_double_style(x: f64, style: NumberStyle, sym: &NumberSymbols) -> String {
    if x.is_nan() {
        return sym.nan.to_string();
    }
    let is_negative = x < 0.0 || (x == 0.0 && (1.0 / x) < 0.0);
    let mut v = x;
    if style.multiplier() != 1 {
        v *= style.multiplier() as f64;
    }
    let mut out = String::new();
    if is_negative {
        out.push_str(sym.negative_prefix);
    }
    if v.is_infinite() {
        out.push_str(sym.infinity);
        out.push_str(style.suffix());
        return out;
    }
    let dl = DigitList::from_double(v.abs(), style.max_fraction());
    let decimal_at = if dl.digits.is_empty() { 0 } else { dl.decimal_at };
    let mut int_digits: Vec<u8> = Vec::new();
    for i in 0..decimal_at.max(0) as usize {
        int_digits.push(*dl.digits.get(i).unwrap_or(&b'0'));
    }
    if int_digits.is_empty() {
        int_digits.push(b'0');
    }
    group_integer(&int_digits, sym, &mut out);
    let mut frac: Vec<u8> = Vec::new();
    if dl.digits.len() as i32 > decimal_at {
        frac.extend(std::iter::repeat_n(b'0', (-decimal_at).max(0) as usize));
        frac.extend_from_slice(&dl.digits[decimal_at.max(0) as usize..]);
    }
    if !frac.is_empty() {
        out.push(sym.decimal_separator);
        for d in frac {
            out.push(char::from_u32(sym.zero_digit as u32 + (d - b'0') as u32).unwrap());
        }
    }
    out.push_str(style.suffix());
    out
}

fn format_long_style(n: i64, style: NumberStyle, sym: &NumberSymbols) -> String {
    let v = n as i128 * style.multiplier() as i128;
    let mut out = String::new();
    if v < 0 {
        out.push_str(sym.negative_prefix);
    }
    let digits = v.unsigned_abs().to_string();
    group_integer(digits.as_bytes(), sym, &mut out);
    out.push_str(style.suffix());
    out
}

/// `NumberFormat.getInstance(locale).format(double)`
pub fn format_double(x: f64, locale: &Locale) -> String {
    format_double_style(x, NumberStyle::Default, &locale.number_symbols())
}

/// `NumberFormat.getInstance(locale).format(long)`
pub fn format_long(n: i64, locale: &Locale) -> String {
    format_long_style(n, NumberStyle::Default, &locale.number_symbols())
}

fn format_number(arg: &FmtArg, style: NumberStyle, sym: &NumberSymbols) -> Option<String> {
    match arg {
        FmtArg::Long(v) => Some(format_long_style(*v, style, sym)),
        // Float.doubleValue(): the float is widened first
        FmtArg::Float(v) => Some(format_double_style(*v as f64, style, sym)),
        FmtArg::Double(v) => Some(format_double_style(*v, style, sym)),
        _ => None,
    }
}

// ----------------------------------------------------------------------------------------------
// MessageFormat

#[derive(Clone, Debug)]
struct Element {
    offset: usize,
    argument_number: i32,
    style: Option<NumberStyle>,
}

/// `java.text.MessageFormat` (subset, see the module docs).
#[derive(Clone, Debug)]
pub struct MessageFormat {
    locale: Locale,
    pattern: String,
    elements: Vec<Element>,
}

impl MessageFormat {
    /// `new MessageFormat(pattern, locale)`
    pub fn new(pattern: &str, locale: Locale) -> MessageFormat {
        let mut mf = MessageFormat { locale, pattern: String::new(), elements: Vec::new() };
        mf.apply_pattern(pattern);
        mf
    }

    pub fn get_locale(&self) -> &Locale {
        &self.locale
    }

    /// `applyPattern(String)`: panics with `IllegalArgumentException` on an invalid pattern.
    pub fn apply_pattern(&mut self, pattern: &str) {
        const SEG_RAW: usize = 0;
        const SEG_INDEX: usize = 1;
        const SEG_TYPE: usize = 2;
        const SEG_MODIFIER: usize = 3;
        let mut segments: [String; 4] = Default::default();
        let mut part = SEG_RAW;
        let mut in_quote = false;
        let mut brace_stack = 0;
        let mut elements = Vec::new();
        let chars: Vec<char> = pattern.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            if part == SEG_RAW {
                if ch == '\'' {
                    if i + 1 < chars.len() && chars[i + 1] == '\'' {
                        segments[part].push(ch);
                        i += 1;
                    } else {
                        in_quote = !in_quote;
                    }
                } else if ch == '{' && !in_quote {
                    part = SEG_INDEX;
                } else {
                    segments[part].push(ch);
                }
            } else if in_quote {
                segments[part].push(ch);
                if ch == '\'' {
                    in_quote = false;
                }
            } else {
                match ch {
                    ',' => {
                        if part < SEG_MODIFIER {
                            part += 1;
                        } else {
                            segments[part].push(ch);
                        }
                    }
                    '{' => {
                        brace_stack += 1;
                        segments[part].push(ch);
                    }
                    '}' => {
                        if brace_stack == 0 {
                            part = SEG_RAW;
                            elements.push(Self::make_format(&segments));
                            for s in segments.iter_mut().skip(1) {
                                s.clear();
                            }
                        } else {
                            brace_stack -= 1;
                            segments[part].push(ch);
                        }
                    }
                    ' ' => {
                        if part != SEG_TYPE || !segments[SEG_TYPE].is_empty() {
                            segments[part].push(ch);
                        }
                    }
                    '\'' => {
                        in_quote = true;
                        segments[part].push(ch);
                    }
                    _ => segments[part].push(ch),
                }
            }
            i += 1;
        }
        if brace_stack == 0 && part != 0 {
            panic!("IllegalArgumentException: Unmatched braces in the pattern.");
        }
        self.pattern = std::mem::take(&mut segments[SEG_RAW]);
        self.elements = elements;
    }

    fn make_format(segments: &[String; 4]) -> Element {
        let index = &segments[1];
        let argument_number: i32 = match crate::rt::java::parse_int(index, 10) {
            Ok(n) => n,
            Err(_) => panic!("IllegalArgumentException: can't parse argument number: {index}"),
        };
        if argument_number < 0 {
            panic!("IllegalArgumentException: negative argument number: {argument_number}");
        }
        let offset = segments[0].chars().count();
        let ty = segments[2].trim().to_lowercase();
        let style = match ty.as_str() {
            "" => None,
            "number" => Some(match segments[3].trim().to_lowercase().as_str() {
                "" => NumberStyle::Default,
                "integer" => NumberStyle::Integer,
                "percent" => NumberStyle::Percent,
                other => panic!("IllegalArgumentException: unsupported number format style: {other}"),
            }),
            "date" | "time" | "choice" => panic!("IllegalArgumentException: unsupported format type: {ty}"),
            _ => panic!("IllegalArgumentException: unknown format type: {}", segments[2]),
        };
        Element { offset, argument_number, style }
    }

    /// `format(Object... arguments)`
    pub fn format(&self, arguments: &[FmtArg]) -> String {
        let sym = self.locale.number_symbols();
        let mut result = String::new();
        let pattern: Vec<char> = self.pattern.chars().collect();
        let mut last_offset = 0;
        for e in &self.elements {
            result.extend(&pattern[last_offset..e.offset]);
            last_offset = e.offset;
            let n = e.argument_number as usize;
            if n >= arguments.len() {
                result.push('{');
                result.push_str(&e.argument_number.to_string());
                result.push('}');
                continue;
            }
            let obj = &arguments[n];
            match (obj, e.style) {
                (FmtArg::Null, _) => result.push_str("null"),
                (_, Some(style)) => match format_number(obj, style, &sym) {
                    Some(s) => result.push_str(&s),
                    None => panic!("IllegalArgumentException: Cannot format given Object as a Number"),
                },
                (FmtArg::Str(s), None) => result.push_str(s),
                (_, None) => match format_number(obj, NumberStyle::Default, &sym) {
                    Some(s) => result.push_str(&s),
                    None => result.push_str(&obj.to_java_string()),
                },
            }
        }
        result.extend(&pattern[last_offset..]);
        result
    }
}
