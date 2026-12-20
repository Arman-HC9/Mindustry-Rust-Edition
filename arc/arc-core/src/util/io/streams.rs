// port of: Arc-160.8/arc-core/src/arc/util/io/Streams.java

//! Stream copy helpers.

use std::io::{self, Read, Write};

use sha2::{Digest, Sha256};

use crate::rt::jio::ByteArrayOutputStream;
use crate::rt::nio::ByteBuffer;

pub const DEFAULT_BUFFER_SIZE: i32 = 8192;
/// `Streams.emptyBytes`
pub const EMPTY_BYTES: [u8; 0] = [];

/// `InputStream.read(byte[])`, retrying on interruption; 0 means end of stream.
fn read_some<R: Read + ?Sized>(input: &mut R, buffer: &mut [u8]) -> io::Result<usize> {
    loop {
        match input.read(buffer) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            r => return r,
        }
    }
}

pub struct Streams;

impl Streams {
    /// Copy the data from an InputStream to an OutputStream without closing the stream.
    pub fn copy<R: Read + ?Sized, W: Write + ?Sized>(input: &mut R, output: &mut W) -> io::Result<()> {
        Self::copy_with(input, output, &mut vec![0u8; DEFAULT_BUFFER_SIZE as usize])
    }

    /// `copy(InputStream, OutputStream, int bufferSize)`
    pub fn copy_size<R: Read + ?Sized, W: Write + ?Sized>(input: &mut R, output: &mut W, buffer_size: i32) -> io::Result<()> {
        Self::copy_with(input, output, &mut vec![0u8; buffer_size as usize])
    }

    /// `copy(InputStream, OutputStream, byte[] buffer)`
    pub fn copy_with<R: Read + ?Sized, W: Write + ?Sized>(input: &mut R, output: &mut W, buffer: &mut [u8]) -> io::Result<()> {
        loop {
            let bytes_read = read_some(input, buffer)?;
            if bytes_read == 0 {
                return Ok(());
            }
            output.write_all(&buffer[..bytes_read])?;
        }
    }

    /// Copies with a progress callback (fraction of `total_length` read so far).
    pub fn copy_progress<R: Read + ?Sized, W: Write + ?Sized>(
        input: &mut R,
        output: &mut W,
        total_length: i64,
        buffer_size: i32,
        mut progress: impl FnMut(f32),
    ) -> io::Result<()> {
        let mut buffer = vec![0u8; buffer_size as usize];
        let mut total_read = 0i64;
        loop {
            let bytes_read = read_some(input, &mut buffer)?;
            if bytes_read == 0 {
                return Ok(());
            }
            total_read += bytes_read as i64;
            progress(total_read as f32 / total_length as f32);
            output.write_all(&buffer[..bytes_read])?;
        }
    }

    /// `copy(InputStream, ByteBuffer)`
    pub fn copy_to_buffer<R: Read + ?Sized>(input: &mut R, output: &mut ByteBuffer) -> io::Result<i32> {
        Self::copy_to_buffer_with(input, output, &mut vec![0u8; DEFAULT_BUFFER_SIZE as usize])
    }

    /// `copy(InputStream, ByteBuffer, int bufferSize)`
    pub fn copy_to_buffer_size<R: Read + ?Sized>(input: &mut R, output: &mut ByteBuffer, buffer_size: i32) -> io::Result<i32> {
        Self::copy_to_buffer_with(input, output, &mut vec![0u8; buffer_size as usize])
    }

    /// Copies the data into the ByteBuffer starting at its position; the position is restored
    /// afterwards. Returns the number of bytes copied.
    pub fn copy_to_buffer_with<R: Read + ?Sized>(input: &mut R, output: &mut ByteBuffer, buffer: &mut [u8]) -> io::Result<i32> {
        let start_position = output.position();
        let mut total = 0;
        loop {
            let bytes_read = read_some(input, buffer)?;
            if bytes_read == 0 {
                break;
            }
            // Buffers.copy(buffer, 0, output, bytesRead): writes at the position, keeping the limit.
            let p = output.position() as usize;
            output.as_mut_slice()[p..p + bytes_read].copy_from_slice(&buffer[..bytes_read]);
            total += bytes_read as i32;
            output.set_position(start_position + total);
        }
        output.set_position(start_position);
        Ok(total)
    }

    /// Copy the data from an InputStream to a byte array without closing the stream.
    pub fn copy_bytes<R: Read + ?Sized>(input: &mut R) -> io::Result<Vec<u8>> {
        Self::copy_bytes_estimated(input, 0)
    }

    /// `copyBytes(InputStream, int estimatedSize)`
    pub fn copy_bytes_estimated<R: Read + ?Sized>(input: &mut R, estimated_size: i32) -> io::Result<Vec<u8>> {
        let mut baos = OptimizedByteArrayOutputStream::new(estimated_size.max(0));
        Self::copy(input, &mut baos.stream)?;
        Ok(baos.to_byte_array())
    }

    /// Copy the data from an InputStream to a string using UTF-8 (malformed input is replaced).
    pub fn copy_string<R: Read + ?Sized>(input: &mut R) -> io::Result<String> {
        Self::copy_string_charset(input, 0, None)
    }

    /// `copyString(InputStream, int estimatedSize)`
    pub fn copy_string_estimated<R: Read + ?Sized>(input: &mut R, estimated_size: i32) -> io::Result<String> {
        Self::copy_string_charset(input, estimated_size, None)
    }

    /// `copyString(InputStream, int estimatedSize, String charset)`: only UTF-8 and ISO-8859-1/US-ASCII.
    pub fn copy_string_charset<R: Read + ?Sized>(input: &mut R, estimated_size: i32, charset: Option<&str>) -> io::Result<String> {
        let mut bytes = Vec::with_capacity(estimated_size.max(0) as usize);
        input.read_to_end(&mut bytes)?;
        Ok(match charset.map(|c| c.to_ascii_uppercase()) {
            None => String::from_utf8_lossy(&bytes).into_owned(),
            Some(c) if c == "UTF-8" || c == "UTF8" => String::from_utf8_lossy(&bytes).into_owned(),
            Some(c) if c == "ISO-8859-1" || c == "LATIN1" => bytes.iter().map(|&b| b as char).collect(),
            Some(c) if c == "US-ASCII" || c == "ASCII" => bytes.iter().map(|&b| if b < 128 { b as char } else { '\u{FFFD}' }).collect(),
            Some(c) => return Err(io::Error::other(format!("UnsupportedEncodingException: {c}"))),
        })
    }

    /// `close(Closeable c)`: closing is dropping; errors are ignored as in Java.
    pub fn close<T>(c: Option<T>) {
        drop(c);
    }

    /// SHA-256 digest of the bytes.
    pub fn sha256(bytes: &[u8]) -> Vec<u8> {
        let mut digest = Sha256::new();
        digest.update(bytes);
        digest.finalize().to_vec()
    }
}

/// `Streams.OptimizedByteArrayOutputStream`: `toByteArray` returns the buffer itself when full.
#[derive(Clone, Debug, Default)]
pub struct OptimizedByteArrayOutputStream {
    pub stream: ByteArrayOutputStream,
}

impl OptimizedByteArrayOutputStream {
    pub fn new(initial_size: i32) -> Self {
        OptimizedByteArrayOutputStream { stream: ByteArrayOutputStream::with_capacity(initial_size) }
    }

    pub fn to_byte_array(self) -> Vec<u8> {
        let mut s = self.stream;
        if s.count as usize == s.buf.len() {
            return s.buf;
        }
        s.buf.truncate(s.count as usize);
        s.buf
    }

    pub fn get_buffer(&self) -> &[u8] {
        &self.stream.buf
    }
}

impl Write for OptimizedByteArrayOutputStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
