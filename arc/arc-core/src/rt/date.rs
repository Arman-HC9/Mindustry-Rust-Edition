//! `java.util.Date` / `java.text.SimpleDateFormat` in the local time zone (`localtime_r`), English names (Mindustry and
//! Arc only use numeric patterns such as `yyyy-MM-dd-HH-mm-ss`).

/// `System.currentTimeMillis()`
pub fn current_time_millis() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// The broken-down local time of `millis`.
#[derive(Clone, Copy, Debug)]
pub struct LocalTime {
    pub year: i32,
    /// 1..=12
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
    pub millis: i32,
    /// 0 = Sunday
    pub weekday: i32,
}

#[cfg(unix)]
pub fn local_time(millis: i64) -> LocalTime {
    let secs = millis.div_euclid(1000) as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: localtime_r only writes the struct it is given.
    unsafe {
        libc::localtime_r(&secs, &mut tm);
    }
    LocalTime {
        year: tm.tm_year + 1900,
        month: tm.tm_mon + 1,
        day: tm.tm_mday,
        hour: tm.tm_hour,
        minute: tm.tm_min,
        second: tm.tm_sec,
        millis: millis.rem_euclid(1000) as i32,
        weekday: tm.tm_wday,
    }
}

/// UTC fallback where `localtime_r` is not available.
#[cfg(not(unix))]
pub fn local_time(millis: i64) -> LocalTime {
    let days = millis.div_euclid(86_400_000);
    let ms = millis.rem_euclid(86_400_000);
    // civil_from_days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    LocalTime {
        year: y as i32,
        month: m as i32,
        day: d as i32,
        hour: (ms / 3_600_000) as i32,
        minute: (ms / 60_000 % 60) as i32,
        second: (ms / 1000 % 60) as i32,
        millis: (ms % 1000) as i32,
        weekday: ((days + 4).rem_euclid(7)) as i32,
    }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/// `new SimpleDateFormat(pattern).format(new Date(millis))`. Supported letters: `y M d H k K h m s S E a`; quoted text
/// (`'…'`, `''` for a quote) is literal, other characters are copied.
pub fn simple_date_format(pattern: &str, millis: i64) -> String {
    let t = local_time(millis);
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let pad = |v: i32, n: usize| format!("{v:0n$}");
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            if chars.get(i + 1) == Some(&'\'') {
                out.push('\'');
                i += 2;
                continue;
            }
            i += 1;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if chars.get(i + 1) == Some(&'\'') {
                        out.push('\'');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                out.push(chars[i]);
                i += 1;
            }
            continue;
        }
        if !c.is_ascii_alphabetic() {
            out.push(c);
            i += 1;
            continue;
        }
        let mut n = 1;
        while i + n < chars.len() && chars[i + n] == c {
            n += 1;
        }
        i += n;
        match c {
            'y' => {
                if n == 2 {
                    out.push_str(&pad(t.year.rem_euclid(100), 2));
                } else {
                    out.push_str(&pad(t.year, n));
                }
            }
            'M' => match n {
                1 | 2 => out.push_str(&pad(t.month, n)),
                3 => out.push_str(&MONTHS[(t.month - 1) as usize][..3]),
                _ => out.push_str(MONTHS[(t.month - 1) as usize]),
            },
            'd' => out.push_str(&pad(t.day, n)),
            'H' => out.push_str(&pad(t.hour, n)),
            'k' => out.push_str(&pad(if t.hour == 0 { 24 } else { t.hour }, n)),
            'K' => out.push_str(&pad(t.hour % 12, n)),
            'h' => out.push_str(&pad(if t.hour % 12 == 0 { 12 } else { t.hour % 12 }, n)),
            'm' => out.push_str(&pad(t.minute, n)),
            's' => out.push_str(&pad(t.second, n)),
            'S' => out.push_str(&pad(t.millis, n)),
            'E' => {
                let name = DAYS[t.weekday as usize];
                out.push_str(if n <= 3 { &name[..3] } else { name });
            }
            'a' => out.push_str(if t.hour < 12 { "AM" } else { "PM" }),
            _ => panic!("IllegalArgumentException: Illegal pattern character '{c}'"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numeric_patterns() {
        let t = local_time(0);
        let s = simple_date_format("yyyy-MM-dd-HH-mm-ss.SSS 'at' ''", 0);
        assert_eq!(s, format!("{:04}-{:02}-{:02}-{:02}-{:02}-{:02}.000 at '", t.year, t.month, t.day, t.hour, t.minute, t.second));
    }
}
