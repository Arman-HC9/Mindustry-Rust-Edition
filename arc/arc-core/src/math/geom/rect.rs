// port of: Arc-160.8/arc-core/src/arc/math/geom/Rect.java

//! Encapsulates a 2D rectangle defined by its corner point in the bottom left and its extents in x
//! (width) and y (height).

use std::fmt;

use super::circle::Circle;
use super::shape2_d::Shape2D;
use super::vec2::Vec2;
use crate::math::mathf;
use crate::rt::java::{JavaHash, float_to_raw_int_bits, float_to_string, parse_float, substring, utf16};

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    crate::thread_temp!(
        /// `Rect.tmp`: static temporary rectangle (thread-local).
        pub fn tmp() -> Rect = Rect::new(0.0, 0.0, 0.0, 0.0)
    );
    crate::thread_temp!(
        /// `Rect.tmp2`: static temporary rectangle (thread-local).
        pub fn tmp2() -> Rect = Rect::new(0.0, 0.0, 0.0, 0.0)
    );

    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Rect { x, y, width, height }
    }

    /// `setCentered(float x, float y, float size)`
    pub fn set_centered(&mut self, x: f32, y: f32, size: f32) -> &mut Self {
        self.set(x - size / 2.0, y - size / 2.0, size, size)
    }

    /// `setCentered(float x, float y, float width, float height)`
    pub fn set_centered_wh(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        self.set(x - width / 2.0, y - height / 2.0, width, height)
    }

    pub fn set(&mut self, x: f32, y: f32, width: f32, height: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self.width = width;
        self.height = height;
        self
    }

    pub fn get_x(&self) -> f32 {
        self.x
    }

    pub fn set_x(&mut self, x: f32) -> &mut Self {
        self.x = x;
        self
    }

    pub fn get_y(&self) -> f32 {
        self.y
    }

    pub fn set_y(&mut self, y: f32) -> &mut Self {
        self.y = y;
        self
    }

    pub fn get_width(&self) -> f32 {
        self.width
    }

    pub fn set_width(&mut self, width: f32) -> &mut Self {
        self.width = width;
        self
    }

    pub fn get_height(&self) -> f32 {
        self.height
    }

    pub fn set_height(&mut self, height: f32) -> &mut Self {
        self.height = height;
        self
    }

    pub fn get_position<'a>(&self, position: &'a mut Vec2) -> &'a mut Vec2 {
        position.set_xy(self.x, self.y)
    }

    /// `setPosition(Vec2 position)`
    pub fn set_position_v(&mut self, position: &Vec2) -> &mut Self {
        self.set_position(position.x, position.y)
    }

    pub fn set_position(&mut self, x: f32, y: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self
    }

    /// Moves the rectangle by (cx, cy).
    pub fn move_by(&mut self, cx: f32, cy: f32) -> &mut Self {
        self.x += cx;
        self.y += cy;
        self
    }

    pub fn set_size(&mut self, width: f32, height: f32) -> &mut Self {
        self.width = width;
        self.height = height;
        self
    }

    /// `setSize(float sizeXY)`
    pub fn set_size_xy(&mut self, size_xy: f32) -> &mut Self {
        self.width = size_xy;
        self.height = size_xy;
        self
    }

    pub fn get_size<'a>(&self, size: &'a mut Vec2) -> &'a mut Vec2 {
        size.set_xy(self.width, self.height)
    }

    /// `contains(float x, float y, float width, float height, float px, float py)`
    pub fn contains_point_static(x: f32, y: f32, width: f32, height: f32, px: f32, py: f32) -> bool {
        x <= px && x + width >= px && y <= py && y + height >= py
    }

    /// `contains(x, y, width, height, rx, ry, rwidth, rheight)`: strict containment of the second rectangle.
    pub fn contains_rect_static(x: f32, y: f32, width: f32, height: f32, rx: f32, ry: f32, rwidth: f32, rheight: f32) -> bool {
        let xmax = rx + rwidth;
        let ymax = ry + rheight;
        ((rx > x && rx < x + width) && (xmax > x && xmax < x + width)) && ((ry > y && ry < y + height) && (ymax > y && ymax < y + height))
    }

    /// `contains(Circle circle)`
    pub fn contains_circle(&self, circle: &Circle) -> bool {
        (circle.x - circle.radius >= self.x)
            && (circle.x + circle.radius <= self.x + self.width)
            && (circle.y - circle.radius >= self.y)
            && (circle.y + circle.radius <= self.y + self.height)
    }

    /// `contains(Rect rect)`: whether the other rectangle is strictly inside this one.
    pub fn contains_rect(&self, rect: &Rect) -> bool {
        Self::contains_rect_static(self.x, self.y, self.width, self.height, rect.x, rect.y, rect.width, rect.height)
    }

    pub fn overlaps(&self, r: &Rect) -> bool {
        self.x < r.x + r.width && self.x + self.width > r.x && self.y < r.y + r.height && self.y + self.height > r.y
    }

    /// `overlaps(float rx, float ry, float rwidth, float rheight)`
    pub fn overlaps_xywh(&self, rx: f32, ry: f32, rwidth: f32, rheight: f32) -> bool {
        self.x < rx + rwidth && self.x + self.width > rx && self.y < ry + rheight && self.y + self.height > ry
    }

    /// `set(Rect rect)`
    pub fn set_rect(&mut self, rect: &Rect) -> &mut Self {
        *self = *rect;
        self
    }

    /// Grows the rectangle by `amount` in total on each axis (half on each side).
    pub fn grow(&mut self, amount: f32) -> &mut Self {
        self.grow_xy(amount, amount)
    }

    pub fn grow_xy(&mut self, amount_x: f32, amount_y: f32) -> &mut Self {
        self.x -= amount_x / 2.0;
        self.y -= amount_y / 2.0;
        self.width += amount_x;
        self.height += amount_y;
        self
    }

    /// Merges this rectangle with the other rectangle (bounding box of both).
    pub fn merge(&mut self, rect: &Rect) -> &mut Self {
        let min_x = mathf::java_fmin(self.x, rect.x);
        let max_x = mathf::java_fmax(self.x + self.width, rect.x + rect.width);
        self.x = min_x;
        self.width = max_x - min_x;
        let min_y = mathf::java_fmin(self.y, rect.y);
        let max_y = mathf::java_fmax(self.y + self.height, rect.y + rect.height);
        self.y = min_y;
        self.height = max_y - min_y;
        self
    }

    /// Makes width and height positive, moving the origin accordingly.
    pub fn normalize(&mut self) -> &mut Self {
        if self.width < 0.0 {
            self.x += self.width;
            self.width = -self.width;
        }
        if self.height < 0.0 {
            self.y += self.height;
            self.height = -self.height;
        }
        self
    }

    /// `merge(float x, float y)`: grows to include the point.
    pub fn merge_xy(&mut self, x: f32, y: f32) -> &mut Self {
        let min_x = mathf::java_fmin(self.x, x);
        let max_x = mathf::java_fmax(self.x + self.width, x);
        self.x = min_x;
        self.width = max_x - min_x;
        let min_y = mathf::java_fmin(self.y, y);
        let max_y = mathf::java_fmax(self.y + self.height, y);
        self.y = min_y;
        self.height = max_y - min_y;
        self
    }

    /// `merge(Vec2 vec)`
    pub fn merge_vec(&mut self, vec: &Vec2) -> &mut Self {
        self.merge_xy(vec.x, vec.y)
    }

    /// `merge(Vec2[] vecs)`
    pub fn merge_vecs(&mut self, vecs: &[Vec2]) -> &mut Self {
        let mut min_x = self.x;
        let mut max_x = self.x + self.width;
        let mut min_y = self.y;
        let mut max_y = self.y + self.height;
        for v in vecs {
            min_x = mathf::java_fmin(min_x, v.x);
            max_x = mathf::java_fmax(max_x, v.x);
            min_y = mathf::java_fmin(min_y, v.y);
            max_y = mathf::java_fmax(max_y, v.y);
        }
        self.x = min_x;
        self.width = max_x - min_x;
        self.y = min_y;
        self.height = max_y - min_y;
        self
    }

    /// Width / height, or NaN if the height is 0.
    pub fn get_aspect_ratio(&self) -> f32 {
        if self.height == 0.0 { f32::NAN } else { self.width / self.height }
    }

    pub fn get_center<'a>(&self, vector: &'a mut Vec2) -> &'a mut Vec2 {
        vector.x = self.x + self.width / 2.0;
        vector.y = self.y + self.height / 2.0;
        vector
    }

    pub fn set_center(&mut self, x: f32, y: f32) -> &mut Self {
        let (w, h) = (self.width, self.height);
        self.set_position(x - w / 2.0, y - h / 2.0)
    }

    /// `setCenter(Vec2 position)`
    pub fn set_center_v(&mut self, position: &Vec2) -> &mut Self {
        self.set_center(position.x, position.y)
    }

    /// Fits this rectangle around another rectangle while maintaining aspect ratio.
    pub fn fit_outside(&mut self, rect: &Rect) -> &mut Self {
        let ratio = self.get_aspect_ratio();
        if ratio > rect.get_aspect_ratio() {
            self.set_size(rect.height * ratio, rect.height);
        } else {
            self.set_size(rect.width, rect.width / ratio);
        }
        let (w, h) = (self.width, self.height);
        self.set_position((rect.x + rect.width / 2.0) - w / 2.0, (rect.y + rect.height / 2.0) - h / 2.0)
    }

    /// Fits this rectangle into another rectangle while maintaining aspect ratio.
    pub fn fit_inside(&mut self, rect: &Rect) -> &mut Self {
        let ratio = self.get_aspect_ratio();
        if ratio < rect.get_aspect_ratio() {
            self.set_size(rect.height * ratio, rect.height);
        } else {
            self.set_size(rect.width, rect.width / ratio);
        }
        let (w, h) = (self.width, self.height);
        self.set_position((rect.x + rect.width / 2.0) - w / 2.0, (rect.y + rect.height / 2.0) - h / 2.0)
    }

    /// Sets this rectangle from the "[x,y,width,height]" form of `to_string`. Panics if malformed.
    pub fn from_string(&mut self, v: &str) -> &mut Self {
        let u = utf16(v);
        let find = |from: i32| -> i32 {
            (from.max(0) as usize..u.len()).find(|&i| u[i] == b',' as u16).map_or(-1, |i| i as i32)
        };
        let s0 = find(1);
        let s1 = find(s0 + 1);
        let s2 = find(s1 + 1);
        if s0 != -1 && s1 != -1 && s2 != -1 && u.first() == Some(&(b'[' as u16)) && u.last() == Some(&(b']' as u16)) {
            let parts = (
                parse_float(&substring(v, 1, s0)),
                parse_float(&substring(v, s0 + 1, s1)),
                parse_float(&substring(v, s1 + 1, s2)),
                parse_float(&substring(v, s2 + 1, u.len() as i32 - 1)),
            );
            if let (Ok(x), Ok(y), Ok(width), Ok(height)) = parts {
                return self.set(x, y, width, height);
            }
        }
        panic!("ArcRuntimeException: Malformed Rectangle: {v}");
    }

    pub fn area(&self) -> f32 {
        self.width * self.height
    }

    pub fn perimeter(&self) -> f32 {
        2.0 * (self.width + self.height)
    }
}

impl Shape2D for Rect {
    fn contains(&self, x: f32, y: f32) -> bool {
        self.x <= x && self.x + self.width >= x && self.y <= y && self.y + self.height >= y
    }
}

impl JavaHash for Rect {
    fn java_hash(&self) -> i32 {
        let prime = 31i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.height));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.width));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.x));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.y));
        result
    }
}

impl PartialEq for Rect {
    /// Java `equals`: raw bit comparison.
    fn eq(&self, o: &Self) -> bool {
        float_to_raw_int_bits(self.height) == float_to_raw_int_bits(o.height)
            && float_to_raw_int_bits(self.width) == float_to_raw_int_bits(o.width)
            && float_to_raw_int_bits(self.x) == float_to_raw_int_bits(o.x)
            && float_to_raw_int_bits(self.y) == float_to_raw_int_bits(o.y)
    }
}

impl fmt::Display for Rect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{},{},{},{}]",
            float_to_string(self.x),
            float_to_string(self.y),
            float_to_string(self.width),
            float_to_string(self.height)
        )
    }
}
