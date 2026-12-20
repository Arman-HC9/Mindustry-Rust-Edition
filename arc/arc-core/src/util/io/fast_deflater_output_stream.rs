// port of: Arc-160.8/arc-core/src/arc/util/io/FastDeflaterOutputStream.java

//! DeflaterOutputStream whose single-byte `write` goes through the array path (the Java version
//! avoids allocating per byte). In Rust every write already takes a slice, so this is the same
//! stream with the single-byte helper.

use std::io::{self, Write};
use std::ops::{Deref, DerefMut};

use crate::rt::zip::DeflaterOutputStream;

pub struct FastDeflaterOutputStream<W: Write> {
    pub stream: DeflaterOutputStream<W>,
}

impl<W: Write> FastDeflaterOutputStream<W> {
    pub fn new(output: W) -> Self {
        FastDeflaterOutputStream { stream: DeflaterOutputStream::new(output) }
    }

    /// `write(int b)`
    pub fn write_byte(&mut self, b: i32) -> io::Result<()> {
        self.stream.write_all(&[(b & 255) as u8])
    }

    /// `close()`: finishes the compressed stream and returns the inner writer.
    pub fn close(self) -> io::Result<W> {
        self.stream.close()
    }
}

impl<W: Write> Deref for FastDeflaterOutputStream<W> {
    type Target = DeflaterOutputStream<W>;
    fn deref(&self) -> &DeflaterOutputStream<W> {
        &self.stream
    }
}

impl<W: Write> DerefMut for FastDeflaterOutputStream<W> {
    fn deref_mut(&mut self) -> &mut DeflaterOutputStream<W> {
        &mut self.stream
    }
}

impl<W: Write> Write for FastDeflaterOutputStream<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}
