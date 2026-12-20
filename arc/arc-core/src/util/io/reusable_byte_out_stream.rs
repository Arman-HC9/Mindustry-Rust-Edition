// port of: Arc-160.8/arc-core/src/arc/util/io/ReusableByteOutStream.java

//! A ByteArrayOutputStream exposing its internal buffer.

use std::io::{self, Write};
use std::ops::{Deref, DerefMut};

use crate::rt::jio::ByteArrayOutputStream;

#[derive(Clone, Debug, Default)]
pub struct ReusableByteOutStream {
    pub stream: ByteArrayOutputStream,
}

impl ReusableByteOutStream {
    pub fn new() -> Self {
        ReusableByteOutStream { stream: ByteArrayOutputStream::new() }
    }

    pub fn with_capacity(capacity: i32) -> Self {
        ReusableByteOutStream { stream: ByteArrayOutputStream::with_capacity(capacity) }
    }

    /// The internal buffer (valid bytes up to `size()`).
    pub fn get_bytes(&self) -> &[u8] {
        &self.stream.buf
    }
}

impl Deref for ReusableByteOutStream {
    type Target = ByteArrayOutputStream;
    fn deref(&self) -> &ByteArrayOutputStream {
        &self.stream
    }
}

impl DerefMut for ReusableByteOutStream {
    fn deref_mut(&mut self) -> &mut ByteArrayOutputStream {
        &mut self.stream
    }
}

impl Write for ReusableByteOutStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
