// port of: Arc-160.8/arc-core/src/arc/util/io/Writes.java

//! A wrapper for DataOutput with more concise method names and no IOExceptions
//! (errors panic with `RuntimeException: <java exception>`).

use std::io;

use crate::rt::jio::{DataOutput, exception_text};

pub struct Writes<'a> {
    pub output: Box<dyn DataOutput + 'a>,
}

#[inline]
fn unwrap<T>(r: io::Result<T>) -> T {
    match r {
        Ok(v) => v,
        Err(e) => panic!("RuntimeException: {}", exception_text(&e)),
    }
}

impl<'a> Writes<'a> {
    pub fn new(output: impl DataOutput + 'a) -> Self {
        Writes { output: Box::new(output) }
    }

    /// `Writes.get(DataOutput)` (deprecated in Java).
    pub fn get(output: impl DataOutput + 'a) -> Self {
        Self::new(output)
    }

    /// write long
    pub fn l(&mut self, i: i64) {
        unwrap(self.output.write_long(i));
    }

    /// write int
    pub fn i(&mut self, i: i32) {
        unwrap(self.output.write_int(i));
    }

    /// write byte
    pub fn b(&mut self, i: i32) {
        unwrap(self.output.write_byte(i));
    }

    /// `b(byte[] array, int offset, int length)`: write bytes
    pub fn b_range(&mut self, array: &[u8], offset: i32, length: i32) {
        unwrap(self.output.write_bytes(&array[offset as usize..(offset + length) as usize]));
    }

    /// `b(byte[] array)`: write bytes
    pub fn b_all(&mut self, array: &[u8]) {
        unwrap(self.output.write_bytes(array));
    }

    /// write boolean (writes a byte internally)
    pub fn bool(&mut self, b: bool) {
        self.b(if b { 1 } else { 0 });
    }

    /// write short
    pub fn s(&mut self, i: i32) {
        unwrap(self.output.write_short(i));
    }

    /// write float
    pub fn f(&mut self, f: f32) {
        unwrap(self.output.write_float(f));
    }

    /// write double
    pub fn d(&mut self, d: f64) {
        unwrap(self.output.write_double(d));
    }

    /// writes a string (UTF)
    pub fn str(&mut self, str: &str) {
        unwrap(self.output.write_utf(str));
    }

    /// `close()`: flushes and closes the output.
    pub fn close(mut self) {
        unwrap(self.output.close());
    }
}
