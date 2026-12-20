// port of: Arc-160.8/arc-core/src/arc/util/io/ByteBufferInput.java

//! DataInput wrapper of a ByteBuffer (uses the buffer's byte order).
//! The buffer is held through `BorrowMut`: owned, or `&mut ByteBuffer` to share it like Java.

use std::borrow::BorrowMut;
use std::io;

use crate::rt::jio::DataInput;
use crate::rt::nio::ByteBuffer;

pub struct ByteBufferInput<B: BorrowMut<ByteBuffer> = ByteBuffer> {
    pub buffer: B,
}

impl<B: BorrowMut<ByteBuffer>> ByteBufferInput<B> {
    pub fn new(buffer: B) -> Self {
        ByteBufferInput { buffer }
    }

    pub fn set_buffer(&mut self, buffer: B) {
        self.buffer = buffer;
    }

    #[inline]
    fn buf(&mut self) -> &mut ByteBuffer {
        self.buffer.borrow_mut()
    }
}

impl<B: BorrowMut<ByteBuffer>> DataInput for ByteBufferInput<B> {
    fn read_fully(&mut self, bytes: &mut [u8]) -> io::Result<()> {
        self.buf().get_bytes(bytes);
        Ok(())
    }

    fn skip_bytes(&mut self, i: i32) -> io::Result<i32> {
        let b = self.buf();
        let p = b.position();
        b.set_position(p + i);
        Ok(i)
    }

    /// Java: `buffer.get() == 1`.
    fn read_boolean(&mut self) -> io::Result<bool> {
        Ok(self.buf().get() == 1)
    }

    fn read_byte(&mut self) -> io::Result<i8> {
        Ok(self.buf().get())
    }

    fn read_unsigned_byte(&mut self) -> io::Result<i32> {
        Ok(self.buf().get() as i32 & 0xff)
    }

    fn read_short(&mut self) -> io::Result<i16> {
        Ok(self.buf().get_short())
    }

    fn read_unsigned_short(&mut self) -> io::Result<i32> {
        Ok(self.buf().get_short() as i32 & 0xffff)
    }

    fn read_char(&mut self) -> io::Result<u16> {
        Ok(self.buf().get_char())
    }

    fn read_int(&mut self) -> io::Result<i32> {
        Ok(self.buf().get_int())
    }

    fn read_long(&mut self) -> io::Result<i64> {
        Ok(self.buf().get_long())
    }

    fn read_float(&mut self) -> io::Result<f32> {
        Ok(self.buf().get_float())
    }

    fn read_double(&mut self) -> io::Result<f64> {
        Ok(self.buf().get_double())
    }
}

impl<B: BorrowMut<ByteBuffer>> ByteBufferInput<B> {
    /// `readLine()`: not supported (Java throws "Stub!").
    pub fn read_line(&mut self) -> String {
        panic!("RuntimeException: Stub!");
    }
}
