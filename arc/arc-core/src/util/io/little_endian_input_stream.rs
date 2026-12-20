// port of: Arc-160.8/arc-core/src/arc/util/io/LittleEndianInputStream.java

//! Taken from http://www.javafaq.nu/java-example-code-1078.html
//! A DataInput reading shorts/ints/longs (and floats/doubles) in little-endian order.
//! As in Java, a byte past the end of the stream reads as -1 (0xff) in the multi-byte reads.

use std::io::{self, Read};

use crate::rt::jio::{DataInput, DataInputStream, read_byte_from};

pub struct LittleEndianInputStream<R: Read> {
    din: DataInputStream<R>,
}

impl<R: Read> LittleEndianInputStream<R> {
    /// `readLine()`
    pub fn read_line(&mut self) -> io::Result<Option<String>> {
        self.din.read_line()
    }

    pub fn new(input: R) -> Self {
        LittleEndianInputStream { din: DataInputStream::new(input) }
    }

    fn read_raw(&mut self) -> io::Result<i32> {
        read_byte_from(&mut self.din)
    }
}

impl<R: Read> Read for LittleEndianInputStream<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.din.read(buf)
    }
}

impl<R: Read> DataInput for LittleEndianInputStream<R> {
    fn read_fully(&mut self, b: &mut [u8]) -> io::Result<()> {
        self.din.read_fully(b)
    }

    fn skip_bytes(&mut self, n: i32) -> io::Result<i32> {
        self.din.skip_bytes(n)
    }

    fn read_stream_byte(&mut self) -> io::Result<i32> {
        self.read_raw()
    }

    fn read_boolean(&mut self) -> io::Result<bool> {
        self.din.read_boolean()
    }

    fn read_byte(&mut self) -> io::Result<i8> {
        self.din.read_byte()
    }

    fn read_unsigned_byte(&mut self) -> io::Result<i32> {
        self.din.read_unsigned_byte()
    }

    fn read_short(&mut self) -> io::Result<i16> {
        let low = self.read_raw()?;
        let high = self.read_raw()?;
        Ok(((high << 8) | (low & 0xff)) as i16)
    }

    fn read_unsigned_short(&mut self) -> io::Result<i32> {
        let low = self.read_raw()?;
        let high = self.read_raw()?;
        Ok(((high & 0xff) << 8) | (low & 0xff))
    }

    fn read_char(&mut self) -> io::Result<u16> {
        self.din.read_char()
    }

    fn read_int(&mut self) -> io::Result<i32> {
        let mut res = [0i32; 4];
        for i in (0..4).rev() {
            res[i] = self.read_raw()?;
        }
        Ok(((res[0] & 0xff) << 24) | ((res[1] & 0xff) << 16) | ((res[2] & 0xff) << 8) | (res[3] & 0xff))
    }

    fn read_long(&mut self) -> io::Result<i64> {
        let mut res = [0i32; 8];
        for i in (0..8).rev() {
            res[i] = self.read_raw()?;
        }
        let mut v = 0i64;
        for r in res {
            v = (v << 8) | (r & 0xff) as i64;
        }
        Ok(v)
    }

    fn read_float(&mut self) -> io::Result<f32> {
        Ok(f32::from_bits(self.read_int()? as u32))
    }

    fn read_double(&mut self) -> io::Result<f64> {
        Ok(f64::from_bits(self.read_long()? as u64))
    }

    fn read_utf(&mut self) -> io::Result<String> {
        self.din.read_utf()
    }
}
