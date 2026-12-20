// port of: Arc-160.8/arc-core/src/arc/util/Strings.java

//! String utilities.
//!
//! Port notes: functions that index characters (`charAt`, `length()`, `substring`) work on UTF-16
//! code units as Java does (`rt::java::utf16`). Exceptions are `rt::throwable::Throwable`.
//! `format` takes `&dyn Display` arguments for the `@` placeholders.

use std::fmt::Display;
use std::io::{Read, Write};

use crate::graphics::color::Color;
use crate::graphics::colors::Colors;
use crate::math::mathf::Mathf;
use crate::rt::java::{
    char_digit, char_is_digit, char_is_upper_case, char_to_lower, char_to_upper, format_fixed, from_utf16, utf16,
};
use crate::rt::throwable::Throwable;
use crate::struct_::seq::Seq;

pub struct Strings;

const HEX_ARRAY: &[u8; 16] = b"0123456789ABCDEF";

fn is_line_terminator(c: u16) -> bool {
    matches!(c, 0x0A | 0x0D | 0x85 | 0x2028 | 0x2029)
}

impl Strings {
    /// SHA-256 hash of the given string (UTF-8 bytes).
    pub fn sha256(str: &str) -> Vec<u8> {
        use sha2::Digest;
        sha2::Sha256::digest(str.as_bytes()).to_vec()
    }

    /// Human readable byte count: "999 B", "1.0 kB", "12.3 MB"...
    pub fn format_byte_count(mut bytes: i64) -> String {
        if -1000 < bytes && bytes < 1000 {
            return format!("{bytes} B");
        }
        let units = b"kMGTPE";
        let mut ci = 0;
        while bytes <= -999_950 || bytes >= 999_950 {
            bytes /= 1000;
            ci += 1;
        }
        format!("{} {}B", format_fixed(bytes as f64 / 1000.0, 1), units[ci] as char)
    }

    pub fn bytes_to_hex(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(HEX_ARRAY[(b >> 4) as usize] as char);
            out.push(HEX_ARRAY[(b & 0x0F) as usize] as char);
        }
        out
    }

    pub fn get_file_extension(path: &str) -> String {
        match path.rfind('.') {
            None => String::new(),
            Some(i) => path[i + 1..].to_string(),
        }
    }

    pub fn get_file_name(path: &str) -> String {
        match path.rfind('/') {
            None => path.to_string(),
            Some(i) => path[i + 1..].to_string(),
        }
    }

    pub fn get_file_name_without_extension(path: &str) -> String {
        let name = Self::get_file_name(path);
        match name.rfind('.') {
            None => name,
            Some(i) => name[..i].to_string(),
        }
    }

    /// Whether the name matches the query; case-insensitive. Always true if the query is empty.
    pub fn matches(query: Option<&str>, name: Option<&str>) -> bool {
        match query {
            None => true,
            Some("") => true,
            Some(q) => name.is_some_and(|n| n.to_lowercase().contains(&q.to_lowercase())),
        }
    }

    /// `count(CharSequence s, char c)`
    pub fn count_char(s: &str, c: char) -> i32 {
        s.chars().filter(|x| *x == c).count() as i32
    }

    /// `truncate(String s, int length)` (UTF-16 length).
    pub fn truncate(s: &str, length: i32) -> String {
        let u = utf16(s);
        if u.len() as i32 <= length { s.to_string() } else { from_utf16(&u[..length as usize]) }
    }

    /// `truncate(String s, int length, String ellipsis)`
    pub fn truncate_ellipsis(s: &str, length: i32, ellipsis: &str) -> String {
        let u = utf16(s);
        if u.len() as i32 <= length { s.to_string() } else { from_utf16(&u[..length as usize]) + ellipsis }
    }

    /// The exception and all its causes, outermost first.
    pub fn get_causes(e: &Throwable) -> Seq<Throwable> {
        let mut arr = Seq::new();
        let mut cur = Some(e);
        while let Some(t) = cur {
            arr.add(t.clone());
            cur = t.get_cause();
        }
        arr
    }

    pub fn get_simple_message(e: &Throwable) -> String {
        let fcause = Self::get_final_cause(e);
        match fcause.get_message() {
            None => fcause.simple_name().to_string(),
            Some(m) => format!("{}: {}", fcause.simple_name(), m),
        }
    }

    pub fn get_simple_messages(e: &Throwable) -> String {
        let mut builder = String::new();
        let mut cur = Some(e);
        while let Some(t) = cur {
            match t.get_message() {
                Some(m) => {
                    builder.push_str(t.simple_name());
                    builder.push_str(": ");
                    builder.push_str(m);
                }
                None => builder.push_str(t.simple_name()),
            }
            cur = t.get_cause();
            if cur.is_some() {
                builder.push_str(" -> ");
            }
        }
        builder
    }

    pub fn get_final_message(e: &Throwable) -> Option<String> {
        let mut message = e.get_message().map(str::to_string);
        let mut cur = e;
        while let Some(c) = cur.get_cause() {
            cur = c;
            if let Some(m) = cur.get_message() {
                message = Some(m.to_string());
            }
        }
        message
    }

    pub fn get_final_cause(e: &Throwable) -> &Throwable {
        let mut cur = e;
        while let Some(c) = cur.get_cause() {
            cur = c;
        }
        cur
    }

    pub fn get_stack_trace(e: &Throwable) -> String {
        e.stack_trace_string()
    }

    /// A neat error message of a throwable, with stack trace.
    pub fn neat_error(e: &Throwable) -> String {
        Self::neat_error_stack(e, true)
    }

    /// `neatError(Throwable e, boolean stacktrace)`
    pub fn neat_error_stack(e: &Throwable, stacktrace: bool) -> String {
        let mut build = String::new();
        let mut cur = Some(e);
        while let Some(t) = cur {
            let mut name = t.class_name.replace("Exception", "");
            if let Some(i) = name.rfind('.') {
                name = name[i + 1..].to_string();
            }
            build.push_str("> ");
            build.push_str(&name);
            if let Some(m) = t.get_message() {
                build.push_str(": ");
                build.push('\'');
                build.push_str(m);
                build.push('\'');
            }
            if stacktrace {
                for s in &t.stack_trace {
                    let simple = match s.class_name.rfind('.') {
                        Some(i) => &s.class_name[i + 1..],
                        None => &s.class_name,
                    };
                    if s.class_name.contains("MethodAccessor") || simple == "Method" {
                        continue;
                    }
                    build.push('\n');
                    build.push_str(&format!("{}.{}: {}", simple, s.method_name, s.line_number));
                }
            }
            build.push('\n');
            cur = t.get_cause();
        }
        build
    }

    /// Removes color markup tags (`[red]`, `[#ff0000]`, `[]`); `[[` stays as an escaped `[`.
    pub fn strip_colors(str: &str) -> String {
        let s = utf16(str);
        let mut out: Vec<u16> = Vec::with_capacity(s.len());
        let mut i = 0usize;
        while i < s.len() {
            let c = s[i];
            if c == b'[' as u16 {
                let length = Self::parse_color_markup(&s, i + 1, s.len());
                if length >= 0 {
                    i += length as usize + 2;
                } else {
                    out.push(c);
                    i += 1;
                }
            } else {
                out.push(c);
                i += 1;
            }
        }
        from_utf16(&out)
    }

    /// Removes private-use glyphs (U+E000..U+F8FF).
    pub fn strip_glyphs(str: &str) -> String {
        let out: Vec<u16> = utf16(str).into_iter().filter(|&c| !(0xE000..=0xF8FF).contains(&c)).collect();
        from_utf16(&out)
    }

    fn parse_color_markup(s: &[u16], start: usize, end: usize) -> i32 {
        if start >= end {
            return -1; // String ended with "[".
        }
        match s[start] {
            0x23 => {
                // '#': hex color RRGGBBAA (AA optional)
                for i in start + 1..end {
                    let ch = s[i];
                    if ch == b']' as u16 {
                        if i < start + 2 || i > start + 9 {
                            break; // Illegal number of hex digits.
                        }
                        return (i - start) as i32;
                    }
                    let is_hex = (b'0' as u16..=b'9' as u16).contains(&ch)
                        || (b'a' as u16..=b'f' as u16).contains(&ch)
                        || (b'A' as u16..=b'F' as u16).contains(&ch);
                    if !is_hex {
                        break; // Unexpected character in hex color.
                    }
                }
                return -1;
            }
            0x5B => return -2, // "[[" is an escaped left square bracket.
            0x5D => return 0,  // "[]" is a "pop" color tag.
            _ => {}
        }
        // Parse named color.
        for i in start + 1..end {
            if s[i] != b']' as u16 {
                continue;
            }
            let name = from_utf16(&s[start..i]);
            if Colors::get(&name).is_none() {
                return -1; // Unknown color name.
            }
            return (i - start) as i32;
        }
        -1 // Unclosed color tag.
    }

    /// `count(String str, String substring)`: non-overlapping occurrences.
    pub fn count_str(str: &str, substring: &str) -> i32 {
        let mut last_index = 0usize;
        let mut count = 0;
        while let Some(i) = str[last_index..].find(substring) {
            count += 1;
            last_index += i + substring.len();
        }
        count
    }

    /// `(CON|AUX|PRN|NUL|(COM[0-9])|(LPT[0-9]))((\..*$)|$)`, case-insensitive, whole-string match.
    fn is_reserved_filename(str: &str) -> bool {
        let u = utf16(str);
        let upper: Vec<u16> = u.iter().map(|&c| char_to_upper(c)).collect();
        let prefix_len = {
            let starts = |p: &str| upper.starts_with(&utf16(p));
            if starts("CON") || starts("AUX") || starts("PRN") || starts("NUL") {
                3
            } else if (starts("COM") || starts("LPT")) && upper.len() > 3 && (b'0' as u16..=b'9' as u16).contains(&upper[3]) {
                4
            } else {
                return false;
            }
        };
        let rest = &u[prefix_len..];
        rest.is_empty() || (rest[0] == b'.' as u16 && !rest[1..].iter().any(|&c| is_line_terminator(c)))
    }

    /// Replaces non-safe filename characters with '_'. Handles reserved Windows file names.
    pub fn sanitize_filename(str: &str) -> String {
        let mut s = str.to_string();
        if s == "." {
            return "_".into();
        } else if s == ".." {
            return "__".into();
        } else if Self::is_reserved_filename(&s) {
            // turn things like con.msch -> _con.msch, which is no longer reserved
            s = format!("_{s}");
        }
        s.chars().map(|c| if "\0/\"<>|:*?\\".contains(c) { '_' } else { c }).collect()
    }

    pub fn is_safe_filename(name: &str) -> bool {
        name != "." && name != ".." && !Self::is_reserved_filename(name) && !name.chars().any(|c| "\0/\"'<>|:*!?\\".contains(c))
    }

    /// `URLEncoder.encode(str, "UTF-8")`
    pub fn encode(str: &str) -> String {
        let mut out = String::with_capacity(str.len());
        for b in str.bytes() {
            match b {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'*' | b'_' => out.push(b as char),
                b' ' => out.push('+'),
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
        out
    }

    /// Replaces each `@` with the next argument, in order.
    pub fn format(text: &str, args: &[&dyn Display]) -> String {
        if args.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len() + args.len() * 2);
        let mut argi = 0;
        for c in text.chars() {
            if c == '@' && argi < args.len() {
                out.push_str(&args[argi].to_string());
                argi += 1;
            } else {
                out.push(c);
            }
        }
        out
    }

    /// `join(String separator, String... strings)`. Panics on an empty list, like Java's `setLength(-n)`.
    pub fn join<S: AsRef<str>>(separator: &str, strings: impl IntoIterator<Item = S>) -> String {
        let mut builder = String::new();
        for s in strings {
            builder.push_str(s.as_ref());
            builder.push_str(separator);
        }
        let new_len = builder.len().checked_sub(separator.len()).expect("StringIndexOutOfBoundsException");
        builder.truncate(new_len);
        builder
    }

    fn levenshtein_units(x: &[u16], y: &[u16]) -> i32 {
        let mut dp = vec![vec![0i32; y.len() + 1]; x.len() + 1];
        for i in 0..=x.len() {
            for j in 0..=y.len() {
                if i == 0 {
                    dp[i][j] = j as i32;
                } else if j == 0 {
                    dp[i][j] = i as i32;
                } else {
                    dp[i][j] = (dp[i - 1][j - 1] + if x[i - 1] == y[j - 1] { 0 } else { 1 })
                        .min(dp[i - 1][j] + 1)
                        .min(dp[i][j - 1] + 1);
                }
            }
        }
        dp[x.len()][y.len()]
    }

    /// Returns the levenshtein distance between two strings.
    pub fn levenshtein(x: &str, y: &str) -> i32 {
        Self::levenshtein_units(&utf16(x), &utf16(y))
    }

    /// Returns the case-independent biased levenshtein distance between two strings.
    pub fn biased_levenshtein(x: &str, y: &str) -> f32 {
        let x = x.to_lowercase();
        let y = y.to_lowercase();
        let output = Self::levenshtein_units(&utf16(&x), &utf16(&y)) as f32;
        if y.starts_with(&x) || x.starts_with(&y) {
            return output / 3.0;
        }
        if y.contains(&x) || x.contains(&y) { output / 1.5 } else { output }
    }

    pub fn animated(time: f32, length: i32, scale: f32, replacement: &str) -> String {
        let n = (((time / scale) as i32).wrapping_rem(length)).wrapping_abs();
        replacement.repeat(n as usize)
    }

    pub fn kebab_to_camel(s: &str) -> String {
        let u = utf16(s);
        let mut result: Vec<u16> = Vec::with_capacity(u.len());
        let sep = |c: u16| c == b'_' as u16 || c == b'-' as u16;
        for i in 0..u.len() {
            let c = u[i];
            if !sep(c) {
                if i != 0 && sep(u[i - 1]) {
                    result.push(char_to_upper(c));
                } else {
                    result.push(c);
                }
            }
        }
        from_utf16(&result)
    }

    pub fn camel_to_kebab(s: &str) -> String {
        let u = utf16(s);
        let mut result: Vec<u16> = Vec::with_capacity(u.len() + 1);
        for (i, &c) in u.iter().enumerate() {
            if i > 0 && char_is_upper_case(c) {
                result.push(b'-' as u16);
            }
            result.push(char_to_lower(c));
        }
        from_utf16(&result)
    }

    /// Converts a snake_case or kebab-case string to Upper Case: "test_string" -> "Test String".
    pub fn capitalize(s: &str) -> String {
        let u = utf16(s);
        let mut result: Vec<u16> = Vec::with_capacity(u.len());
        let sep = |c: u16| c == b'_' as u16 || c == b'-' as u16;
        for i in 0..u.len() {
            let c = u[i];
            if sep(c) {
                result.push(b' ' as u16);
            } else if i == 0 || sep(u[i - 1]) {
                result.push(char_to_upper(c));
            } else {
                result.push(c);
            }
        }
        from_utf16(&result)
    }

    /// Adds spaces to a camel/pascal case string.
    pub fn insert_spaces(s: &str) -> String {
        let u = utf16(s);
        let mut result: Vec<u16> = Vec::with_capacity(u.len() + 1);
        for (i, &c) in u.iter().enumerate() {
            if i > 0 && char_is_upper_case(c) {
                result.push(b' ' as u16);
            }
            result.push(c);
        }
        from_utf16(&result)
    }

    /// Converts a Space Separated string to camelCase: "Camel Case" -> "camelCase".
    pub fn camelize(s: &str) -> String {
        let u = utf16(s);
        let mut result: Vec<u16> = Vec::with_capacity(u.len());
        for (i, &c) in u.iter().enumerate() {
            if i == 0 {
                result.push(char_to_lower(c));
            } else if c != b' ' as u16 {
                result.push(c);
            }
        }
        from_utf16(&result)
    }

    pub fn can_parse_int(s: &str) -> bool {
        Self::parse_int(s) != i32::MIN
    }

    pub fn can_parse_positive_int(s: &str) -> bool {
        Self::parse_int(s) >= 0
    }

    /// `parseInt(String s, int defaultValue)`
    pub fn parse_int_or(s: &str, default_value: i32) -> i32 {
        Self::parse_int_radix(s, 10, default_value)
    }

    /// `parseInt(String s, int radix, int defaultValue)`
    pub fn parse_int_radix(s: &str, radix: i32, default_value: i32) -> i32 {
        let u = utf16(s);
        Self::parse_int_units(&u, radix, default_value, 0, u.len() as i32)
    }

    /// `parseInt(String s, int radix, int defaultValue, int start, int end)` (UTF-16 indices).
    pub fn parse_int_range(s: &str, radix: i32, default_value: i32, start: i32, end: i32) -> i32 {
        Self::parse_int_units(&utf16(s), radix, default_value, start, end)
    }

    fn parse_int_units(s: &[u16], radix: i32, default_value: i32, start: i32, end: i32) -> i32 {
        let mut negative = false;
        let mut i = start;
        let len = end - start;
        let mut limit: i32 = -2147483647;
        if len <= 0 {
            return default_value;
        }
        let first_char = s[i as usize];
        if first_char < b'0' as u16 {
            if first_char == b'-' as u16 {
                negative = true;
                limit = i32::MIN;
            } else if first_char != b'+' as u16 {
                return default_value;
            }
            if len == 1 {
                return default_value;
            }
            i += 1;
        }
        let limit_for_max_radix = (-i32::MAX) / 36;
        let mut limit_before_mul = limit_for_max_radix;
        let mut result: i32 = 0;
        while i < end {
            let digit = char_digit(s[i as usize], radix);
            i += 1;
            if digit < 0 {
                return default_value;
            }
            if result < limit_before_mul {
                if limit_before_mul == limit_for_max_radix {
                    limit_before_mul = limit / radix;
                    if result < limit_before_mul {
                        return default_value;
                    }
                } else {
                    return default_value;
                }
            }
            result = result.wrapping_mul(radix);
            if result < limit.wrapping_add(digit) {
                return default_value;
            }
            result = result.wrapping_sub(digit);
        }
        if negative { result } else { result.wrapping_neg() }
    }

    /// `parseLong(String s, long defaultValue)`
    pub fn parse_long_or(s: &str, default_value: i64) -> i64 {
        Self::parse_long_radix(s, 10, default_value)
    }

    /// `parseLong(String s, int radix, long defaultValue)`
    pub fn parse_long_radix(s: &str, radix: i32, default_value: i64) -> i64 {
        let u = utf16(s);
        Self::parse_long_units(&u, radix, 0, u.len() as i32, default_value)
    }

    /// `parseLong(String s, int radix, int start, int end, long defaultValue)` (UTF-16 indices).
    pub fn parse_long_range(s: &str, radix: i32, start: i32, end: i32, default_value: i64) -> i64 {
        Self::parse_long_units(&utf16(s), radix, start, end, default_value)
    }

    fn parse_long_units(s: &[u16], radix: i32, start: i32, end: i32, default_value: i64) -> i64 {
        let mut negative = false;
        let mut i = start;
        let len = end - start;
        let mut limit: i64 = -9223372036854775807;
        if len <= 0 {
            return default_value;
        }
        let first_char = s[i as usize];
        if first_char < b'0' as u16 {
            if first_char == b'-' as u16 {
                negative = true;
                limit = i64::MIN;
            } else if first_char != b'+' as u16 {
                return default_value;
            }
            if len == 1 {
                return default_value;
            }
            i += 1;
        }
        let multmin = limit / radix as i64;
        let mut result: i64 = 0;
        while i < end {
            let digit = char_digit(s[i as usize], radix);
            i += 1;
            if digit < 0 || result < multmin {
                return default_value;
            }
            result = result.wrapping_mul(radix as i64);
            if result < limit.wrapping_add(digit as i64) {
                return default_value;
            }
            result = result.wrapping_sub(digit as i64);
        }
        if negative { result } else { result.wrapping_neg() }
    }

    /// Faster double parser that doesn't throw exceptions.
    pub fn parse_double(value: &str, default_value: f64) -> f64 {
        let v = utf16(value);
        let len = v.len() as i32;
        if len == 0 {
            return default_value;
        }
        let mut sign = 1.0f64;
        let mut start = 0i32;
        let mut end = len;
        let last = v[(len - 1) as usize];
        let first = v[0];
        if last == b'F' as u16 || last == b'f' as u16 || last == b'.' as u16 {
            end -= 1;
        }
        if first == b'+' as u16 {
            start = 1;
        }
        if first == b'-' as u16 {
            start = 1;
            sign = -1.0;
        }
        if start >= end {
            return default_value;
        }
        let (mut dot, mut e) = (-1i32, -1i32);
        let (mut dot_count, mut e_count) = (0, 0);
        for i in start..end {
            let c = v[i as usize];
            if c == b'.' as u16 {
                dot = i;
                dot_count += 1;
            }
            if c == b'e' as u16 || c == b'E' as u16 {
                e = i;
                e_count += 1;
            }
        }
        if dot_count > 1 || e_count > 1 {
            return default_value;
        }
        if dot != -1 && e != -1 && dot > e {
            return default_value;
        }
        let mantissa_end = if e != -1 { e } else { end };
        let mut exponent: i64 = 0;
        if e != -1 {
            if e + 1 >= end {
                return default_value;
            }
            exponent = Self::parse_long_units(&v, 10, e + 1, end, i64::MIN);
            if exponent == i64::MIN {
                return default_value;
            }
        }
        let pow10 = |x: f64| crate::rt::fdlibm::pow(10.0, x);
        if dot != -1 && dot < end {
            // negation as first character
            let whole = if start == dot { 0 } else { Self::parse_long_units(&v, 10, start, dot, i64::MIN) };
            if whole == i64::MIN || whole < 0 {
                return default_value;
            }
            let dec_digits = mantissa_end - (dot + 1);
            if dec_digits == 0 {
                return whole as f64 * pow10(exponent as f64) * sign;
            }
            // a long holds 18 decimal digits safely, and a double can't represent more precision than that anyway
            let used = dec_digits.min(18);
            let dec = Self::parse_long_units(&v, 10, dot + 1, dot + 1 + used, i64::MIN);
            if dec < 0 {
                return default_value;
            }
            // truncated digits still have to be valid digits
            for i in dot + 1 + used..mantissa_end {
                let c = v[i as usize];
                if c < b'0' as u16 || c > b'9' as u16 {
                    return default_value;
                }
            }
            let pow = pow10(used as f64);
            let p = pow as i64;
            let mantissa = if whole <= (i64::MAX - dec) / p {
                // fits in a long, keeps the original (more accurate) path
                (whole * p + dec) as f64 / pow
            } else {
                whole as f64 + dec as f64 / pow
            };
            return mantissa * pow10(exponent as f64) * sign;
        }
        // check scientific notation
        if e != -1 {
            let whole = Self::parse_long_units(&v, 10, start, e, i64::MIN);
            if whole == i64::MIN {
                return default_value;
            }
            return whole as f64 * pow10(exponent as f64) * sign;
        }
        // parse as standard integer
        let out = Self::parse_long_units(&v, 10, start, end, i64::MIN);
        // `out * sign` is long arithmetic in Java (so "-0" gives +0.0)
        if out == i64::MIN { default_value } else { out.wrapping_mul(sign as i64) as f64 }
    }

    /// Returns `i32::MIN` if parsing failed.
    pub fn parse_int(s: &str) -> i32 {
        Self::parse_int_or(s, i32::MIN)
    }

    pub fn can_parse_float(s: &str) -> bool {
        Self::parse_float_or(s, f32::NEG_INFINITY) != f32::NEG_INFINITY
    }

    pub fn can_parse_positive_float(s: &str) -> bool {
        Self::parse_float(s) >= 0.0
    }

    /// Returns `f32::NEG_INFINITY` if parsing failed.
    pub fn parse_float(s: &str) -> f32 {
        Self::parse_float_or(s, f32::NEG_INFINITY)
    }

    /// Faster float parser that doesn't throw exceptions.
    pub fn parse_float_or(value: &str, default_value: f32) -> f32 {
        Self::parse_double(value, default_value as f64) as f32
    }

    /// Returns a new, blank color if parsing failed.
    pub fn parse_color(s: &str) -> Color {
        Self::parse_color_or(s, Color::new())
    }

    pub fn parse_color_or(s: &str, default_value: Color) -> Color {
        if let Some(col) = Colors::get(s) {
            return col;
        }
        let mut c = Color::new();
        if Self::parse_color_or_null(&mut c, Some(s)).is_some() {
            return c;
        }
        default_value
    }

    /// Parses "RRGGBB"/"RRGGBBAA" (optional '#') into `color`; None on failure.
    pub fn parse_color_or_null<'a>(color: &'a mut Color, hex: Option<&str>) -> Option<&'a mut Color> {
        let hex = hex?;
        if hex.is_empty() {
            return None;
        }
        let h = utf16(hex);
        let offset = if h[0] == b'#' as u16 { 1 } else { 0 };
        let len = h.len() - offset;
        if len != 6 && len != 8 {
            return None;
        }
        let r = Self::parse_hex(&h, offset, offset + 2);
        let g = Self::parse_hex(&h, offset + 2, offset + 4);
        let b = Self::parse_hex(&h, offset + 4, offset + 6);
        let a = if len != 8 { 255 } else { Self::parse_hex(&h, offset + 6, offset + 8) };
        if r < 0 || g < 0 || b < 0 || a < 0 {
            return None;
        }
        Some(color.set(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0))
    }

    fn parse_hex(string: &[u16], from: usize, to: usize) -> i32 {
        let mut total = 0;
        for i in from..to {
            let digit = char_digit(string[i], 16);
            if digit < 0 {
                return -1;
            }
            total += digit * if i == from { 16 } else { 1 };
        }
        total
    }

    /// Formats with at most `max` decimals, dropping trailing zero decimals.
    pub fn auto_fixed(mut value: f32, max: i32) -> String {
        // truncate extra digits past the max
        value = Mathf::floor(value * Mathf::pow(10.0, max as f32) + 0.001) as f32 / Mathf::pow(10.0, max as f32);
        let near = |scale: f32| (Mathf::floor(value * scale) as f32 - value * scale).abs() < 0.0001;
        let precision = if (Mathf::floor(value) as f32 - value).abs() < 0.0001 {
            0
        } else if near(10.0) {
            1
        } else if near(100.0) {
            2
        } else if near(1000.0) {
            3
        } else {
            4
        };
        Self::fixed(value, max.min(precision))
    }

    pub fn fixed(d: f32, decimal_places: i32) -> String {
        Self::fixed_builder(d, decimal_places)
    }

    /// `fixedBuilder(float d, int decimalPlaces)`
    pub fn fixed_builder(mut d: f32, decimal_places: i32) -> String {
        if !(0..=8).contains(&decimal_places) {
            panic!("IllegalArgumentException: Unsupported number of decimal places: {decimal_places}");
        }
        let negative = d < 0.0;
        d = d.abs();
        let scaled = (d as f64 * crate::rt::fdlibm::pow(10.0, decimal_places as f64) + 0.0001f32 as f64) as f32;
        let mut dec = (scaled as i32).to_string();
        let len = dec.len() as i32;
        let mut decimal_position = len - decimal_places;
        let mut result = String::new();
        if negative {
            result.push('-');
        }
        if decimal_places == 0 {
            if negative {
                dec.insert(0, '-');
            }
            return dec;
        } else if decimal_position > 0 {
            // Insert a dot in the right place
            result.push_str(&dec[..decimal_position as usize]);
            result.push('.');
            result.push_str(&dec[decimal_position as usize..]);
        } else {
            result.push_str("0.");
            // Insert leading zeroes into the decimal part
            while decimal_position < 0 {
                result.push('0');
                decimal_position += 1;
            }
            result.push_str(&dec);
        }
        result
    }

    /// "h:mm:ss" from milliseconds.
    pub fn format_millis(mut val: i64) -> String {
        let mut buf = String::with_capacity(20);
        let sgn = if val < 0 { "-" } else { "" };
        val = val.wrapping_abs();
        Self::append(&mut buf, sgn, 0, val / 3600000);
        val %= 3600000;
        Self::append(&mut buf, ":", 2, val / 60000);
        val %= 60000;
        Self::append(&mut buf, ":", 2, val / 1000);
        buf
    }

    fn append(tgt: &mut String, pfx: &str, dgt: i32, val: i64) {
        tgt.push_str(pfx);
        if dgt > 1 {
            let mut pad = dgt - 1;
            let mut xa = val;
            while xa > 9 && pad > 0 {
                pad -= 1;
                xa /= 10;
            }
            for _ in 0..pad {
                tgt.push('0');
            }
        }
        tgt.push_str(&val.to_string());
    }

    /// `replace(StringBuilder builder, String find, String replace)`
    pub fn replace<'a>(builder: &'a mut String, find: &str, replace: &str) -> &'a mut String {
        let mut index = 0usize;
        while let Some(i) = builder[index..].find(find) {
            let at = index + i;
            builder.replace_range(at..at + find.len(), replace);
            index = at + replace.len();
        }
        builder
    }

    /// `replace(StringBuilder builder, char find, String replace)`
    pub fn replace_char<'a>(builder: &'a mut String, find: char, replace: &str) -> &'a mut String {
        let mut index = 0usize;
        while let Some(i) = builder[index..].find(find) {
            let at = index + i;
            builder.replace_range(at..at + find.len_utf8(), replace);
            index = at + replace.len();
        }
        builder
    }

    fn is_digits_only(part: &[u16]) -> bool {
        part.iter().all(|&c| char_is_digit(c))
    }

    /// Normalizes a loose version string ("v1", "2.0", "alpha 2.0.0 release") into
    /// `[major, minor, patch, build]`, or None on failure (max 4 components).
    pub fn sanitize_version(raw: Option<&str>) -> Option<[i32; 4]> {
        let raw = raw?;
        let trimmed = utf16(raw.trim_matches(|c: char| c <= ' '));
        // strip leading chars until first digit
        let mut start = 0i32;
        while (start as usize) < trimmed.len() && !char_is_digit(trimmed[start as usize]) {
            start += 1;
        }
        // strip trailing chars after last digit
        let mut end = trimmed.len() as i32 - 1;
        while end >= 0 && !char_is_digit(trimmed[end as usize]) {
            end -= 1;
        }
        if start > end {
            return None; // no digits at all
        }
        let core = &trimmed[start as usize..=end as usize];
        let parts: Vec<&[u16]> = core.split(|&c| c == b'.' as u16).collect();
        if parts.is_empty() || parts.len() > 4 {
            return None;
        }
        let mut nums = [0i32; 4];
        for i in 0..4 {
            if i < parts.len() {
                let part = parts[i];
                if part.is_empty() || !Self::is_digits_only(part) {
                    return None;
                }
                nums[i] = Self::parse_int_units(part, 10, i32::MIN, 0, part.len() as i32);
                if nums[i] == i32::MIN {
                    return None;
                }
            }
        }
        Some(nums)
    }

    /// True if semver `version` > `target`. If either is not a valid version, returns `version != target`.
    pub fn check_newer_semver(version: Option<&str>, target: Option<&str>) -> bool {
        let (Some(version), Some(target)) = (version, target) else {
            return false;
        };
        let (Some(version_nums), Some(target_nums)) = (Self::sanitize_version(Some(version)), Self::sanitize_version(Some(target))) else {
            return version != target;
        };
        for i in 0..4 {
            if version_nums[i] != target_nums[i] {
                return version_nums[i] > target_nums[i];
            }
        }
        false
    }

    /// zlib-compresses the UTF-8 bytes (`java.util.zip.Deflater` defaults).
    pub fn deflate(str: &str) -> Vec<u8> {
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(str.as_bytes()).expect("deflate");
        enc.finish().expect("deflate")
    }

    /// Inverse of `deflate`.
    pub fn undeflate(bytes: &[u8]) -> String {
        let mut dec = flate2::read::ZlibDecoder::new(bytes);
        let mut out = Vec::new();
        dec.read_to_end(&mut out).unwrap_or_else(|e| panic!("RuntimeException: {e}"));
        String::from_utf8_lossy(&out).into_owned()
    }
}
