// port of: Arc-160.8/arc-core/src/arc/util/io/CRC.java

//! CRC-32 with an exposed table and init/digest API.

const fn make_table() -> [i32; 256] {
    let mut table = [0i32; 256];
    let mut i = 0;
    while i < 256 {
        let mut r = i as u32;
        let mut j = 0;
        while j < 8 {
            if (r & 1) != 0 {
                r = (r >> 1) ^ 0xEDB88320;
            } else {
                r >>= 1;
            }
            j += 1;
        }
        table[i] = r as i32;
        i += 1;
    }
    table
}

/// `CRC.table`
pub static TABLE: [i32; 256] = make_table();

#[derive(Clone, Debug)]
pub struct CRC {
    value: i32,
}

impl Default for CRC {
    fn default() -> Self {
        CRC { value: -1 }
    }
}

impl CRC {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn init(&mut self) {
        self.value = -1;
    }

    #[inline]
    fn step(&mut self, b: i32) {
        self.value = TABLE[((self.value ^ b) & 0xFF) as usize] ^ ((self.value as u32) >> 8) as i32;
    }

    /// `update(byte[] data, int offset, int size)`
    pub fn update_range(&mut self, data: &[u8], offset: i32, size: i32) {
        for i in 0..size {
            self.step(data[(offset + i) as usize] as i8 as i32);
        }
    }

    /// `update(byte[] data)`
    pub fn update(&mut self, data: &[u8]) {
        for &d in data {
            self.step(d as i8 as i32);
        }
    }

    pub fn update_byte(&mut self, b: i32) {
        self.step(b);
    }

    pub fn get_digest(&self) -> i32 {
        !self.value
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn crc_matches_zip_crc32() {
        let mut c = super::CRC::new();
        c.update(b"123456789");
        assert_eq!(c.get_digest() as u32, 0xCBF43926);
    }
}
