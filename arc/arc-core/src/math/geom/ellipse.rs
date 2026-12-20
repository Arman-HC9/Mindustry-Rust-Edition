// port of: Arc-160.8/arc-core/src/arc/math/geom/Ellipse.java

//! A convenient 2D ellipse class, based on the circle class.

use super::circle::Circle;
use super::shape2_d::Shape2D;
use super::vec2::Vec2;
use crate::math::mathf;
use crate::rt::java::{JavaHash, float_to_raw_int_bits};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ellipse {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Ellipse {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Ellipse { x, y, width, height }
    }

    /// `Ellipse(Vec2 position, float width, float height)`
    pub fn at(position: &Vec2, width: f32, height: f32) -> Self {
        Ellipse::new(position.x, position.y, width, height)
    }

    /// `Ellipse(Vec2 position, Vec2 size)`
    pub fn at_size(position: &Vec2, size: &Vec2) -> Self {
        Ellipse::new(position.x, position.y, size.x, size.y)
    }

    /// `Ellipse(Circle circle)`
    pub fn from_circle(circle: &Circle) -> Self {
        Ellipse::new(circle.x, circle.y, circle.radius * 2.0, circle.radius * 2.0)
    }

    pub fn set(&mut self, x: f32, y: f32, width: f32, height: f32) {
        *self = Ellipse::new(x, y, width, height);
    }

    /// `set(Ellipse ellipse)`
    pub fn set_ellipse(&mut self, ellipse: &Ellipse) {
        *self = *ellipse;
    }

    /// `set(Circle circle)`
    pub fn set_circle(&mut self, circle: &Circle) {
        *self = Self::from_circle(circle);
    }

    /// `set(Vec2 position, Vec2 size)`
    pub fn set_vecs(&mut self, position: &Vec2, size: &Vec2) {
        *self = Self::at_size(position, size);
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

    pub fn set_size(&mut self, width: f32, height: f32) -> &mut Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn area(&self) -> f32 {
        mathf::PI * (self.width * self.height) / 4.0
    }

    /// Approximation of the circumference (Ramanujan).
    pub fn circumference(&self) -> f32 {
        let a = self.width / 2.0;
        let b = self.height / 2.0;
        if a * 3.0 > b || b * 3.0 > a {
            (mathf::PI as f64 * ((3.0 * (a + b)) as f64 - (((3.0 * a + b) * (a + 3.0 * b)) as f64).sqrt())) as f32
        } else {
            (mathf::PI2 as f64 * (((a * a + b * b) / 2.0) as f64).sqrt()) as f32
        }
    }
}

impl Shape2D for Ellipse {
    fn contains(&self, x: f32, y: f32) -> bool {
        let x = x - self.x;
        let y = y - self.y;
        (x * x) / (self.width * 0.5 * self.width * 0.5) + (y * y) / (self.height * 0.5 * self.height * 0.5) <= 1.0
    }
}

impl JavaHash for Ellipse {
    fn java_hash(&self) -> i32 {
        let prime = 53i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.height));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.width));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.x));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.y));
        result
    }
}
