//! `java.util.regex` (Pattern / Matcher) and the regex methods of `String` (`matches`, `replaceAll`, `replaceFirst`,
//! `split`), on the `regex` crate.
//!
//! The Java syntax is translated: `\Q…\E` quoting, the POSIX classes `\p{Alpha}`… (ASCII, as in Java). Not supported by
//! the engine (panics as a `PatternSyntaxException`): backreferences, lookaround, possessive quantifiers, atomic groups.
//! Differences kept small on purpose: `$` matches only at the very end (Java also matches before a final line
//! terminator), and `(?i)` folds Unicode case (Java folds ASCII only unless `(?u)`).

use regex::{Captures, Regex};

/// A compiled Java regular expression.
#[derive(Clone, Debug)]
pub struct Pattern {
    source: String,
    /// The expression, unanchored (`find`, `split`, `replaceAll`).
    regex: Regex,
    /// The expression anchored at both ends (`matches`).
    full: Regex,
    /// The expression anchored at the start (`lookingAt`).
    prefix: Regex,
}

impl Pattern {
    /// `Pattern.compile(regex)`
    pub fn compile(regex: &str) -> Pattern {
        let translated = translate(regex);
        let build = |r: &str| Regex::new(r).unwrap_or_else(|e| panic!("PatternSyntaxException: {e} near index 0\n{regex}"));
        Pattern {
            source: regex.to_string(),
            regex: build(&translated),
            full: build(&format!(r"\A(?:{translated})\z")),
            prefix: build(&format!(r"\A(?:{translated})")),
        }
    }

    /// `pattern()` / `toString()`
    pub fn pattern(&self) -> &str {
        &self.source
    }

    /// `Pattern.quote(s)`: a pattern that matches `s` literally.
    pub fn quote(s: &str) -> String {
        if !s.contains("\\E") {
            return format!("\\Q{s}\\E");
        }
        let mut out = String::from("\\Q");
        let mut rest = s;
        while let Some(i) = rest.find("\\E") {
            out.push_str(&rest[..i]);
            out.push_str("\\E\\\\E\\Q");
            rest = &rest[i + 2..];
        }
        out.push_str(rest);
        out.push_str("\\E");
        out
    }

    /// `Pattern.matches(regex, input)`
    pub fn matches(regex: &str, input: &str) -> bool {
        Pattern::compile(regex).matcher(input).matches()
    }

    /// `matcher(input)`
    pub fn matcher<'a>(&'a self, input: &'a str) -> Matcher<'a> {
        Matcher { pattern: self, input, captures: None, search_from: 0, append_pos: 0 }
    }

    /// `split(input)`
    pub fn split(&self, input: &str) -> Vec<String> {
        self.split_limit(input, 0)
    }

    /// `split(input, limit)` with the Java rules: no leading empty string for a zero-width match at the start, trailing
    /// empty strings removed when `limit == 0`, at most `limit` parts when `limit > 0`.
    pub fn split_limit(&self, input: &str, limit: i32) -> Vec<String> {
        let mut index = 0;
        let match_limited = limit > 0;
        let mut list: Vec<String> = Vec::new();
        for c in self.java_captures_iter(input) {
            let m = c.get(0).unwrap();
            if !match_limited || (list.len() as i32) < limit - 1 {
                if index == 0 && index == m.start() && m.start() == m.end() {
                    // no empty leading substring included for zero-width match at the beginning of the input char sequence.
                    continue;
                }
                list.push(input[index..m.start()].to_string());
                index = m.end();
            } else {
                break;
            }
        }

        // If no match was found, return this
        if index == 0 {
            return vec![input.to_string()];
        }

        // Add remaining segment
        list.push(input[index..].to_string());

        // Construct result
        if limit == 0 {
            while list.last().is_some_and(|s| s.is_empty()) {
                list.pop();
            }
        }
        list
    }

    /// `matcher(input).replaceAll(replacement)`
    pub fn replace_all(&self, input: &str, replacement: &str) -> String {
        self.replace_n(input, replacement, usize::MAX)
    }

    /// `matcher(input).replaceFirst(replacement)`
    pub fn replace_first(&self, input: &str, replacement: &str) -> String {
        self.replace_n(input, replacement, 1)
    }

    fn replace_n(&self, input: &str, replacement: &str, n: usize) -> String {
        let rep = translate_replacement(replacement, self.regex.captures_len() - 1);
        let mut out = String::with_capacity(input.len());
        let mut last = 0;
        for c in self.java_captures_iter(input).take(n) {
            let m = c.get(0).unwrap();
            out.push_str(&input[last..m.start()]);
            c.expand(&rep, &mut out);
            last = m.end();
        }
        out.push_str(&input[last..]);
        out
    }

    /// The successive matches as `Matcher.find()` sees them: the next search starts at the end of the previous match,
    /// one character further after an empty match (unlike `Regex::find_iter`, an empty match may directly follow a
    /// non-empty one).
    pub fn java_captures_iter<'a>(&'a self, input: &'a str) -> impl Iterator<Item = Captures<'a>> + 'a {
        let mut from = 0usize;
        std::iter::from_fn(move || {
            if from > input.len() {
                return None;
            }
            let c = self.regex.captures_at(input, from)?;
            let m = c.get(0).unwrap();
            from = if m.start() == m.end() { next_char_boundary(input, m.end()) } else { m.end() };
            Some(c)
        })
    }
}

/// A `java.util.regex.Matcher`.
pub struct Matcher<'a> {
    pattern: &'a Pattern,
    input: &'a str,
    captures: Option<Captures<'a>>,
    search_from: usize,
    append_pos: usize,
}

impl<'a> Matcher<'a> {
    /// `matches()`: whether the whole input matches.
    pub fn matches(&mut self) -> bool {
        self.captures = self.pattern.full.captures(self.input);
        self.captures.is_some()
    }

    /// `lookingAt()`: whether a prefix of the input matches.
    pub fn looking_at(&mut self) -> bool {
        self.captures = self.pattern.prefix.captures(self.input);
        self.captures.is_some()
    }

    /// `find()`: the next match.
    pub fn find(&mut self) -> bool {
        if self.search_from > self.input.len() {
            self.captures = None;
            return false;
        }
        self.captures = self.pattern.regex.captures_at(self.input, self.search_from);
        match &self.captures {
            Some(c) => {
                let m = c.get(0).unwrap();
                self.search_from = if m.end() == m.start() { next_char_boundary(self.input, m.end()) } else { m.end() };
                true
            }
            None => {
                self.search_from = self.input.len() + 1;
                false
            }
        }
    }

    /// `reset()`
    pub fn reset(&mut self) -> &mut Self {
        self.captures = None;
        self.search_from = 0;
        self.append_pos = 0;
        self
    }

    fn current(&self) -> &Captures<'a> {
        self.captures.as_ref().unwrap_or_else(|| panic!("IllegalStateException: No match found"))
    }

    /// `group()`
    pub fn group0(&self) -> &'a str {
        self.current().get(0).unwrap().as_str()
    }

    /// `group(int group)` (`null` → `None`)
    pub fn group(&self, group: i32) -> Option<&'a str> {
        let c = self.current();
        if group < 0 || group as usize >= c.len() {
            panic!("IndexOutOfBoundsException: No group {group}");
        }
        c.get(group as usize).map(|m| m.as_str())
    }

    /// `group(String name)`
    pub fn group_named(&self, name: &str) -> Option<&'a str> {
        self.current().name(name).map(|m| m.as_str())
    }

    /// `groupCount()`
    pub fn group_count(&self) -> i32 {
        self.pattern.regex.captures_len() as i32 - 1
    }

    /// `start()` (a byte index into the input)
    pub fn start(&self) -> usize {
        self.current().get(0).unwrap().start()
    }

    /// `end()` (a byte index into the input)
    pub fn end(&self) -> usize {
        self.current().get(0).unwrap().end()
    }
}

fn next_char_boundary(s: &str, i: usize) -> usize {
    let mut j = i + 1;
    while j < s.len() && !s.is_char_boundary(j) {
        j += 1;
    }
    j
}

/// `String.matches(regex)`
pub fn matches(input: &str, regex: &str) -> bool {
    Pattern::matches(regex, input)
}

/// `String.replaceAll(regex, replacement)`
pub fn replace_all(input: &str, regex: &str, replacement: &str) -> String {
    Pattern::compile(regex).replace_all(input, replacement)
}

/// `String.replaceFirst(regex, replacement)`
pub fn replace_first(input: &str, regex: &str, replacement: &str) -> String {
    Pattern::compile(regex).replace_first(input, replacement)
}

/// `String.split(regex)`
pub fn split(input: &str, regex: &str) -> Vec<String> {
    split_limit(input, regex, 0)
}

/// `String.split(regex, limit)`
pub fn split_limit(input: &str, regex: &str, limit: i32) -> Vec<String> {
    Pattern::compile(regex).split_limit(input, limit)
}

/// Translates a Java pattern to the `regex` crate syntax.
fn translate(java: &str) -> String {
    let chars: Vec<char> = java.chars().collect();
    let mut out = String::with_capacity(java.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            let n = chars[i + 1];
            if n == 'Q' {
                // Quote until \E (or the end).
                let mut j = i + 2;
                let mut lit = String::new();
                while j < chars.len() && !(chars[j] == '\\' && j + 1 < chars.len() && chars[j + 1] == 'E') {
                    lit.push(chars[j]);
                    j += 1;
                }
                out.push_str(&regex::escape(&lit));
                i = if j < chars.len() { j + 2 } else { j };
                continue;
            }
            if n == 'p' || n == 'P' {
                if let Some(close) = chars[i + 2..].iter().position(|&x| x == '}').filter(|_| chars.get(i + 2) == Some(&'{')) {
                    let name: String = chars[i + 3..i + 2 + close].iter().collect();
                    if let Some(class) = posix_class(&name) {
                        out.push_str(if n == 'p' { class.0 } else { class.1 });
                        i += 3 + close;
                        continue;
                    }
                }
            }
            out.push(c);
            out.push(n);
            i += 2;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// The ASCII POSIX classes of `java.util.regex` (`\p{name}`, `\P{name}`).
fn posix_class(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "Lower" => ("[a-z]", "[^a-z]"),
        "Upper" => ("[A-Z]", "[^A-Z]"),
        "ASCII" => (r"[\x00-\x7F]", r"[^\x00-\x7F]"),
        "Alpha" => ("[a-zA-Z]", "[^a-zA-Z]"),
        "Digit" => ("[0-9]", "[^0-9]"),
        "Alnum" => ("[a-zA-Z0-9]", "[^a-zA-Z0-9]"),
        "Punct" => (r##"[!"#$%&'()*+,\-./:;<=>?@\[\\\]^_`{|}~]"##, r##"[^!"#$%&'()*+,\-./:;<=>?@\[\\\]^_`{|}~]"##),
        "Graph" => (r"[\x21-\x7E]", r"[^\x21-\x7E]"),
        "Print" => (r"[\x20-\x7E]", r"[^\x20-\x7E]"),
        "Blank" => (r"[ \t]", r"[^ \t]"),
        "Cntrl" => (r"[\x00-\x1F\x7F]", r"[^\x00-\x1F\x7F]"),
        "XDigit" => ("[0-9a-fA-F]", "[^0-9a-fA-F]"),
        "Space" => (r"[ \t\n\x0B\f\r]", r"[^ \t\n\x0B\f\r]"),
        _ => return None,
    })
}

/// Translates a Java replacement string (`$n`, `${name}`, `\x`) to the `regex` crate syntax. A group number takes as many
/// digits as still name an existing group, like `Matcher.appendReplacement`.
fn translate_replacement(java: &str, group_count: usize) -> String {
    let chars: Vec<char> = java.chars().collect();
    let mut out = String::with_capacity(java.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 1;
            let lit = *chars.get(i).unwrap_or_else(|| panic!("IllegalArgumentException: character to be escaped is missing"));
            if lit == '$' {
                out.push_str("$$");
            } else {
                out.push(lit);
            }
            i += 1;
        } else if c == '$' {
            i += 1;
            let Some(&n) = chars.get(i) else { panic!("IllegalArgumentException: Illegal group reference: group index is missing") };
            if n == '{' {
                let close = chars[i..].iter().position(|&x| x == '}').unwrap_or_else(|| panic!("IllegalArgumentException: named capturing group is missing trailing '}}'"));
                let name: String = chars[i + 1..i + close].iter().collect();
                out.push_str(&format!("${{{name}}}"));
                i += close + 1;
            } else {
                let mut group = n.to_digit(10).unwrap_or_else(|| panic!("IllegalArgumentException: Illegal group reference")) as usize;
                if group > group_count {
                    panic!("IndexOutOfBoundsException: No group {group}");
                }
                i += 1;
                while let Some(d) = chars.get(i).and_then(|d| d.to_digit(10)) {
                    let next = group * 10 + d as usize;
                    if next > group_count {
                        break;
                    }
                    group = next;
                    i += 1;
                }
                out.push_str(&format!("${{{group}}}"));
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}
