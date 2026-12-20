// port of: Arc-160.8/arc-core/src/arc/math/geom/Circle.java

//! A convenient 2D circle class.

use std::fmt;

use super::shape2_d::Shape2D;
use super::vec2::Vec2;
use crate::math::mathf::{self, Mathf};
use crate::rt::java::{JavaHash, float_to_raw_int_bits, float_to_string};

#[derive(Clone, Copy, Debug, Default)]
pub struct Circle {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

impl Circle {
    pub const fn new(x: f32, y: f32, radius: f32) -> Self {
        Circle { x, y, radius }
    }

    /// `Circle(Vec2 position, float radius)`
    pub fn at(position: &Vec2, radius: f32) -> Self {
        Circle { x: position.x, y: position.y, radius }
    }

    /// `Circle(Vec2 center, Vec2 edge)`
    pub fn from_edge(center: &Vec2, edge: &Vec2) -> Self {
        Circle { x: center.x, y: center.y, radius: Mathf::len(center.x - edge.x, center.y - edge.y) }
    }

    pub fn set(&mut self, x: f32, y: f32, radius: f32) -> &mut Self {
        self.x = x;
        self.y = y;
        self.radius = radius;
        self
    }

    /// `set(Vec2 position, float radius)`
    pub fn set_at(&mut self, position: &Vec2, radius: f32) -> &mut Self {
        self.set(position.x, position.y, radius)
    }

    /// `set(Circle circle)`
    pub fn set_circle(&mut self, circle: &Circle) -> &mut Self {
        *self = *circle;
        self
    }

    /// `set(Vec2 center, Vec2 edge)`
    pub fn set_edge(&mut self, center: &Vec2, edge: &Vec2) -> &mut Self {
        *self = Self::from_edge(center, edge);
        self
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

    pub fn set_x(&mut self, x: f32) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: f32) {
        self.y = y;
    }

    pub fn set_radius(&mut self, radius: f32) {
        self.radius = radius;
    }

    /// `contains(Circle c)`: whether the other circle is fully inside this one.
    pub fn contains_circle(&self, c: &Circle) -> bool {
        let radius_diff = self.radius - c.radius;
        if radius_diff < 0.0 {
            return false; // Can't contain bigger circle
        }
        let dx = self.x - c.x;
        let dy = self.y - c.y;
        let dst = dx * dx + dy * dy;
        let radius_sum = self.radius + c.radius;
        !(radius_diff * radius_diff < dst) && (dst < radius_sum * radius_sum)
    }

    pub fn overlaps(&self, c: &Circle) -> bool {
        let dx = self.x - c.x;
        let dy = self.y - c.y;
        let distance = dx * dx + dy * dy;
        let radius_sum = self.radius + c.radius;
        distance < radius_sum * radius_sum
    }

    pub fn circumference(&self) -> f32 {
        self.radius * mathf::PI2
    }

    pub fn area(&self) -> f32 {
        self.radius * self.radius * mathf::PI
    }
}

impl Shape2D for Circle {
    fn contains_point(&self, point: &Vec2) -> bool {
        let dx = self.x - point.x;
        let dy = self.y - point.y;
        dx * dx + dy * dy <= self.radius * self.radius
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        let x = self.x - x;
        let y = self.y - y;
        x * x + y * y <= self.radius * self.radius
    }
}

impl PartialEq for Circle {
    fn eq(&self, c: &Self) -> bool {
        self.x == c.x && self.y == c.y && self.radius == c.radius
    }
}

impl JavaHash for Circle {
    fn java_hash(&self) -> i32 {
        let prime = 41i32;
        let mut result = 1i32;
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.radius));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.x));
        result = prime.wrapping_mul(result).wrapping_add(float_to_raw_int_bits(self.y));
        result
    }
}

impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{},{}", float_to_string(self.x), float_to_string(self.y), float_to_string(self.radius))
    }
}
