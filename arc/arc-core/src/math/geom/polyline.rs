// port of: Arc-160.8/arc-core/src/arc/math/geom/Polyline.java

//! An open polyline with a position, origin, rotation and scale. Contains nothing (`contains` is false).

use super::shape2_d::Shape2D;
use crate::math::mathf::Mathf;

#[derive(Clone, Debug)]
pub struct Polyline {
    local_vertices: Vec<f32>,
    world_vertices: Vec<f32>,
    x: f32,
    y: f32,
    origin_x: f32,
    origin_y: f32,
    rotation: f32,
    scale_x: f32,
    scale_y: f32,
    length: f32,
    scaled_length: f32,
    calculate_scaled_length: bool,
    calculate_length: bool,
    dirty: bool,
}

impl Default for Polyline {
    fn default() -> Self {
        Self::new()
    }
}

impl Polyline {
    pub fn new() -> Self {
        Polyline {
            local_vertices: Vec::new(),
            world_vertices: Vec::new(),
            x: 0.0,
            y: 0.0,
            origin_x: 0.0,
            origin_y: 0.0,
            rotation: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            length: 0.0,
            scaled_length: 0.0,
            calculate_scaled_length: true,
            calculate_length: true,
            dirty: true,
        }
    }

    /// `Polyline(float[] vertices)`: panics if fewer than 2 points.
    pub fn with_vertices(vertices: Vec<f32>) -> Self {
        if vertices.len() < 4 {
            panic!("IllegalArgumentException: polylines must contain at least 2 points.");
        }
        Polyline { local_vertices: vertices, ..Self::new() }
    }

    /// The polyline's local vertices without scaling or rotation and without being offset by the position.
    pub fn get_vertices(&self) -> &[f32] {
        &self.local_vertices
    }

    pub fn set_vertices(&mut self, vertices: Vec<f32>) {
        if vertices.len() < 4 {
            panic!("IllegalArgumentException: polylines must contain at least 2 points.");
        }
        self.local_vertices = vertices;
        self.dirty = true;
    }

    /// The vertices scaled, rotated and offset by the position. The returned array keeps its
    /// largest size so far, as in Java (it may be longer than the local vertices).
    pub fn get_transformed_vertices(&mut self) -> &[f32] {
        if !self.dirty {
            return &self.world_vertices;
        }
        self.dirty = false;
        if self.world_vertices.len() < self.local_vertices.len() {
            self.world_vertices = vec![0.0; self.local_vertices.len()];
        }
        let scale = self.scale_x != 1.0 || self.scale_y != 1.0;
        let rotation = self.rotation;
        let cos = Mathf::cos_deg(rotation);
        let sin = Mathf::sin_deg(rotation);
        let mut i = 0;
        while i < self.local_vertices.len() {
            let mut x = self.local_vertices[i] - self.origin_x;
            let mut y = self.local_vertices[i + 1] - self.origin_y;
            if scale {
                x *= self.scale_x;
                y *= self.scale_y;
            }
            if rotation != 0.0 {
                let old_x = x;
                x = cos * x - sin * y;
                y = sin * old_x + cos * y;
            }
            self.world_vertices[i] = self.x + x + self.origin_x;
            self.world_vertices[i + 1] = self.y + y + self.origin_y;
            i += 2;
        }
        &self.world_vertices
    }

    /// The euclidean length of the polyline without scaling (cached until `calculate_length`).
    pub fn get_length(&mut self) -> f32 {
        if !self.calculate_length {
            return self.length;
        }
        self.calculate_length = false;
        self.length = 0.0;
        let v = &self.local_vertices;
        let mut i = 0;
        while i + 2 < v.len() {
            let x = v[i + 2] - v[i];
            let y = v[i + 1] - v[i + 3];
            self.length += ((x * x + y * y) as f64).sqrt() as f32;
            i += 2;
        }
        self.length
    }

    /// The euclidean length of the polyline with scaling.
    pub fn get_scaled_length(&mut self) -> f32 {
        if !self.calculate_scaled_length {
            return self.scaled_length;
        }
        self.calculate_scaled_length = false;
        self.scaled_length = 0.0;
        let v = &self.local_vertices;
        let mut i = 0;
        while i + 2 < v.len() {
            let x = v[i + 2] * self.scale_x - v[i] * self.scale_x;
            let y = v[i + 1] * self.scale_y - v[i + 3] * self.scale_y;
            self.scaled_length += ((x * x + y * y) as f64).sqrt() as f32;
            i += 2;
        }
        self.scaled_length
    }

    pub fn get_x(&self) -> f32 {
        self.x
    }

    pub fn get_y(&self) -> f32 {
        self.y
    }

    pub fn get_origin_x(&self) -> f32 {
        self.origin_x
    }

    pub fn get_origin_y(&self) -> f32 {
        self.origin_y
    }

    pub fn get_rotation(&self) -> f32 {
        self.rotation
    }

    pub fn set_rotation(&mut self, degrees: f32) {
        self.rotation = degrees;
        self.dirty = true;
    }

    pub fn get_scale_x(&self) -> f32 {
        self.scale_x
    }

    pub fn get_scale_y(&self) -> f32 {
        self.scale_y
    }

    pub fn set_origin(&mut self, origin_x: f32, origin_y: f32) {
        self.origin_x = origin_x;
        self.origin_y = origin_y;
        self.dirty = true;
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.dirty = true;
    }

    pub fn rotate(&mut self, degrees: f32) {
        self.rotation += degrees;
        self.dirty = true;
    }

    pub fn set_scale(&mut self, scale_x: f32, scale_y: f32) {
        self.scale_x = scale_x;
        self.scale_y = scale_y;
        self.dirty = true;
        self.calculate_scaled_length = true;
    }

    pub fn scale(&mut self, amount: f32) {
        self.scale_x += amount;
        self.scale_y += amount;
        self.dirty = true;
        self.calculate_scaled_length = true;
    }

    /// Forces the length to be recomputed.
    pub fn calculate_length(&mut self) {
        self.calculate_length = true;
    }

    /// Forces the scaled length to be recomputed.
    pub fn calculate_scaled_length(&mut self) {
        self.calculate_scaled_length = true;
    }

    pub fn dirty(&mut self) {
        self.dirty = true;
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        self.x += x;
        self.y += y;
        self.dirty = true;
    }
}

impl Shape2D for Polyline {
    fn contains_point(&self, _point: &super::vec2::Vec2) -> bool {
        false
    }

    fn contains(&self, _x: f32, _y: f32) -> bool {
        false
    }
}
