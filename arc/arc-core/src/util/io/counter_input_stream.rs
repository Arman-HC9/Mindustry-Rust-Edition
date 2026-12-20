// port of: Arc-160.8/arc-core/src/arc/util/io/CounterInputStream.java

//! An input stream that counts the bytes read through it.

use std::io::{self, Read};

use crate::rt::jio::skip_from;

pub struct CounterInputStream<R: Read> {
    pub input: R,
    pub count: i32,
}

impl<R: Read> CounterInputStream<R> {
    pub fn new(input: R) -> Self {
        CounterInputStream { input, count: 0 }
    }

    pub fn reset_count(&mut self) {
        self.count = 0;
    }

    /// `skip(long l)`
    pub fn skip(&mut self, l: i64) -> io::Result<i64> {
        let skipped = skip_from(&mut self.input, l)?;
        self.count = self.count.wrapping_add(skipped as i32);
        Ok(skipped)
    }

    /// `read()`: counts one byte even at the end of the stream, as in Java.
    pub fn read_byte(&mut self) -> io::Result<i32> {
        self.count = self.count.wrapping_add(1);
        crate::rt::jio::read_byte_from(&mut self.input)
    }
}

impl<R: Read> Read for CounterInputStream<R> {
    /// Java adds the returned count, which is -1 at the end of the stream.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.input.read(buf)?;
        if n == 0 && !buf.is_empty() {
            self.count = self.count.wrapping_sub(1);
        } else {
            self.count = self.count.wrapping_add(n as i32);
        }
        Ok(n)
    }
}
