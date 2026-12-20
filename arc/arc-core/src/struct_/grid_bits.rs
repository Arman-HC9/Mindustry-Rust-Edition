// port of: Arc-160.8/arc-core/src/arc/struct/GridBits.java

use super::bits::Bits;

/// A 2D grid of bits, stored row by row in a `Bits`.
#[derive(Clone, Debug)]
pub struct GridBits {
    bits: Bits,
    width: i32,
    height: i32,
}

impl GridBits {
    pub fn new(width: i32, height: i32) -> Self {
        GridBits { bits: Bits::with_bits(width.wrapping_mul(height)), width, height }
    }

    /// `set(GridBits other)`
    pub fn set_from(&mut self, other: &GridBits) {
        self.bits.set_from(&other.bits);
    }

    /// False outside the grid.
    pub fn get(&self, x: i32, y: i32) -> bool {
        if x >= self.width || y >= self.height || x < 0 || y < 0 {
            return false;
        }
        self.bits.get(x + y * self.width)
    }

    pub fn set(&mut self, x: i32, y: i32) {
        self.bits.set(x.wrapping_add(y.wrapping_mul(self.width)));
    }

    /// `set(int x, int y, boolean b)`
    pub fn set_value(&mut self, x: i32, y: i32, b: bool) {
        let i = x.wrapping_add(y.wrapping_mul(self.width));
        if b {
            self.bits.set(i);
        } else {
            self.bits.clear_bit(i);
        }
    }

    pub fn clear(&mut self) {
        self.bits.clear();
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }
}
