// port of: Arc-160.8/arc-core/src/arc/util/Pack.java

use crate::math::mathf::Mathf;

/// Bit packing helpers.
pub struct Pack;

impl Pack {
    pub fn pack_uv(x: f32, y: f32) -> f32 {
        f32::from_bits((((Mathf::clamp01(x) * 65535.0) as i32) | (((Mathf::clamp01(y) * 65535.0) as i32) << 16)) as u32)
    }

    /// `u(byte b)`
    pub fn u_byte(b: i8) -> i32 {
        b as i32 & 0xff
    }

    /// `u(short b)`
    pub fn u_short(b: i16) -> i32 {
        b as i32 & 0xffff
    }

    /// `u(int b)`
    pub fn u_int(b: i32) -> i64 {
        b as i64 & 0x0000_0000_ffff_ffff
    }

    pub fn byte_value(b: bool) -> i8 {
        if b {
            1
        } else {
            0
        }
    }

    pub fn short_int(left: i16, right: i16) -> i32 {
        ((left as i32) << 16) | (right as i32 & 0xFFFF)
    }

    pub fn long_int(x: i32, y: i32) -> i64 {
        ((x as i64) << 32) | (y as i64 & 0xffff_ffff)
    }

    pub fn byte_byte(left: i8, right: i8) -> i8 {
        (((left as i32) << 4) | right as i32) as i8
    }

    /// `leftByte(byte value)`
    pub fn left_byte(value: i8) -> i8 {
        (((value as i32) >> 4) & 0x0F) as i8
    }

    /// `rightByte(byte value)`
    pub fn right_byte(value: i8) -> i8 {
        (value as i32 & 0x0F) as i8
    }

    pub fn left_short(field: i32) -> i16 {
        ((field as u32) >> 16) as i16
    }

    pub fn right_short(field: i32) -> i16 {
        (field & 0xFFFF) as i16
    }

    pub fn left_int(field: i64) -> i32 {
        (field >> 32) as i32
    }

    pub fn right_int(field: i64) -> i32 {
        field as i32
    }

    /// `leftByte(short field)`
    pub fn left_byte_short(field: i16) -> i8 {
        (field >> 8) as i8
    }

    /// `rightByte(short field)`
    pub fn right_byte_short(field: i16) -> i8 {
        field as i8
    }

    pub fn short_byte(left: i8, right: i8) -> i16 {
        (((left as i32) << 8) | (right as i32 & 0xFF)) as i16
    }

    pub fn bytes(i: i32, result: &mut [i8; 4]) -> &mut [i8; 4] {
        result[0] = (i >> 24) as i8;
        result[1] = (i >> 16) as i8;
        result[2] = (i >> 8) as i8;
        result[3] = i as i8;
        result
    }

    pub fn shorts(i: i64, result_short: &mut [i16; 4]) -> &mut [i16; 4] {
        result_short[0] = (i >> 48) as i16;
        result_short[1] = (i >> 32) as i16;
        result_short[2] = (i >> 16) as i16;
        result_short[3] = i as i16;
        result_short
    }

    pub fn long_shorts(s: &[i16]) -> i64 {
        ((0xFFFF & s[0] as i64) << 48) | ((0xFFFF & s[1] as i64) << 32) | ((0xFFFF & s[2] as i64) << 16) | (0xFFFF & s[3] as i64)
    }

    /// `intBytes(byte b1, byte b2, byte b3, byte b4)`
    pub fn int_bytes(b1: i8, b2: i8, b3: i8, b4: i8) -> i32 {
        ((0xFF & b1 as i32) << 24) | ((0xFF & b2 as i32) << 16) | ((0xFF & b3 as i32) << 8) | (0xFF & b4 as i32)
    }

    /// `intBytes(byte[] array)`
    pub fn int_bytes_array(array: &[i8]) -> i32 {
        Self::int_bytes(array[0], array[1], array[2], array[3])
    }

    pub fn bitmask(bits: i32, mask: i32, b: bool) -> i32 {
        if b {
            bits | mask
        } else {
            bits & !mask
        }
    }
}
