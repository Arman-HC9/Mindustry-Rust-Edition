// port of: Arc-160.8/arc-core/src/arc/util/io/ByteBufferOutput.java

//! DataOutput wrapper of a ByteBuffer (uses the buffer's byte order; floats keep their raw bits).
//! The buffer is held through `BorrowMut`: owned, or `&mut ByteBuffer` to share it like Java.

use std::borrow::BorrowMut;
use std::io;

use crate::rt::jio::{DataOutput, encode_modified_utf8};
use crate::rt::nio::ByteBuffer;

pub struct ByteBufferOutput<B: BorrowMut<ByteBuffer> = ByteBuffer> {
    pub buffer: B,
}

impl<B: BorrowMut<ByteBuffer>> ByteBufferOutput<B> {
    pub fn new(buffer: B) -> Self {
        ByteBufferOutput { buffer }
    }

    #[inline]
    fn buf(&mut self) -> &mut ByteBuffer {
        self.buffer.borrow_mut()
    }
}

impl<B: BorrowMut<ByteBuffer>> DataOutput for ByteBufferOutput<B> {
    fn write_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.buf().put_bytes(bytes);
        Ok(())
    }

    fn write(&mut self, i: i32) -> io::Result<()> {
        self.buf().put(i as i8);
        Ok(())
    }

    fn write_boolean(&mut self, b: bool) -> io::Result<()> {
        self.buf().put(if b { 1 } else { 0 });
        Ok(())
    }

    fn write_byte(&mut self, i: i32) -> io::Result<()> {
        self.buf().put(i as i8);
        Ok(())
    }

    fn write_short(&mut self, i: i32) -> io::Result<()> {
        self.buf().put_short(i as i16);
        Ok(())
    }

    fn write_char(&mut self, i: i32) -> io::Result<()> {
        self.buf().put_char(i as u16);
        Ok(())
    }

    fn write_int(&mut self, i: i32) -> io::Result<()> {
        self.buf().put_int(i);
        Ok(())
    }

    fn write_long(&mut self, l: i64) -> io::Result<()> {
        self.buf().put_long(l);
        Ok(())
    }

    /// `buffer.putFloat`: raw bits (NaN payloads are kept, unlike DataOutputStream).
    fn write_float(&mut self, v: f32) -> io::Result<()> {
        self.buf().put_float(v);
        Ok(())
    }

    fn write_double(&mut self, v: f64) -> io::Result<()> {
        self.buf().put_double(v);
        Ok(())
    }

    fn write_string_bytes(&mut self, _s: &str) -> io::Result<()> {
        panic!("RuntimeException: Stub!");
    }

    fn write_chars(&mut self, _s: &str) -> io::Result<()> {
        panic!("RuntimeException: Stub!");
    }

    /// Same encoding as `DataOutputStream.writeUTF` (big-endian length, whatever the buffer order).
    fn write_utf(&mut self, s: &str) -> io::Result<()> {
        let bytes = encode_modified_utf8(s)?;
        self.buf().put_bytes(&bytes);
        Ok(())
    }
}
