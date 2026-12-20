//! `java.nio.charset` subset used by the readers/writers of `arc.files.Fi`: UTF-8, ISO-8859-1,
//! US-ASCII and UTF-16 (BE/LE). Decoding replaces malformed input with U+FFFD and encoding replaces
//! unmappable characters with `?`, like `InputStreamReader`/`OutputStreamWriter`.

use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    Utf8,
    Iso8859_1,
    UsAscii,
    Utf16Be,
    Utf16Le,
}

impl Charset {
    /// `Charset.forName(name)`; `Err` is an `UnsupportedEncodingException`.
    pub fn for_name(name: &str) -> io::Result<Charset> {
        match name.to_ascii_uppercase().replace('_', "-").as_str() {
            "UTF-8" | "UTF8" => Ok(Charset::Utf8),
            "ISO-8859-1" | "ISO8859-1" | "LATIN1" | "ISO-LATIN-1" => Ok(Charset::Iso8859_1),
            "US-ASCII" | "ASCII" => Ok(Charset::UsAscii),
            "UTF-16BE" | "UTF-16" => Ok(Charset::Utf16Be),
            "UTF-16LE" => Ok(Charset::Utf16Le),
            _ => Err(io::Error::other(format!("UnsupportedEncodingException: {name}"))),
        }
    }

    /// Decodes bytes into a string.
    pub fn decode(self, bytes: &[u8]) -> String {
        match self {
            Charset::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
            Charset::Iso8859_1 => bytes.iter().map(|&b| b as char).collect(),
            Charset::UsAscii => bytes.iter().map(|&b| if b < 128 { b as char } else { '\u{FFFD}' }).collect(),
            Charset::Utf16Be | Charset::Utf16Le => {
                let units: Vec<u16> = bytes
                    .chunks(2)
                    .map(|c| {
                        if c.len() < 2 {
                            0xFFFD
                        } else if self == Charset::Utf16Be {
                            u16::from_be_bytes([c[0], c[1]])
                        } else {
                            u16::from_le_bytes([c[0], c[1]])
                        }
                    })
                    .collect();
                String::from_utf16_lossy(&units)
            }
        }
    }

    /// Encodes a string into bytes.
    pub fn encode(self, s: &str) -> Vec<u8> {
        match self {
            Charset::Utf8 => s.as_bytes().to_vec(),
            Charset::Iso8859_1 => s.encode_utf16().map(|c| if c < 256 { c as u8 } else { b'?' }).collect(),
            Charset::UsAscii => s.encode_utf16().map(|c| if c < 128 { c as u8 } else { b'?' }).collect(),
            Charset::Utf16Be => s.encode_utf16().flat_map(|c| c.to_be_bytes()).collect(),
            Charset::Utf16Le => s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect(),
        }
    }
}
