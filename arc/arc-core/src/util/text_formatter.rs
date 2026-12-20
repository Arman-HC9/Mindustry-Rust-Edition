// port of: Arc-160.8/arc-core/src/arc/util/TextFormatter.java

//! `TextFormatter` is used by `I18NBundle` to perform argument replacement.
//! @author davebaol

use crate::rt::locale::Locale;
use crate::rt::message_format::{FmtArg, MessageFormat};

pub struct TextFormatter {
    message_format: Option<MessageFormat>,
    buffer: String,
}

impl TextFormatter {
    pub fn new(locale: Locale, use_message_format: bool) -> Self {
        TextFormatter {
            message_format: if use_message_format { Some(MessageFormat::new("", locale)) } else { None },
            buffer: String::new(),
        }
    }

    /// Formats the given `pattern` replacing its placeholders with the actual arguments specified by `args`.
    ///
    /// If this `TextFormatter` has been instantiated with `TextFormatter(locale, true)`
    /// `MessageFormat` is used to process the pattern, meaning that the actual arguments are properly localized with the
    /// locale of this `TextFormatter`.
    ///
    /// On the contrary, if this `TextFormatter` has been instantiated with `TextFormatter(locale, false)`
    /// pattern's placeholders are expected to be in the simplified form {0}, {1}, {2} and so on and
    /// they will be replaced with the corresponding object from `args` converted to a string with `toString()`, so
    /// without taking into account the locale.
    ///
    /// In both cases, there's only one simple escaping rule, i.e. a left curly bracket must be doubled if you want it to be part of
    /// your string.
    ///
    /// It's worth noting that the rules for using single quotes within `MessageFormat` patterns have shown to be somewhat
    /// confusing. In particular, it isn't always obvious to localizers whether single quotes need to be doubled or not. For this
    /// very reason we decided to offer the simpler escaping rule above without limiting the expressive power of message format
    /// patterns. So, if you're used to MessageFormat's syntax, remember that with `TextFormatter` single quotes never need to
    /// be escaped!
    ///
    /// Panics with `IllegalArgumentException` if the pattern is invalid.
    pub fn format(&mut self, pattern: &str, args: &[FmtArg]) -> String {
        if self.message_format.is_some() {
            let escaped = self.replace_escape_chars(pattern);
            let mf = self.message_format.as_mut().unwrap();
            mf.apply_pattern(&escaped);
            return mf.format(args);
        }
        self.simple_format(pattern, args)
    }

    // This code is needed because a simple replacement like
    // pattern.replace("'", "''").replace("{{", "'{'");
    // can't properly manage some special cases.
    // For example, the expected output for {{{{ is {{ but you get {'{ instead.
    // Also this code is optimized since a new string is returned only if something has been replaced.
    fn replace_escape_chars(&mut self, pattern: &str) -> String {
        self.buffer.clear();
        let mut changed = false;
        let p: Vec<char> = pattern.chars().collect();
        let len = p.len();
        let mut i = 0;
        while i < len {
            let ch = p[i];
            if ch == '\'' {
                changed = true;
                self.buffer.push_str("''");
            } else if ch == '{' {
                let mut j = i + 1;
                while j < len && p[j] == '{' {
                    j += 1;
                }
                let mut escaped = (j - i) / 2;
                if escaped > 0 {
                    changed = true;
                    self.buffer.push('\'');
                    loop {
                        self.buffer.push('{');
                        escaped -= 1;
                        if escaped == 0 {
                            break;
                        }
                    }
                    self.buffer.push('\'');
                }
                if (j - i) % 2 != 0 {
                    self.buffer.push('{');
                }
                i = j - 1;
            } else {
                self.buffer.push(ch);
            }
            i += 1;
        }
        if changed {
            self.buffer.clone()
        } else {
            pattern.to_string()
        }
    }

    /// Formats the given `pattern` replacing any placeholder of the form {0}, {1}, {2} and so on with the corresponding
    /// object from `args` converted to a string with `toString()`, so without taking into account the locale.
    ///
    /// This method only implements a small subset of the grammar supported by `java.text.MessageFormat`. Especially,
    /// placeholder are only made up of an index; neither the type nor the style are supported.
    ///
    /// If nothing has been replaced this implementation returns the pattern itself.
    fn simple_format(&mut self, pattern: &str, args: &[FmtArg]) -> String {
        self.buffer.clear();
        let mut changed = false;
        let mut placeholder: i32 = -1;
        let p: Vec<char> = pattern.chars().collect();
        let pattern_length = p.len();
        let mut i = 0;
        while i < pattern_length {
            let ch = p[i];
            if placeholder < 0 {
                // processing constant part
                if ch == '{' {
                    changed = true;
                    if i + 1 < pattern_length && p[i + 1] == '{' {
                        self.buffer.push(ch); // handle escaped '{'
                        i += 1;
                    } else {
                        placeholder = 0; // switch to placeholder part
                    }
                } else {
                    self.buffer.push(ch);
                }
            } else {
                // processing placeholder part
                if ch == '}' {
                    if placeholder as usize >= args.len() {
                        panic!("IllegalArgumentException: Argument index out of bounds: {placeholder}");
                    }
                    if p[i - 1] == '{' {
                        panic!("IllegalArgumentException: Missing argument index after a left curly brace");
                    }
                    // append actual argument ("null" for a null argument)
                    self.buffer.push_str(&args[placeholder as usize].to_java_string());
                    placeholder = -1; // switch to constant part
                } else {
                    if !ch.is_ascii_digit() {
                        panic!("IllegalArgumentException: Unexpected '{ch}' while parsing argument index");
                    }
                    placeholder = placeholder.wrapping_mul(10).wrapping_add(ch as i32 - '0' as i32);
                }
            }
            i += 1;
        }
        if placeholder >= 0 {
            panic!("IllegalArgumentException: Unmatched braces in the pattern.");
        }
        if changed {
            self.buffer.clone()
        } else {
            pattern.to_string()
        }
    }
}
