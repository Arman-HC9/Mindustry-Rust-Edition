// port of: Arc-160.8/arc-core/src/arc/math/geom/Point2.java

//! A point in a 2D grid, with integer x and y coordinates. `pack`/`unpack` store a point in an
//! int (16 bits each, as shorts), the format used by Mindustry for tile positions.

use std::fmt;

use crate::rt::java::{JavaHash, ushr};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point2 {
    pub x: i32,
    pub y: i32,
}

impl Point2 {
    pub const fn new(x: i32, y: i32) -> Self {
        Point2 { x, y }
    }

    /// Unpacks a point packed with `pack`.
    pub fn unpack(pos: i32) -> Point2 {
        Point2::new(ushr(pos, 16) as i16 as i32, (pos & 0xFFFF) as i16 as i32)
    }

    /// Packs x and y (as shorts) into an int.
    pub fn pack(x: i32, y: i32) -> i32 {
        ((x as i16 as i32) << 16) | ((y as i16 as i32) & 0xFFFF)
    }

    /// The x coordinate of a packed point.
    pub fn x_of(pos: i32) -> i16 {
        ushr(pos, 16) as i16
    }

    /// The y coordinate of a packed point.
    pub fn y_of(pos: i32) -> i16 {
        (pos & 0xFFFF) as i16
    }

    /// `pack()`
    pub fn packed(&self) -> i32 {
        Self::pack(self.x, self.y)
    }

    /// `set(Point2 point)`
    pub fn set_point(&mut self, point: &Point2) -> &mut Self {
        *self = *point;
        self
    }

    pub fn set(&mut self, x: i32, y: i32) -> &mut Self {
        self.x = x;
        self.y = y;
        self
    }

    /// `dst2(Point2 other)`: int arithmetic, then float.
    pub fn dst2(&self, other: &Point2) -> f32 {
        self.dst2_xy(other.x, other.y)
    }

    pub fn dst2_xy(&self, x: i32, y: i32) -> f32 {
        let xd = x.wrapping_sub(self.x);
        let yd = y.wrapping_sub(self.y);
        xd.wrapping_mul(xd).wrapping_add(yd.wrapping_mul(yd)) as f32
    }

    pub fn dst(&self, other: &Point2) -> f32 {
        self.dst_xy(other.x, other.y)
    }

    pub fn dst_xy(&self, x: i32, y: i32) -> f32 {
        let xd = x.wrapping_sub(self.x);
        let yd = y.wrapping_sub(self.y);
        (xd.wrapping_mul(xd).wrapping_add(yd.wrapping_mul(yd)) as f64).sqrt() as f32
    }

    /// `add(Point2 other)`
    pub fn add(&mut self, other: &Point2) -> &mut Self {
        self.add_xy(other.x, other.y)
    }

    pub fn add_xy(&mut self, x: i32, y: i32) -> &mut Self {
        self.x = self.x.wrapping_add(x);
        self.y = self.y.wrapping_add(y);
        self
    }

    /// `sub(Point2 other)`
    pub fn sub(&mut self, other: &Point2) -> &mut Self {
        self.sub_xy(other.x, other.y)
    }

    pub fn sub_xy(&mut self, x: i32, y: i32) -> &mut Self {
        self.x = self.x.wrapping_sub(x);
        self.y = self.y.wrapping_sub(y);
        self
    }

    pub fn cpy(&self) -> Point2 {
        *self
    }

    /// Rotates this point in 90-degree steps (counter-clockwise for positive steps).
    pub fn rotate(&mut self, steps: i32) -> &mut Self {
        for _ in 0..steps.wrapping_abs() {
            let x = self.x;
            if steps >= 0 {
                self.x = self.y.wrapping_neg();
                self.y = x;
            } else {
                self.x = self.y;
                self.y = x.wrapping_neg();
            }
        }
        self
    }

    /// `equals(int x, int y)`
    pub fn equals_xy(&self, x: i32, y: i32) -> bool {
        self.x == x && self.y == y
    }

    /// `equals(int x, int y, int ox, int oy)`
    pub fn equals4(x: i32, y: i32, ox: i32, oy: i32) -> bool {
        x == ox && y == oy
    }
}

impl JavaHash for Point2 {
    fn java_hash(&self) -> i32 {
        self.x.wrapping_mul(0xC13F).wrapping_add(self.y.wrapping_mul(0x91E1))
    }
}

impl fmt::Display for Point2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
