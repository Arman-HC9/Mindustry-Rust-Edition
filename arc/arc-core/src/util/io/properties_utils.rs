// port of: Arc-160.8/arc-core/src/arc/util/io/PropertiesUtils.java

//! `PropertiesUtils` is a helper class that allows you to load and store key/value pairs of an
//! `ObjectMap<String,String>` with the same line-oriented syntax supported by `java.util.Properties`.
//! (Licensed to the Apache Software Foundation (ASF) under the Apache License, Version 2.0.)
//!
//! Java `Reader`/`Writer` are a `&str` input and a `String` output; text is processed in UTF-16 units.

use crate::rt::java::{char_digit, char_is_whitespace, from_utf16};
use crate::struct_::object_map::ObjectMap;

const NONE: i32 = 0;
const SLASH: i32 = 1;
const UNICODE: i32 = 2;
const CONTINUE: i32 = 3;
const KEY_DONE: i32 = 4;
const IGNORE: i32 = 5;
const LINE_SEPARATOR: &str = "\n";

pub struct PropertiesUtils;

impl PropertiesUtils {
    /// Adds to the specified `ObjectMap` the key/value pairs loaded from the text in a simple
    /// line-oriented format compatible with `java.util.Properties`.
    /// Panics (`IllegalArgumentException`) if a malformed Unicode escape appears in the input.
    pub fn load(properties: &mut ObjectMap<String, String>, reader: &str) {
        let input: Vec<u16> = reader.encode_utf16().collect();
        let mut it = input.into_iter();
        let mut mode = NONE;
        let mut unicode: i32 = 0;
        let mut count = 0;
        let mut buf: Vec<u16> = Vec::with_capacity(40);
        let mut key_length: i32 = -1;
        let mut first_char = true;

        let put = |properties: &mut ObjectMap<String, String>, buf: &[u16], key_length: usize| {
            properties.put(from_utf16(&buf[..key_length]), from_utf16(&buf[key_length..]));
        };

        'outer: while let Some(mut next_char) = it.next() {
            if mode == UNICODE {
                let digit = char_digit(next_char, 16);
                if digit >= 0 {
                    unicode = (unicode << 4) + digit;
                    count += 1;
                    if count < 4 {
                        continue;
                    }
                } else if count <= 4 {
                    panic!("IllegalArgumentException: Invalid Unicode sequence: illegal character");
                }
                mode = NONE;
                buf.push(unicode as u16);
                if next_char != b'\n' as u16 {
                    continue;
                }
            }
            if mode == SLASH {
                mode = NONE;
                match next_char {
                    0x0D => {
                        mode = CONTINUE; // Look for a following \n
                        continue;
                    }
                    0x0A => {
                        mode = IGNORE; // Ignore whitespace on the next line
                        continue;
                    }
                    0x62 => next_char = 0x08,   // 'b'
                    0x66 => next_char = 0x0C,   // 'f'
                    0x6E => next_char = 0x0A,   // 'n'
                    0x72 => next_char = 0x0D,   // 'r'
                    0x74 => next_char = 0x09,   // 't'
                    0x75 => {
                        // 'u'
                        mode = UNICODE;
                        unicode = 0;
                        count = 0;
                        continue;
                    }
                    _ => {}
                }
            } else {
                let mut handled_newline = false;
                match next_char {
                    0x23 | 0x21 => {
                        // '#' | '!'
                        if first_char {
                            for c in it.by_ref() {
                                if c == 0x0D || c == 0x0A {
                                    break;
                                }
                            }
                            continue 'outer;
                        }
                    }
                    0x0A if mode == CONTINUE => {
                        // Part of a \r\n sequence
                        mode = IGNORE; // Ignore whitespace on the next line
                        continue;
                    }
                    0x0A | 0x0D => handled_newline = true,
                    0x5C => {
                        // '\\'
                        if mode == KEY_DONE {
                            key_length = buf.len() as i32;
                        }
                        mode = SLASH;
                        continue;
                    }
                    0x3A | 0x3D => {
                        // ':' | '='
                        if key_length == -1 {
                            // if parsing the key
                            mode = NONE;
                            key_length = buf.len() as i32;
                            continue;
                        }
                    }
                    _ => {}
                }
                if handled_newline {
                    mode = NONE;
                    first_char = true;
                    let offset = buf.len() as i32;
                    if offset > 0 || (offset == 0 && key_length == 0) {
                        if key_length == -1 {
                            key_length = offset;
                        }
                        put(properties, &buf, key_length as usize);
                    }
                    key_length = -1;
                    buf.clear();
                    continue;
                }
                if char_is_whitespace(next_char) {
                    if mode == CONTINUE {
                        mode = IGNORE;
                    }
                    let offset = buf.len() as i32;
                    // if key length == 0 or value length == 0
                    if offset == 0 || offset == key_length || mode == IGNORE {
                        continue;
                    }
                    if key_length == -1 {
                        // if parsing the key
                        mode = KEY_DONE;
                        continue;
                    }
                }
                if mode == IGNORE || mode == CONTINUE {
                    mode = NONE;
                }
            }
            first_char = false;
            if mode == KEY_DONE {
                key_length = buf.len() as i32;
                mode = NONE;
            }
            buf.push(next_char);
        }
        if mode == UNICODE && count <= 4 {
            panic!("IllegalArgumentException: Invalid Unicode sequence: expected format \\uxxxx");
        }
        if key_length == -1 && !buf.is_empty() {
            key_length = buf.len() as i32;
        }
        if key_length >= 0 {
            let key = from_utf16(&buf[..key_length as usize]);
            let mut value = from_utf16(&buf[key_length as usize..]);
            if mode == SLASH {
                value.push('\u{0000}');
            }
            properties.put(key, value);
        }
    }

    /// Writes the key/value pairs of the specified `ObjectMap` to the output in a simple
    /// line-oriented format compatible with `java.util.Properties`.
    ///
    /// Note: as in Java, `date` is passed in the `escapeUnicode` position of `storeImpl`, so no date
    /// line is ever written and `date` enables unicode escapes.
    pub fn store_date(properties: &ObjectMap<String, String>, writer: &mut String, comment: Option<&str>, date: bool) {
        Self::store_impl(properties, writer, comment, false, date);
    }

    /// `store(ObjectMap, Writer, String comment)`
    pub fn store(properties: &ObjectMap<String, String>, writer: &mut String, comment: Option<&str>) {
        Self::store_date(properties, writer, comment, false);
    }

    fn store_impl(properties: &ObjectMap<String, String>, writer: &mut String, comment: Option<&str>, date: bool, escape_unicode: bool) {
        if let Some(comment) = comment {
            Self::write_comment(writer, comment);
        }
        if date {
            // `new Date().toString()` is never reached (see `store_date`).
            writer.push('#');
            writer.push_str(LINE_SEPARATOR);
        }
        let mut sb = String::with_capacity(200);
        for (key, value) in properties.entries() {
            Self::dump_string(&mut sb, key, true, escape_unicode);
            sb.push('=');
            Self::dump_string(&mut sb, value, false, escape_unicode);
            writer.push_str(LINE_SEPARATOR);
            writer.push_str(&sb);
            sb.clear();
        }
    }

    fn dump_string(out_buffer: &mut String, string: &str, escape_space: bool, escape_unicode: bool) {
        let units: Vec<u16> = string.encode_utf16().collect();
        let mut pending: Vec<u16> = Vec::new();
        let flush = |out: &mut String, pending: &mut Vec<u16>| {
            if !pending.is_empty() {
                out.push_str(&from_utf16(pending));
                pending.clear();
            }
        };
        for (i, &ch) in units.iter().enumerate() {
            // Handle common case first
            if ch > 61 && ch < 127 {
                if ch == b'\\' as u16 {
                    flush(out_buffer, &mut pending);
                    out_buffer.push_str("\\\\");
                } else {
                    pending.push(ch);
                }
                continue;
            }
            match ch {
                0x20 => {
                    flush(out_buffer, &mut pending);
                    if i == 0 || escape_space {
                        out_buffer.push_str("\\ ");
                    } else {
                        out_buffer.push(' ');
                    }
                }
                0x0A => {
                    flush(out_buffer, &mut pending);
                    out_buffer.push_str("\\n");
                }
                0x0D => {
                    flush(out_buffer, &mut pending);
                    out_buffer.push_str("\\r");
                }
                0x09 => {
                    flush(out_buffer, &mut pending);
                    out_buffer.push_str("\\t");
                }
                0x0C => {
                    flush(out_buffer, &mut pending);
                    out_buffer.push_str("\\f");
                }
                0x3D | 0x3A | 0x23 | 0x21 => {
                    flush(out_buffer, &mut pending);
                    out_buffer.push('\\');
                    out_buffer.push(ch as u8 as char);
                }
                _ => {
                    if (!(0x0020..=0x007e).contains(&ch)) & escape_unicode {
                        flush(out_buffer, &mut pending);
                        out_buffer.push_str(&format!("\\u{:04x}", ch));
                    } else {
                        pending.push(ch);
                    }
                }
            }
        }
        flush(out_buffer, &mut pending);
    }

    fn write_comment(writer: &mut String, comment: &str) {
        writer.push('#');
        let units: Vec<u16> = comment.encode_utf16().collect();
        let len = units.len();
        let mut cur_index = 0;
        let mut last_index = 0;
        while cur_index < len {
            let c = units[cur_index];
            if c > 0x00ff || c == 0x0A || c == 0x0D {
                if last_index != cur_index {
                    writer.push_str(&from_utf16(&units[last_index..cur_index]));
                }
                if c > 0x00ff {
                    writer.push_str(&format!("\\u{:04x}", c));
                } else {
                    writer.push_str(LINE_SEPARATOR);
                    if c == 0x0D && cur_index != len - 1 && units[cur_index + 1] == 0x0A {
                        cur_index += 1;
                    }
                    if cur_index == len - 1 || (units[cur_index + 1] != b'#' as u16 && units[cur_index + 1] != b'!' as u16) {
                        writer.push('#');
                    }
                }
                last_index = cur_index + 1;
            }
            cur_index += 1;
        }
        if last_index != cur_index {
            writer.push_str(&from_utf16(&units[last_index..cur_index]));
        }
        writer.push_str(LINE_SEPARATOR);
    }
}
