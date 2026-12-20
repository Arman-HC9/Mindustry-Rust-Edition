// port of: Arc-160.8/arc-core/src/arc/util/io/ReusableByteInStream.java

//! A ByteArrayInputStream whose bytes can be replaced.

use std::io::{self, Read};
use std::ops::{Deref, DerefMut};

use crate::rt::jio::ByteArrayInputStream;

#[derive(Clone, Debug, Default)]
pub struct ReusableByteInStream {
    pub stream: ByteArrayInputStream,
}

impl ReusableByteInStream {
    pub fn new() -> Self {
        ReusableByteInStream { stream: ByteArrayInputStream::new(Vec::new()) }
    }

    pub fn position(&self) -> i32 {
        self.stream.pos
    }

    /// `setBytes(byte[] bytes)`
    pub fn set_bytes(&mut self, bytes: Vec<u8>) {
        let s = &mut self.stream;
        s.pos = 0;
        s.count = bytes.len() as i32;
        s.mark = 0;
        s.buf = bytes;
    }

    /// `setBytes(byte[] bytes, int offset, int length)`
    pub fn set_bytes_range(&mut self, bytes: Vec<u8>, offset: i32, length: i32) {
        let s = &mut self.stream;
        s.pos = offset;
        s.count = std::cmp::min(offset + length, bytes.len() as i32);
        s.mark = offset;
        s.buf = bytes;
    }
}

impl Deref for ReusableByteInStream {
    type Target = ByteArrayInputStream;
    fn deref(&self) -> &ByteArrayInputStream {
        &self.stream
    }
}

impl DerefMut for ReusableByteInStream {
    fn deref_mut(&mut self) -> &mut ByteArrayInputStream {
        &mut self.stream
    }
}

impl Read for ReusableByteInStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.stream.read(buf)
    }
}
