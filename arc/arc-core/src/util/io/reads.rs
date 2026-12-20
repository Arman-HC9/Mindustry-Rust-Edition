// port of: Arc-160.8/arc-core/src/arc/util/io/Reads.java

//! A wrapper for DataInput with more concise method names and no IOExceptions
//! (errors panic with `RuntimeException: <java exception>`, as Java wraps them).

use std::io;

use crate::rt::jio::{DataInput, exception_text};

pub struct Reads<'a> {
    pub input: Box<dyn DataInput + 'a>,
}

#[inline]
fn unwrap<T>(r: io::Result<T>) -> T {
    match r {
        Ok(v) => v,
        Err(e) => panic!("RuntimeException: {}", exception_text(&e)),
    }
}

impl<'a> Reads<'a> {
    pub fn new(input: impl DataInput + 'a) -> Self {
        Reads { input: Box::new(input) }
    }

    /// `Reads.get(DataInput)` (deprecated in Java).
    pub fn get(input: impl DataInput + 'a) -> Self {
        Self::new(input)
    }

    /// -1 if EOF or unsupported, or the next byte.
    pub fn check_eof(&mut self) -> i32 {
        unwrap(self.input.read_stream_byte())
    }

    /// read long
    pub fn l(&mut self) -> i64 {
        unwrap(self.input.read_long())
    }

    /// read int
    pub fn i(&mut self) -> i32 {
        unwrap(self.input.read_int())
    }

    /// read short
    pub fn s(&mut self) -> i16 {
        unwrap(self.input.read_short())
    }

    /// read unsigned short
    pub fn us(&mut self) -> i32 {
        unwrap(self.input.read_unsigned_short())
    }

    /// read byte
    pub fn b(&mut self) -> i8 {
        unwrap(self.input.read_byte())
    }

    /// `b(int length)`: allocate & read byte array
    pub fn b_len(&mut self, length: i32) -> Vec<u8> {
        let mut array = vec![0u8; length as usize];
        unwrap(self.input.read_fully(&mut array));
        array
    }

    /// `b(byte[] array)`: read byte array
    pub fn b_into<'b>(&mut self, array: &'b mut [u8]) -> &'b mut [u8] {
        unwrap(self.input.read_fully(array));
        array
    }

    /// `b(byte[] array, int offset, int length)`: read byte array w/ offset
    pub fn b_range<'b>(&mut self, array: &'b mut [u8], offset: i32, length: i32) -> &'b mut [u8] {
        unwrap(self.input.read_fully(&mut array[offset as usize..(offset + length) as usize]));
        array
    }

    /// read unsigned byte
    pub fn ub(&mut self) -> i32 {
        unwrap(self.input.read_unsigned_byte())
    }

    /// read boolean
    pub fn bool(&mut self) -> bool {
        unwrap(self.input.read_boolean())
    }

    /// read float
    pub fn f(&mut self) -> f32 {
        unwrap(self.input.read_float())
    }

    /// read double
    pub fn d(&mut self) -> f64 {
        unwrap(self.input.read_double())
    }

    /// read string (UTF)
    pub fn str(&mut self) -> String {
        unwrap(self.input.read_utf())
    }

    /// skip bytes
    pub fn skip(&mut self, amount: i32) {
        unwrap(self.input.skip_bytes(amount));
    }

    /// `str(int maxLen)`: read string (modified UTF-8); a length above `maxLen` (when positive) throws
    /// `RuntimeException("String too long: " + maxLen)`.
    pub fn str_max(&mut self, max_len: i32) -> String {
        let utflen = unwrap(self.input.read_unsigned_short());
        if max_len > 0 && utflen > max_len {
            panic!("RuntimeException: String too long: {max_len}");
        }
        let mut bytearr = vec![0u8; utflen as usize];
        unwrap(self.input.read_fully(&mut bytearr));
        unwrap(crate::rt::jio::decode_modified_utf8(&bytearr))
    }

    /// `close()`: the input is dropped.
    pub fn close(self) {}
}
