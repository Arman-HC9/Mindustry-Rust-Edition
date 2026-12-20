// port of: Arc-160.8/arc-core/src/arc/util/serialization/Base64Coder.java

//! A Base64 encoder/decoder.
//!
//! This class is used to encode and decode data in Base64 format as described in RFC 1521.
//! Author: Christian d'Heureuse, Inventec Informatik AG, Zurich, Switzerland.
//!
//! Java `char[]` results are `String`s here (they only hold ASCII); `char[]` inputs are `&[u16]`.

use std::sync::LazyLock;

pub static REGULAR_MAP: LazyLock<CharMap> = LazyLock::new(|| CharMap::new(b'+', b'/'));
pub static URLSAFE_MAP: LazyLock<CharMap> = LazyLock::new(|| CharMap::new(b'-', b'_'));

/// The line separator string of the operating system.
const SYSTEM_LINE_SEPARATOR: &str = "\n";

fn illegal_argument(msg: &str) -> ! {
    if msg.is_empty() {
        panic!("IllegalArgumentException");
    }
    panic!("IllegalArgumentException: {msg}")
}

pub struct Base64Coder;

impl Base64Coder {
    /// Encodes a string into Base64 format. No blanks or line breaks are inserted.
    pub fn encode_string(s: &str) -> String {
        Self::encode_string_urlsafe(s, false)
    }

    /// `encodeString(String s, boolean useUrlsafeEncoding)`
    pub fn encode_string_urlsafe(s: &str, use_urlsafe_encoding: bool) -> String {
        let map = if use_urlsafe_encoding { &URLSAFE_MAP.encoding_map } else { &REGULAR_MAP.encoding_map };
        Self::encode_range(s.as_bytes(), 0, s.len() as i32, map)
    }

    /// Encodes a byte array into Base 64 format and breaks the output into lines of 76 characters.
    pub fn encode_lines(input: &[u8]) -> String {
        Self::encode_lines_full(input, 0, input.len() as i32, 76, SYSTEM_LINE_SEPARATOR, &REGULAR_MAP.encoding_map)
    }

    /// `encodeLines(byte[] in, int iOff, int iLen, int lineLen, String lineSeparator, char[] charMap)`
    pub fn encode_lines_full(input: &[u8], i_off: i32, i_len: i32, line_len: i32, line_separator: &str, char_map: &[u8; 64]) -> String {
        let block_len = (line_len * 3) / 4;
        if block_len <= 0 {
            illegal_argument("");
        }
        let lines = (i_len + block_len - 1) / block_len;
        let buf_len = ((i_len + 2) / 3) * 4 + lines * line_separator.len() as i32;
        let mut buf = String::with_capacity(buf_len.max(0) as usize);
        let mut ip = 0;
        while ip < i_len {
            let l = (i_len - ip).min(block_len);
            buf.push_str(&Self::encode_range(input, i_off + ip, l, char_map));
            buf.push_str(line_separator);
            ip += l;
        }
        buf
    }

    /// Encodes a byte array into Base64 format. No blanks or line breaks are inserted in the output.
    pub fn encode(input: &[u8]) -> String {
        Self::encode_range(input, 0, input.len() as i32, &REGULAR_MAP.encoding_map)
    }

    /// `encode(byte[] in, boolean urlSafe)`
    pub fn encode_urlsafe(input: &[u8], url_safe: bool) -> String {
        let map = if url_safe { &URLSAFE_MAP.encoding_map } else { &REGULAR_MAP.encoding_map };
        Self::encode_range(input, 0, input.len() as i32, map)
    }

    /// `encode(byte[] in, CharMap charMap)` / `encode(byte[] in, char[] charMap)`
    pub fn encode_map(input: &[u8], char_map: &[u8; 64]) -> String {
        Self::encode_range(input, 0, input.len() as i32, char_map)
    }

    /// `encode(byte[] in, int iLen)`
    pub fn encode_len(input: &[u8], i_len: i32) -> String {
        Self::encode_range(input, 0, i_len, &REGULAR_MAP.encoding_map)
    }

    /// `encode(byte[] in, int iOff, int iLen, char[] charMap)`: encodes `iLen` bytes from `iOff`.
    pub fn encode_range(input: &[u8], i_off: i32, i_len: i32, char_map: &[u8; 64]) -> String {
        let o_data_len = (i_len * 4 + 2) / 3; // output length without padding
        let o_len = ((i_len + 2) / 3) * 4; // output length including padding
        let mut out = vec![0u8; o_len.max(0) as usize];
        let mut ip = i_off as usize;
        let i_end = (i_off + i_len) as usize;
        let mut op = 0usize;
        while ip < i_end {
            let i0 = input[ip] as i32;
            ip += 1;
            let i1 = if ip < i_end {
                ip += 1;
                input[ip - 1] as i32
            } else {
                0
            };
            let i2 = if ip < i_end {
                ip += 1;
                input[ip - 1] as i32
            } else {
                0
            };
            let o0 = i0 >> 2;
            let o1 = ((i0 & 3) << 4) | (i1 >> 4);
            let o2 = ((i1 & 0xf) << 2) | (i2 >> 6);
            let o3 = i2 & 0x3F;
            out[op] = char_map[o0 as usize];
            op += 1;
            out[op] = char_map[o1 as usize];
            op += 1;
            out[op] = if (op as i32) < o_data_len { char_map[o2 as usize] } else { b'=' };
            op += 1;
            out[op] = if (op as i32) < o_data_len { char_map[o3 as usize] } else { b'=' };
            op += 1;
        }
        String::from_utf8(out).expect("base64 output is ASCII")
    }

    /// Decodes a string from Base64 format. No blanks or line breaks are allowed within the Base64 encoded input data.
    pub fn decode_string(s: &str) -> String {
        Self::decode_string_urlsafe(s, false)
    }

    /// `decodeString(String s, boolean useUrlSafeEncoding)`: the bytes are decoded as UTF-8 (`new String(byte[])`).
    pub fn decode_string_urlsafe(s: &str, use_url_safe_encoding: bool) -> String {
        let map = if use_url_safe_encoding { &URLSAFE_MAP.decoding_map } else { &REGULAR_MAP.decoding_map };
        let chars: Vec<u16> = s.encode_utf16().collect();
        String::from_utf8_lossy(&Self::decode_range(&chars, 0, chars.len() as i32, map)).into_owned()
    }

    /// Decodes a byte array from Base64 format and ignores line separators, tabs and blanks.
    pub fn decode_lines(s: &str) -> Vec<u8> {
        Self::decode_lines_map(s, &REGULAR_MAP.decoding_map)
    }

    /// `decodeLines(String s, byte[] inverseCharMap)`
    pub fn decode_lines_map(s: &str, inverse_char_map: &[i8; 128]) -> Vec<u8> {
        let buf: Vec<u16> = s.encode_utf16().filter(|&c| c != 0x20 && c != 0x0D && c != 0x0A && c != 0x09).collect();
        Self::decode_range(&buf, 0, buf.len() as i32, inverse_char_map)
    }

    /// Decodes a byte array from Base64 format. No blanks or line breaks are allowed within the Base64 encoded input data.
    pub fn decode(s: &str) -> Vec<u8> {
        let chars: Vec<u16> = s.encode_utf16().collect();
        Self::decode_range(&chars, 0, chars.len() as i32, &REGULAR_MAP.decoding_map)
    }

    /// `decode(String s, CharMap inverseCharMap)`
    pub fn decode_map(s: &str, inverse_char_map: &[i8; 128]) -> Vec<u8> {
        let chars: Vec<u16> = s.encode_utf16().collect();
        Self::decode_range(&chars, 0, chars.len() as i32, inverse_char_map)
    }

    /// `decode(char[] in)`
    pub fn decode_chars(input: &[u16]) -> Vec<u8> {
        Self::decode_range(input, 0, input.len() as i32, &REGULAR_MAP.decoding_map)
    }

    /// `decode(char[] in, int iOff, int iLen, byte[] inverseCharMap)`
    /// @throws IllegalArgumentException If the input is not valid Base64 encoded data.
    pub fn decode_range(input: &[u16], i_off: i32, mut i_len: i32, inverse_char_map: &[i8; 128]) -> Vec<u8> {
        if i_len % 4 != 0 {
            illegal_argument("Length of Base64 encoded input string is not a multiple of 4.");
        }
        while i_len > 0 && input[(i_off + i_len - 1) as usize] == b'=' as u16 {
            i_len -= 1;
        }
        let o_len = ((i_len * 3) / 4) as usize;
        let mut out = vec![0u8; o_len];
        let mut ip = i_off as usize;
        let i_end = (i_off + i_len) as usize;
        let mut op = 0usize;
        while ip < i_end {
            let i0 = input[ip] as usize;
            // (Java reads in[ip++] unconditionally: past the end this is ArrayIndexOutOfBounds)
            let i1 = input[ip + 1] as usize;
            ip += 2;
            let i2 = if ip < i_end {
                ip += 1;
                input[ip - 1] as usize
            } else {
                b'A' as usize
            };
            let i3 = if ip < i_end {
                ip += 1;
                input[ip - 1] as usize
            } else {
                b'A' as usize
            };
            if i0 > 127 || i1 > 127 || i2 > 127 || i3 > 127 {
                illegal_argument("Illegal character in Base64 encoded data.");
            }
            let b0 = inverse_char_map[i0] as i32;
            let b1 = inverse_char_map[i1] as i32;
            let b2 = inverse_char_map[i2] as i32;
            let b3 = inverse_char_map[i3] as i32;
            if b0 < 0 || b1 < 0 || b2 < 0 || b3 < 0 {
                illegal_argument("Illegal character in Base64 encoded data.");
            }
            let o0 = (b0 << 2) | (b1 >> 4);
            let o1 = ((b1 & 0xf) << 4) | (b2 >> 2);
            let o2 = ((b2 & 3) << 6) | b3;
            out[op] = o0 as u8;
            op += 1;
            if op < o_len {
                out[op] = o1 as u8;
                op += 1;
            }
            if op < o_len {
                out[op] = o2 as u8;
                op += 1;
            }
        }
        out
    }
}

pub struct CharMap {
    pub encoding_map: [u8; 64],
    pub decoding_map: [i8; 128],
}

impl CharMap {
    pub fn new(char63: u8, char64: u8) -> Self {
        let mut encoding_map = [0u8; 64];
        let mut i = 0;
        for c in (b'A'..=b'Z').chain(b'a'..=b'z').chain(b'0'..=b'9') {
            encoding_map[i] = c;
            i += 1;
        }
        encoding_map[i] = char63;
        encoding_map[i + 1] = char64;
        let mut decoding_map = [-1i8; 128];
        for (i, &c) in encoding_map.iter().enumerate() {
            decoding_map[c as usize] = i as i8;
        }
        CharMap { encoding_map, decoding_map }
    }

    pub fn get_decoding_map(&self) -> &[i8; 128] {
        &self.decoding_map
    }

    pub fn get_encoding_map(&self) -> &[u8; 64] {
        &self.encoding_map
    }
}
