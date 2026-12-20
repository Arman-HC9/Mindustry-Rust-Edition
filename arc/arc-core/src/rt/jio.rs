//! `java.io` data streams: `DataInput`/`DataOutput` (big-endian, modified UTF-8), the
//! `DataInputStream`/`DataOutputStream` wrappers and the byte array streams.
//!
//! Java `IOException`s are `std::io::Error`s; `exception_text` gives the Java `toString()` of the
//! equivalent exception (`java.io.EOFException`, `java.io.UTFDataFormatException: ...`).
//! Note: a Rust `String` cannot hold unpaired UTF-16 surrogates; `read_utf` replaces them with U+FFFD.

use std::io::{self, Read, Write};

use super::java::{double_to_long_bits, float_to_int_bits};

/// `new UTFDataFormatException(msg)`
pub fn utf_error(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("UTFDataFormatException: {msg}"))
}

/// `new EOFException()`
pub fn eof_error() -> io::Error {
    io::Error::new(io::ErrorKind::UnexpectedEof, "EOFException")
}

/// The Java `toString()` of the exception corresponding to an I/O error.
pub fn exception_text(e: &io::Error) -> String {
    let msg = e.to_string();
    if e.kind() == io::ErrorKind::UnexpectedEof {
        return "java.io.EOFException".into();
    }
    if let Some(rest) = msg.strip_prefix("UTFDataFormatException: ") {
        return format!("java.io.UTFDataFormatException: {rest}");
    }
    if let Some((name, rest)) = msg.split_once(": ") {
        if name.ends_with("Exception") && !name.contains(' ') {
            return format!("java.io.{name}: {rest}");
        }
    }
    format!("java.io.IOException: {msg}")
}

/// Decodes `utflen` bytes of modified UTF-8 exactly like `DataInputStream.readUTF`.
pub fn decode_modified_utf8(bytearr: &[u8]) -> io::Result<String> {
    let utflen = bytearr.len();
    let mut chararr: Vec<u16> = Vec::with_capacity(utflen);
    let mut count = 0usize;
    while count < utflen {
        let c = bytearr[count] as u16;
        if c > 127 {
            break;
        }
        count += 1;
        chararr.push(c);
    }
    while count < utflen {
        let c = bytearr[count] as i32;
        match c >> 4 {
            0..=7 => {
                // 0xxxxxxx
                count += 1;
                chararr.push(c as u16);
            }
            12 | 13 => {
                // 110x xxxx   10xx xxxx
                count += 2;
                if count > utflen {
                    return Err(utf_error("malformed input: partial character at end".into()));
                }
                let char2 = bytearr[count - 1] as i32;
                if (char2 & 0xC0) != 0x80 {
                    return Err(utf_error(format!("malformed input around byte {count}")));
                }
                chararr.push((((c & 0x1F) << 6) | (char2 & 0x3F)) as u16);
            }
            14 => {
                // 1110 xxxx  10xx xxxx  10xx xxxx
                count += 3;
                if count > utflen {
                    return Err(utf_error("malformed input: partial character at end".into()));
                }
                let char2 = bytearr[count - 2] as i32;
                let char3 = bytearr[count - 1] as i32;
                if ((char2 & 0xC0) != 0x80) || ((char3 & 0xC0) != 0x80) {
                    return Err(utf_error(format!("malformed input around byte {}", count - 1)));
                }
                chararr.push((((c & 0x0F) << 12) | ((char2 & 0x3F) << 6) | (char3 & 0x3F)) as u16);
            }
            _ => {
                // 10xx xxxx,  1111 xxxx
                return Err(utf_error(format!("malformed input around byte {count}")));
            }
        }
    }
    Ok(String::from_utf16_lossy(&chararr))
}

/// Encodes like `DataOutputStream.writeUTF`: 2-byte length then modified UTF-8.
pub fn encode_modified_utf8(s: &str) -> io::Result<Vec<u8>> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let strlen = units.len();
    let mut utflen = strlen;
    for &c in &units {
        if c >= 0x80 || c == 0 {
            utflen += if c >= 0x800 { 2 } else { 1 };
        }
    }
    if utflen > 65535 {
        return Err(utf_error(format!("encoded string too long: {utflen} bytes")));
    }
    let mut bytearr = Vec::with_capacity(utflen + 2);
    bytearr.push((utflen >> 8) as u8);
    bytearr.push(utflen as u8);
    for &c in &units {
        if c < 0x80 && c != 0 {
            bytearr.push(c as u8);
        } else if c >= 0x800 {
            bytearr.push((0xE0 | ((c >> 12) & 0x0F)) as u8);
            bytearr.push((0x80 | ((c >> 6) & 0x3F)) as u8);
            bytearr.push((0x80 | (c & 0x3F)) as u8);
        } else {
            bytearr.push((0xC0 | ((c >> 6) & 0x1F)) as u8);
            bytearr.push((0x80 | (c & 0x3F)) as u8);
        }
    }
    Ok(bytearr)
}

/// `java.io.DataInput`. Defaults are big-endian on top of `read_fully`, like `DataInputStream`.
pub trait DataInput {
    /// `readFully(byte[] b)`: EOF is an error.
    fn read_fully(&mut self, b: &mut [u8]) -> io::Result<()>;

    /// `skipBytes(int n)`: skips up to `n` bytes, returns how many were skipped.
    fn skip_bytes(&mut self, n: i32) -> io::Result<i32>;

    /// `InputStream.read()` if this input is an `InputStream`, else -1 (used by `Reads.checkEOF`).
    fn read_stream_byte(&mut self) -> io::Result<i32> {
        Ok(-1)
    }

    fn read_boolean(&mut self) -> io::Result<bool> {
        Ok(self.read_unsigned_byte()? != 0)
    }

    fn read_byte(&mut self) -> io::Result<i8> {
        Ok(self.read_unsigned_byte()? as u8 as i8)
    }

    fn read_unsigned_byte(&mut self) -> io::Result<i32> {
        let mut b = [0u8; 1];
        self.read_fully(&mut b)?;
        Ok(b[0] as i32)
    }

    fn read_short(&mut self) -> io::Result<i16> {
        let mut b = [0u8; 2];
        self.read_fully(&mut b)?;
        Ok(i16::from_be_bytes(b))
    }

    fn read_unsigned_short(&mut self) -> io::Result<i32> {
        Ok(self.read_short()? as u16 as i32)
    }

    fn read_char(&mut self) -> io::Result<u16> {
        Ok(self.read_short()? as u16)
    }

    fn read_int(&mut self) -> io::Result<i32> {
        let mut b = [0u8; 4];
        self.read_fully(&mut b)?;
        Ok(i32::from_be_bytes(b))
    }

    fn read_long(&mut self) -> io::Result<i64> {
        let mut b = [0u8; 8];
        self.read_fully(&mut b)?;
        Ok(i64::from_be_bytes(b))
    }

    fn read_float(&mut self) -> io::Result<f32> {
        Ok(f32::from_bits(self.read_int()? as u32))
    }

    fn read_double(&mut self) -> io::Result<f64> {
        Ok(f64::from_bits(self.read_long()? as u64))
    }

    /// `readUTF()`
    fn read_utf(&mut self) -> io::Result<String> {
        let utflen = self.read_unsigned_short()? as usize;
        let mut bytes = vec![0u8; utflen];
        self.read_fully(&mut bytes)?;
        decode_modified_utf8(&bytes)
    }
}

/// `java.io.DataOutput`. Defaults are big-endian on top of `write_bytes`, like `DataOutputStream`.
pub trait DataOutput {
    /// `write(byte[] b, int off, int len)`
    fn write_bytes(&mut self, b: &[u8]) -> io::Result<()>;

    /// `write(int b)`
    fn write(&mut self, b: i32) -> io::Result<()> {
        self.write_bytes(&[b as u8])
    }

    fn write_boolean(&mut self, v: bool) -> io::Result<()> {
        self.write(if v { 1 } else { 0 })
    }

    fn write_byte(&mut self, v: i32) -> io::Result<()> {
        self.write(v)
    }

    fn write_short(&mut self, v: i32) -> io::Result<()> {
        self.write_bytes(&(v as i16).to_be_bytes())
    }

    fn write_char(&mut self, v: i32) -> io::Result<()> {
        self.write_bytes(&(v as u16).to_be_bytes())
    }

    fn write_int(&mut self, v: i32) -> io::Result<()> {
        self.write_bytes(&v.to_be_bytes())
    }

    fn write_long(&mut self, v: i64) -> io::Result<()> {
        self.write_bytes(&v.to_be_bytes())
    }

    /// `DataOutputStream.writeFloat` uses `floatToIntBits` (NaN canonicalized).
    fn write_float(&mut self, v: f32) -> io::Result<()> {
        self.write_int(float_to_int_bits(v))
    }

    /// `DataOutputStream.writeDouble` uses `doubleToLongBits` (NaN canonicalized).
    fn write_double(&mut self, v: f64) -> io::Result<()> {
        self.write_long(double_to_long_bits(v))
    }

    /// `writeBytes(String s)`: the low byte of each UTF-16 unit.
    fn write_string_bytes(&mut self, s: &str) -> io::Result<()> {
        let b: Vec<u8> = s.encode_utf16().map(|c| c as u8).collect();
        self.write_bytes(&b)
    }

    /// `writeChars(String s)`
    fn write_chars(&mut self, s: &str) -> io::Result<()> {
        let mut b = Vec::new();
        for c in s.encode_utf16() {
            b.extend_from_slice(&c.to_be_bytes());
        }
        self.write_bytes(&b)
    }

    /// `writeUTF(String s)`
    fn write_utf(&mut self, s: &str) -> io::Result<()> {
        let b = encode_modified_utf8(s)?;
        self.write_bytes(&b)
    }

    /// `Closeable.close()` if the output is closeable (flushes streams); no-op otherwise.
    fn close(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<T: DataInput + ?Sized> DataInput for &mut T {
    fn read_fully(&mut self, b: &mut [u8]) -> io::Result<()> {
        (**self).read_fully(b)
    }
    fn skip_bytes(&mut self, n: i32) -> io::Result<i32> {
        (**self).skip_bytes(n)
    }
    fn read_stream_byte(&mut self) -> io::Result<i32> {
        (**self).read_stream_byte()
    }
    fn read_boolean(&mut self) -> io::Result<bool> {
        (**self).read_boolean()
    }
    fn read_byte(&mut self) -> io::Result<i8> {
        (**self).read_byte()
    }
    fn read_unsigned_byte(&mut self) -> io::Result<i32> {
        (**self).read_unsigned_byte()
    }
    fn read_short(&mut self) -> io::Result<i16> {
        (**self).read_short()
    }
    fn read_unsigned_short(&mut self) -> io::Result<i32> {
        (**self).read_unsigned_short()
    }
    fn read_char(&mut self) -> io::Result<u16> {
        (**self).read_char()
    }
    fn read_int(&mut self) -> io::Result<i32> {
        (**self).read_int()
    }
    fn read_long(&mut self) -> io::Result<i64> {
        (**self).read_long()
    }
    fn read_float(&mut self) -> io::Result<f32> {
        (**self).read_float()
    }
    fn read_double(&mut self) -> io::Result<f64> {
        (**self).read_double()
    }
    fn read_utf(&mut self) -> io::Result<String> {
        (**self).read_utf()
    }
}

impl<T: DataOutput + ?Sized> DataOutput for &mut T {
    fn write_bytes(&mut self, b: &[u8]) -> io::Result<()> {
        (**self).write_bytes(b)
    }
    fn write(&mut self, b: i32) -> io::Result<()> {
        (**self).write(b)
    }
    fn write_boolean(&mut self, v: bool) -> io::Result<()> {
        (**self).write_boolean(v)
    }
    fn write_byte(&mut self, v: i32) -> io::Result<()> {
        (**self).write_byte(v)
    }
    fn write_short(&mut self, v: i32) -> io::Result<()> {
        (**self).write_short(v)
    }
    fn write_char(&mut self, v: i32) -> io::Result<()> {
        (**self).write_char(v)
    }
    fn write_int(&mut self, v: i32) -> io::Result<()> {
        (**self).write_int(v)
    }
    fn write_long(&mut self, v: i64) -> io::Result<()> {
        (**self).write_long(v)
    }
    fn write_float(&mut self, v: f32) -> io::Result<()> {
        (**self).write_float(v)
    }
    fn write_double(&mut self, v: f64) -> io::Result<()> {
        (**self).write_double(v)
    }
    fn write_utf(&mut self, s: &str) -> io::Result<()> {
        (**self).write_utf(s)
    }
    fn close(&mut self) -> io::Result<()> {
        (**self).close()
    }
}

/// `java.io.DataInputStream`
pub struct DataInputStream<R: Read> {
    pub input: R,
    /// The byte unread by `readLine` (Java wraps the stream in a `PushbackInputStream`).
    pushback: Option<u8>,
}

impl<R: Read> DataInputStream<R> {
    pub fn new(input: R) -> Self {
        DataInputStream { input, pushback: None }
    }

    pub fn into_inner(self) -> R {
        self.input
    }
}

impl<R: Read> Read for DataInputStream<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if let Some(b) = self.pushback.take() {
            buf[0] = b;
            return Ok(1);
        }
        self.input.read(buf)
    }
}

impl<R: Read> DataInputStream<R> {
    /// `readLine()` (deprecated in Java): bytes as Latin-1 chars up to `\n`, `\r` or `\r\n`; None at end of stream.
    pub fn read_line(&mut self) -> io::Result<Option<String>> {
        let mut line = String::new();
        let mut any = false;
        loop {
            let mut b = [0u8; 1];
            let c = if self.read(&mut b)? == 0 { -1 } else { b[0] as i32 };
            match c {
                -1 => {
                    if !any {
                        return Ok(None);
                    }
                    break;
                }
                10 => break,
                13 => {
                    let c2 = if self.read(&mut b)? == 0 { -1 } else { b[0] as i32 };
                    if c2 != 10 && c2 != -1 {
                        self.pushback = Some(c2 as u8);
                    }
                    break;
                }
                c => {
                    any = true;
                    line.push(char::from(c as u8));
                }
            }
        }
        Ok(Some(line))
    }
}

/// Reads exactly `b.len()` bytes; a short stream is an `EOFException`.
pub fn read_fully_from<R: Read + ?Sized>(r: &mut R, b: &mut [u8]) -> io::Result<()> {
    let mut n = 0;
    while n < b.len() {
        match r.read(&mut b[n..]) {
            Ok(0) => return Err(eof_error()),
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// `InputStream.read()`: the next byte, or -1 at the end of the stream.
pub fn read_byte_from<R: Read + ?Sized>(r: &mut R) -> io::Result<i32> {
    let mut b = [0u8; 1];
    loop {
        match r.read(&mut b) {
            Ok(0) => return Ok(-1),
            Ok(_) => return Ok(b[0] as i32),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// `InputStream.skip(n)` by reading (returns the number of bytes skipped, < n only at EOF).
pub fn skip_from<R: Read + ?Sized>(r: &mut R, n: i64) -> io::Result<i64> {
    let mut buf = [0u8; 2048];
    let mut remaining = n;
    while remaining > 0 {
        let k = remaining.min(buf.len() as i64) as usize;
        let got = r.read(&mut buf[..k])?;
        if got == 0 {
            break;
        }
        remaining -= got as i64;
    }
    Ok(n - remaining.max(0))
}

impl<R: Read> DataInput for DataInputStream<R> {
    fn read_fully(&mut self, b: &mut [u8]) -> io::Result<()> {
        read_fully_from(self, b)
    }

    fn skip_bytes(&mut self, n: i32) -> io::Result<i32> {
        Ok(skip_from(self, n.max(0) as i64)? as i32)
    }

    fn read_stream_byte(&mut self) -> io::Result<i32> {
        read_byte_from(self)
    }
}

/// `java.io.DataOutputStream`
pub struct DataOutputStream<W: Write> {
    pub out: W,
    /// The number of bytes written so far (`size()`).
    pub written: i32,
}

impl<W: Write> DataOutputStream<W> {
    pub fn new(out: W) -> Self {
        DataOutputStream { out, written: 0 }
    }

    /// `size()`: bytes written, saturating at `Integer.MAX_VALUE`.
    pub fn size(&self) -> i32 {
        self.written
    }

    pub fn into_inner(self) -> W {
        self.out
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

impl<W: Write> Write for DataOutputStream<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.out.write_all(buf)?;
        self.written = self.written.saturating_add(buf.len() as i32);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

impl<W: Write> DataOutput for DataOutputStream<W> {
    fn write_bytes(&mut self, b: &[u8]) -> io::Result<()> {
        self.out.write_all(b)?;
        self.written = self.written.saturating_add(b.len() as i32);
        Ok(())
    }

    /// `FilterOutputStream.close()`: flushes (the inner writer is closed when dropped).
    fn close(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

/// `java.io.ByteArrayOutputStream`: `buf` may be longer than `count` (stale bytes beyond).
#[derive(Clone, Debug, Default)]
pub struct ByteArrayOutputStream {
    pub buf: Vec<u8>,
    pub count: i32,
}

impl ByteArrayOutputStream {
    /// `new ByteArrayOutputStream()` (initial capacity 32).
    pub fn new() -> Self {
        Self::with_capacity(32)
    }

    pub fn with_capacity(size: i32) -> Self {
        if size < 0 {
            panic!("IllegalArgumentException: Negative initial size: {size}");
        }
        ByteArrayOutputStream { buf: vec![0; size as usize], count: 0 }
    }

    fn ensure_capacity(&mut self, min_capacity: usize) {
        if min_capacity > self.buf.len() {
            // ArraysSupport.newLength(oldLength, minGrowth, oldLength): grow by max(min, old)
            let old = self.buf.len();
            let new_len = old + std::cmp::max(min_capacity - old, old);
            self.buf.resize(new_len, 0);
        }
    }

    /// `write(int b)`
    pub fn write_byte(&mut self, b: i32) {
        self.ensure_capacity(self.count as usize + 1);
        self.buf[self.count as usize] = b as u8;
        self.count += 1;
    }

    /// `write(byte[] b, int off, int len)`
    pub fn write_slice(&mut self, b: &[u8]) {
        let c = self.count as usize;
        self.ensure_capacity(c + b.len());
        self.buf[c..c + b.len()].copy_from_slice(b);
        self.count += b.len() as i32;
    }

    pub fn reset(&mut self) {
        self.count = 0;
    }

    pub fn size(&self) -> i32 {
        self.count
    }

    /// `toByteArray()`
    pub fn to_byte_array(&self) -> Vec<u8> {
        self.buf[..self.count as usize].to_vec()
    }

    /// The written bytes, without copying.
    pub fn as_slice(&self) -> &[u8] {
        &self.buf[..self.count as usize]
    }

    /// `writeTo(OutputStream out)`
    pub fn write_to(&self, out: &mut dyn Write) -> io::Result<()> {
        out.write_all(self.as_slice())
    }
}

impl Write for ByteArrayOutputStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// `java.io.ByteArrayInputStream`
#[derive(Clone, Debug, Default)]
pub struct ByteArrayInputStream {
    pub buf: Vec<u8>,
    pub pos: i32,
    pub mark: i32,
    pub count: i32,
}

impl ByteArrayInputStream {
    pub fn new(buf: Vec<u8>) -> Self {
        let count = buf.len() as i32;
        ByteArrayInputStream { buf, pos: 0, mark: 0, count }
    }

    /// `ByteArrayInputStream(byte[] buf, int offset, int length)`
    pub fn with_range(buf: Vec<u8>, offset: i32, length: i32) -> Self {
        let count = std::cmp::min(offset + length, buf.len() as i32);
        ByteArrayInputStream { buf, pos: offset, mark: offset, count }
    }

    /// `read()`
    pub fn read_byte(&mut self) -> i32 {
        if self.pos < self.count {
            let b = self.buf[self.pos as usize] as i32;
            self.pos += 1;
            b
        } else {
            -1
        }
    }

    pub fn available(&self) -> i32 {
        self.count - self.pos
    }

    pub fn skip(&mut self, n: i64) -> i64 {
        let k = std::cmp::max(0, std::cmp::min((self.count - self.pos) as i64, n));
        self.pos += k as i32;
        k
    }

    pub fn set_mark(&mut self) {
        self.mark = self.pos;
    }

    pub fn reset(&mut self) {
        self.pos = self.mark;
    }
}

impl Read for ByteArrayInputStream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.count {
            return Ok(0);
        }
        let n = std::cmp::min(out.len(), (self.count - self.pos) as usize);
        let p = self.pos as usize;
        out[..n].copy_from_slice(&self.buf[p..p + n]);
        self.pos += n as i32;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut out = DataOutputStream::new(Vec::new());
        out.write_int(-5).unwrap();
        out.write_utf("héllo\0€").unwrap();
        out.write_float(f32::NAN).unwrap();
        out.write_long(1 << 40).unwrap();
        assert_eq!(out.size(), 4 + 2 + 11 + 4 + 8);
        let bytes = out.into_inner();
        let mut inp = DataInputStream::new(ByteArrayInputStream::new(bytes));
        assert_eq!(inp.read_int().unwrap(), -5);
        assert_eq!(inp.read_utf().unwrap(), "héllo\0€");
        assert_eq!(inp.read_int().unwrap(), 0x7fc00000);
        assert_eq!(inp.read_long().unwrap(), 1 << 40);
        assert_eq!(exception_text(&inp.read_int().unwrap_err()), "java.io.EOFException");
        assert_eq!(inp.read_stream_byte().unwrap(), -1);
    }
}
