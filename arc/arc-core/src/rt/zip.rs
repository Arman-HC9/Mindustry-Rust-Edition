//! `java.util.zip` compression streams with Java's exact buffering and flush behavior
//! (backed by zlib-rs through flate2, which produces the same bytes as zlib).
//!
//! `DeflaterOutputStream.flush()` does *not* flush the compressor (Java's default `syncFlush =
//! false`), unlike flate2's writers, and the buffer sizes are Java's.
//!
//! Compressed bytes are *not* expected to be identical to Java's: the JVM uses the platform zlib
//! (e.g. zlib-ng on some Linux distributions), so even Java's output varies between machines.
//! Compatibility means valid, interoperable zlib streams (checked by the ZipOracle test).

use std::io::{self, Read, Write};

use flate2::{Compress, Compression, Decompress, FlushCompress, FlushDecompress, Status};

use super::jio::read_byte_from;

/// `Deflater.DEFAULT_COMPRESSION`
pub const DEFAULT_COMPRESSION: i32 = -1;
pub const BEST_SPEED: i32 = 1;
pub const BEST_COMPRESSION: i32 = 9;
pub const NO_FLUSH: i32 = 0;
pub const SYNC_FLUSH: i32 = 2;
pub const FULL_FLUSH: i32 = 3;

fn level_of(level: i32) -> Compression {
    if level == DEFAULT_COMPRESSION { Compression::new(6) } else { Compression::new(level as u32) }
}

/// `java.util.zip.Deflater`
pub struct Deflater {
    compress: Compress,
    level: i32,
    nowrap: bool,
    input: Vec<u8>,
    input_pos: usize,
    finish: bool,
    finished: bool,
}

impl Default for Deflater {
    fn default() -> Self {
        Self::new()
    }
}

impl Deflater {
    /// `new Deflater()`: default level, zlib wrapper.
    pub fn new() -> Self {
        Self::with_level(DEFAULT_COMPRESSION, false)
    }

    /// `new Deflater(int level, boolean nowrap)`
    pub fn with_level(level: i32, nowrap: bool) -> Self {
        Deflater {
            compress: Compress::new(level_of(level), !nowrap),
            level,
            nowrap,
            input: Vec::new(),
            input_pos: 0,
            finish: false,
            finished: false,
        }
    }

    /// `setInput(byte[] input, int off, int len)` (the bytes are copied).
    pub fn set_input(&mut self, input: &[u8]) {
        self.input.clear();
        self.input.extend_from_slice(input);
        self.input_pos = 0;
    }

    /// `setLevel(int level)`: applies to the next input (like Java, the stream is not reset).
    pub fn set_level(&mut self, level: i32) {
        if self.level != level {
            self.level = level;
            // flate2 only supports changing the level through a fresh stream when nothing was written yet.
            if self.compress.total_in() == 0 {
                self.compress = Compress::new(level_of(level), !self.nowrap);
            }
        }
    }

    /// `needsInput()`
    pub fn needs_input(&self) -> bool {
        self.input_pos >= self.input.len()
    }

    /// `finish()`
    pub fn finish(&mut self) {
        self.finish = true;
    }

    /// `finished()`
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// `deflate(byte[] b)` with `NO_FLUSH` (or finishing if `finish()` was called).
    pub fn deflate(&mut self, out: &mut [u8]) -> i32 {
        self.deflate_flush(out, NO_FLUSH)
    }

    /// `deflate(byte[] b, int off, int len, int flush)`
    pub fn deflate_flush(&mut self, out: &mut [u8], flush: i32) -> i32 {
        if self.finished {
            return 0;
        }
        let mode = if self.finish {
            FlushCompress::Finish
        } else {
            match flush {
                SYNC_FLUSH => FlushCompress::Sync,
                FULL_FLUSH => FlushCompress::Full,
                _ => FlushCompress::None,
            }
        };
        let before_in = self.compress.total_in();
        let before_out = self.compress.total_out();
        let status = self
            .compress
            .compress(&self.input[self.input_pos..], out, mode)
            .unwrap_or_else(|e| panic!("InternalError: {e}"));
        self.input_pos += (self.compress.total_in() - before_in) as usize;
        if status == Status::StreamEnd {
            self.finished = true;
        }
        (self.compress.total_out() - before_out) as i32
    }

    pub fn get_total_in(&self) -> i32 {
        self.compress.total_in() as i32
    }

    pub fn get_total_out(&self) -> i32 {
        self.compress.total_out() as i32
    }

    pub fn get_bytes_read(&self) -> i64 {
        self.compress.total_in() as i64
    }

    pub fn get_bytes_written(&self) -> i64 {
        self.compress.total_out() as i64
    }

    /// `reset()`: a new stream with the same settings.
    pub fn reset(&mut self) {
        self.compress.reset();
        self.input.clear();
        self.input_pos = 0;
        self.finish = false;
        self.finished = false;
    }

    /// `end()`
    pub fn end(&mut self) {
        self.input = Vec::new();
    }
}

/// `java.util.zip.Inflater`
pub struct Inflater {
    decompress: Decompress,
    input: Vec<u8>,
    input_pos: usize,
    finished: bool,
    needs_dict: bool,
}

impl Default for Inflater {
    fn default() -> Self {
        Self::new()
    }
}

impl Inflater {
    /// `new Inflater()`: zlib wrapper.
    pub fn new() -> Self {
        Self::with_nowrap(false)
    }

    /// `new Inflater(boolean nowrap)`
    pub fn with_nowrap(nowrap: bool) -> Self {
        Inflater { decompress: Decompress::new(!nowrap), input: Vec::new(), input_pos: 0, finished: false, needs_dict: false }
    }

    /// `setInput(byte[] input, int off, int len)` (copied).
    pub fn set_input(&mut self, input: &[u8]) {
        self.input.clear();
        self.input.extend_from_slice(input);
        self.input_pos = 0;
    }

    pub fn needs_input(&self) -> bool {
        self.input_pos >= self.input.len()
    }

    pub fn needs_dictionary(&self) -> bool {
        self.needs_dict
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    /// `getRemaining()`: input bytes not consumed yet.
    pub fn get_remaining(&self) -> i32 {
        (self.input.len() - self.input_pos) as i32
    }

    /// `inflate(byte[] b, int off, int len)`; `Err` is a `DataFormatException` message.
    pub fn inflate(&mut self, out: &mut [u8]) -> Result<i32, String> {
        if self.finished || out.is_empty() {
            return Ok(0);
        }
        let before_in = self.decompress.total_in();
        let before_out = self.decompress.total_out();
        let res = self.decompress.decompress(&self.input[self.input_pos..], out, FlushDecompress::None);
        self.input_pos += (self.decompress.total_in() - before_in) as usize;
        match res {
            Ok(Status::StreamEnd) => self.finished = true,
            Ok(_) => {}
            Err(e) => {
                if e.needs_dictionary().is_some() {
                    self.needs_dict = true;
                    return Ok(0);
                }
                return Err(e.message().unwrap_or("invalid data").to_string());
            }
        }
        Ok((self.decompress.total_out() - before_out) as i32)
    }

    pub fn get_total_in(&self) -> i32 {
        self.decompress.total_in() as i32
    }

    pub fn get_total_out(&self) -> i32 {
        self.decompress.total_out() as i32
    }

    pub fn reset(&mut self) {
        self.decompress.reset(true);
        self.input.clear();
        self.input_pos = 0;
        self.finished = false;
        self.needs_dict = false;
    }

    pub fn end(&mut self) {
        self.input = Vec::new();
    }
}

/// `java.util.zip.DeflaterOutputStream` (buffer of 512 bytes, `syncFlush = false`).
pub struct DeflaterOutputStream<W: Write> {
    pub out: W,
    pub def: Deflater,
    buf: Vec<u8>,
    closed: bool,
}

impl<W: Write> DeflaterOutputStream<W> {
    /// `new DeflaterOutputStream(out)`: default deflater, 512-byte buffer.
    pub fn new(out: W) -> Self {
        Self::with_deflater(out, Deflater::new(), 512)
    }

    /// `new DeflaterOutputStream(out, def, size)`
    pub fn with_deflater(out: W, def: Deflater, size: usize) -> Self {
        DeflaterOutputStream { out, def, buf: vec![0; size], closed: false }
    }

    fn deflate(&mut self) -> io::Result<()> {
        let len = self.def.deflate(&mut self.buf);
        if len > 0 {
            self.out.write_all(&self.buf[..len as usize])?;
        }
        Ok(())
    }

    /// `finish()`: writes the remaining compressed data without closing the stream.
    pub fn finish(&mut self) -> io::Result<()> {
        if !self.def.finished() {
            self.def.finish();
            while !self.def.finished() {
                self.deflate()?;
            }
        }
        Ok(())
    }

    /// `close()`: finishes, then flushes the underlying stream; returns it.
    pub fn close(mut self) -> io::Result<W> {
        self.finish()?;
        self.closed = true;
        self.out.flush()?;
        // `self` has a Drop impl, so move the writer out through a swap.
        let me = std::mem::ManuallyDrop::new(self);
        // SAFETY: `me` is never used or dropped again; the other fields are dropped below.
        let out = unsafe { std::ptr::read(&me.out) };
        unsafe {
            std::ptr::drop_in_place(&me.def as *const Deflater as *mut Deflater);
            std::ptr::drop_in_place(&me.buf as *const Vec<u8> as *mut Vec<u8>);
        }
        Ok(out)
    }
}

impl<W: Write> Write for DeflaterOutputStream<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        if self.def.finished() {
            return Err(io::Error::other("IOException: write beyond end of stream"));
        }
        if b.is_empty() {
            return Ok(0);
        }
        if !self.def.finished() {
            self.def.set_input(b);
            while !self.def.needs_input() {
                self.deflate()?;
            }
        }
        Ok(b.len())
    }

    /// Only flushes the underlying stream (Java `syncFlush = false`).
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

impl<W: Write> Drop for DeflaterOutputStream<W> {
    /// Java streams must be closed explicitly; dropping finishes the stream like `close()` would,
    /// ignoring errors (as a `try-with-resources` would surface them, prefer `close`).
    fn drop(&mut self) {
        if !self.closed {
            let _ = self.finish();
            let _ = self.out.flush();
        }
    }
}

/// `java.util.zip.InflaterInputStream` (buffer of 512 bytes).
pub struct InflaterInputStream<R: Read> {
    pub input: R,
    pub inf: Inflater,
    buf: Vec<u8>,
    reach_eof: bool,
}

impl<R: Read> InflaterInputStream<R> {
    pub fn new(input: R) -> Self {
        Self::with_inflater(input, Inflater::new(), 512)
    }

    pub fn with_inflater(input: R, inf: Inflater, size: usize) -> Self {
        InflaterInputStream { input, inf, buf: vec![0; size], reach_eof: false }
    }

    fn fill(&mut self) -> io::Result<()> {
        let len = loop {
            match self.input.read(&mut self.buf) {
                Ok(n) => break n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        };
        if len == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "EOFException: Unexpected end of ZLIB input stream"));
        }
        self.inf.set_input(&self.buf[..len]);
        Ok(())
    }

    /// `available()`: 0 after EOF, else 1.
    pub fn available(&self) -> i32 {
        if self.reach_eof || self.inf.finished() { 0 } else { 1 }
    }

    /// `read()`: one byte or -1.
    pub fn read_byte(&mut self) -> io::Result<i32> {
        read_byte_from(self)
    }

    pub fn into_inner(self) -> R {
        self.input
    }
}

impl<R: Read> Read for InflaterInputStream<R> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if b.is_empty() {
            return Ok(0);
        }
        if self.reach_eof {
            return Ok(0);
        }
        loop {
            let n = self
                .inf
                .inflate(b)
                .map_err(|m| io::Error::new(io::ErrorKind::InvalidData, format!("ZipException: {m}")))?;
            if n != 0 {
                return Ok(n as usize);
            }
            if self.inf.finished() || self.inf.needs_dictionary() {
                self.reach_eof = true;
                return Ok(0);
            }
            if self.inf.needs_input() {
                self.fill()?;
            }
        }
    }
}

/// `java.util.zip.CRC32`
#[derive(Clone, Debug, Default)]
pub struct Crc32 {
    crc: u32,
}

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

static CRC_TABLE: [u32; 256] = crc_table();

impl Crc32 {
    pub fn new() -> Self {
        Crc32 { crc: 0 }
    }

    /// `update(int b)`
    pub fn update_byte(&mut self, b: i32) {
        self.update(&[b as u8]);
    }

    /// `update(byte[] b, int off, int len)`
    pub fn update(&mut self, b: &[u8]) {
        let mut c = !self.crc;
        for &x in b {
            c = CRC_TABLE[((c ^ x as u32) & 0xff) as usize] ^ (c >> 8);
        }
        self.crc = !c;
    }

    /// `getValue()`
    pub fn get_value(&self) -> i64 {
        self.crc as i64
    }

    pub fn reset(&mut self) {
        self.crc = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let data: Vec<u8> = (0..20000u32).map(|i| (i * 7 % 251) as u8).collect();
        let mut d = DeflaterOutputStream::new(Vec::new());
        for chunk in data.chunks(333) {
            d.write_all(chunk).unwrap();
            d.flush().unwrap();
        }
        let comp = d.close().unwrap();
        let mut out = Vec::new();
        InflaterInputStream::new(&comp[..]).read_to_end(&mut out).unwrap();
        assert_eq!(out, data);
    }
}
