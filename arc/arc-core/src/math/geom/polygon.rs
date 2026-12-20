// port of: Arc-160.8/arc-core/src/arc/math/geom/Polygon.java

//! A polygon with a position, origin, rotation and scale; the transformed vertices are cached
//! until one of them changes.

use std::cell::{Cell, Ref, RefCell};

use super::geometry::Geometry;
use super::rect::Rect;
use super::shape2_d::Shape2D;
use crate::math::mathf::Mathf;

#[derive(Clone, Debug)]
pub struct Polygon {
    local_vertices: Vec<f32>,
    world_vertices: RefCell<Vec<f32>>,
    x: f32,
    y: f32,
    origin_x: f32,
    origin_y: f32,
    rotation: f32,
    scale_x: f32,
    scale_y: f32,
    dirty: Cell<bool>,
    bounds: Rect,
}

impl Default for Polygon {
    fn default() -> Self {
        Self::new()
    }
}

impl Polygon {
    /// An empty polygon (no vertices).
    pub fn new() -> Self {
        Polygon {
            local_vertices: Vec::new(),
            world_vertices: RefCell::new(Vec::new()),
            x: 0.0,
            y: 0.0,
            origin_x: 0.0,
            origin_y: 0.0,
            rotation: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            dirty: Cell::new(true),
            bounds: Rect::default(),
        }
    }

    /// `Polygon(float[] vertices)`: panics if fewer than 3 points.
    pub fn with_vertices(vertices: Vec<f32>) -> Self {
        if vertices.len() < 6 {
            panic!("IllegalArgumentException: polygons must contain at least 3 points.");
        }
        Polygon { local_vertices: vertices, ..Self::new() }
    }

    /// The polygon's local vertices without scaling or rotation and without being offset by the position.
    pub fn get_vertices(&self) -> &[f32] {
        &self.local_vertices
    }

    pub fn get_vertices_mut(&mut self) -> &mut Vec<f32> {
        &mut self.local_vertices
    }

    pub fn set_vertices(&mut self, vertices: Vec<f32>) {
        if vertices.len() < 6 {
            panic!("IllegalArgumentException: polygons must contain at least 3 points.");
        }
        self.local_vertices = vertices;
        self.dirty.set(true);
    }

    /// The vertices scaled, rotated and offset by the polygon position.
    pub fn get_transformed_vertices(&self) -> Ref<'_, Vec<f32>> {
        if self.dirty.get() {
            self.dirty.set(false);
            let local = &self.local_vertices;
            let mut world = self.world_vertices.borrow_mut();
            if world.len() != local.len() {
                *world = vec![0.0; local.len()];
            }
            let scale = self.scale_x != 1.0 || self.scale_y != 1.0;
            let rotation = self.rotation;
            let cos = Mathf::cos_deg(rotation);
            let sin = Mathf::sin_deg(rotation);
            let mut i = 0;
            while i < local.len() {
                let mut x = local[i] - self.origin_x;
                let mut y = local[i + 1] - self.origin_y;
                if scale {
                    x *= self.scale_x;
                    y *= self.scale_y;
                }
                if rotation != 0.0 {
                    let old_x = x;
                    x = cos * x - sin * y;
                    y = sin * old_x + cos * y;
                }
                world[i] = self.x + x + self.origin_x;
                world[i + 1] = self.y + y + self.origin_y;
                i += 2;
            }
        }
        self.world_vertices.borrow()
    }

    pub fn set_origin(&mut self, origin_x: f32, origin_y: f32) {
        self.origin_x = origin_x;
        self.origin_y = origin_y;
        self.dirty.set(true);
    }

    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        self.dirty.set(true);
    }

    pub fn translate(&mut self, x: f32, y: f32) {
        self.x += x;
        self.y += y;
        self.dirty.set(true);
    }

    pub fn rotate(&mut self, degrees: f32) {
        self.rotation += degrees;
        self.dirty.set(true);
    }

    pub fn set_scale(&mut self, scale_x: f32, scale_y: f32) {
        self.scale_x = scale_x;
        self.scale_y = scale_y;
        self.dirty.set(true);
    }

    pub fn scale(&mut self, amount: f32) {
        self.scale_x += amount;
        self.scale_y += amount;
        self.dirty.set(true);
    }

    /// Marks the transformed vertices for recomputation (after editing the local vertices in place).
    pub fn dirty(&mut self) {
        self.dirty.set(true);
    }

    /// The area of this polygon.
    pub fn area(&self) -> f32 {
        let vertices = self.get_transformed_vertices();
        Geometry::polygon_area(&vertices, 0, vertices.len() as i32)
    }

    /// The axis-aligned bounding rectangle of the transformed vertices.
    pub fn get_bounding_rectangle(&mut self) -> &Rect {
        let (min_x, min_y, max_x, max_y) = {
            let vertices = self.get_transformed_vertices();
            let mut min_x = vertices[0];
            let mut min_y = vertices[1];
            let mut max_x = vertices[0];
            let mut max_y = vertices[1];
            let mut i = 2;
            while i < vertices.len() {
                min_x = if min_x > vertices[i] { vertices[i] } else { min_x };
                min_y = if min_y > vertices[i + 1] { vertices[i + 1] } else { min_y };
                max_x = if max_x < vertices[i] { vertices[i] } else { max_x };
                max_y = if max_y < vertices[i + 1] { vertices[i + 1] } else { max_y };
                i += 2;
            }
            (min_x, min_y, max_x, max_y)
        };
        self.bounds.x = min_x;
        self.bounds.y = min_y;
        self.bounds.width = max_x - min_x;
        self.bounds.height = max_y - min_y;
        &self.bounds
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
        self.dirty.set(true);
    }

    pub fn get_scale_x(&self) -> f32 {
        self.scale_x
    }

    pub fn get_scale_y(&self) -> f32 {
        self.scale_y
    }
}

impl Shape2D for Polygon {
    /// Even-odd ray casting test on the transformed vertices.
    fn contains(&self, x: f32, y: f32) -> bool {
        let vertices = self.get_transformed_vertices();
        let num_floats = vertices.len();
        let mut intersects = 0;
        let mut i = 0;
        while i < num_floats {
            let x1 = vertices[i];
            let y1 = vertices[i + 1];
            let x2 = vertices[(i + 2) % num_floats];
            let y2 = vertices[(i + 3) % num_floats];
            if ((y1 <= y && y < y2) || (y2 <= y && y < y1)) && x < ((x2 - x1) / (y2 - y1) * (y - y1) + x1) {
                intersects += 1;
            }
            i += 2;
        }
        (intersects & 1) == 1
    }
}
