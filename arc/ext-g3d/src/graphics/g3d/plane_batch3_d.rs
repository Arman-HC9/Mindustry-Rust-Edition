// port of: Arc-160.8/extensions/g3d/src/arc/graphics/g3d/PlaneBatch3D.java

//! A `Batch` that draws 2D sprites onto a plane in 3D space (origin, up and right vectors), through a `VertexBatch3D`.
//!
//! Port notes: a `Batch` (`&self` methods): the vertex batch and the plane vectors are in cells.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::sprite_batch::SPRITE_SIZE;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::texture::Texture;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;

use crate::graphics::g3d::vertex_batch3_d::VertexBatch3D;
use crate::math::geom::mat3_d::Mat3D;

pub struct PlaneBatch3D {
    pub base: BatchBase,
    up: Cell<Vec3>,
    right: Cell<Vec3>,
    origin: Cell<Vec3>,
    batch: RefCell<VertexBatch3D>,
    scaling: Cell<f32>,
}

impl PlaneBatch3D {
    pub fn new() -> Self {
        Self::with_vertices(5000)
    }

    /// `PlaneBatch3D(int vertices)`
    pub fn with_vertices(vertices: i32) -> Self {
        PlaneBatch3D {
            base: BatchBase::default(),
            up: Cell::new(Vec3::default()),
            right: Cell::new(Vec3::default()),
            origin: Cell::new(Vec3::default()),
            batch: RefCell::new(VertexBatch3D::with_max(vertices, false, true, 1)),
            scaling: Cell::new(1.0),
        }
    }

    pub fn set_scaling(&self, scaling: f32) {
        self.scaling.set(scaling);
    }

    pub fn set_plane(&self, origin: &Vec3, up: &Vec3, right: &Vec3) {
        self.origin.set(*origin);
        let mut u = *up;
        u.nor();
        self.up.set(u);
        let mut r = *right;
        r.nor();
        self.right.set(r);
    }

    pub fn proj(&self, mat: &Mat3D) {
        self.batch.borrow_mut().set_proj(mat);
    }

    fn check_flush(&self) {
        if self.base.idx.get() >= self.batch.borrow().get_max_vertices() / 6 / 6 {
            self.flush();
        }
    }

    fn vertex(&self, x1: f32, y1: f32, c1: f32, u1: f32, v1: f32) {
        let scaling = self.scaling.get();
        let mut vec = self.origin.get();
        vec.add_scl(&self.right.get(), x1 * scaling).add_scl(&self.up.get(), y1 * scaling);
        //format: xyzcuv
        let vertex = [vec.x, vec.y, vec.z, c1, u1, v1];
        self.batch.borrow_mut().vertex_floats(&vertex);
    }
}

impl Default for PlaneBatch3D {
    fn default() -> Self {
        Self::new()
    }
}

impl Batch for PlaneBatch3D {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn flush(&self) {
        let last = self.base.last_texture.borrow().clone();
        let Some(last_texture) = last else { return };
        if self.base.idx.get() == 0 {
            return;
        }

        //disable depth mask when flushing to prevent Z fighting
        Gl::depth_mask(false);
        last_texture.bind();
        self.batch.borrow_mut().flush(Gl::triangles);
        self.base.idx.set(0);
        Gl::depth_mask(true);
    }

    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: texture is null"));
        let same = self.base.last_texture.borrow().as_ref().is_some_and(|t| Rc::ptr_eq(t, &texture));
        if !same {
            self.switch_texture(&texture);
        }

        self.check_flush();

        let world_origin_x = x + origin_x;
        let world_origin_y = y + origin_y;
        let fx = -origin_x;
        let fy = -origin_y;
        let fx2 = width - origin_x;
        let fy2 = height - origin_y;

        // rotate
        let cos = Mathf::cos_deg(rotation);
        let sin = Mathf::sin_deg(rotation);

        let mut x1 = cos * fx - sin * fy;
        let mut y1 = sin * fx + cos * fy;

        let mut x2 = cos * fx - sin * fy2;
        let mut y2 = sin * fx + cos * fy2;

        let mut x3 = cos * fx2 - sin * fy2;
        let mut y3 = sin * fx2 + cos * fy2;

        let mut x4 = x1 + (x3 - x2);
        let mut y4 = y3 - (y2 - y1);

        x1 += world_origin_x;
        y1 += world_origin_y;
        x2 += world_origin_x;
        y2 += world_origin_y;
        x3 += world_origin_x;
        y3 += world_origin_y;
        x4 += world_origin_x;
        y4 += world_origin_y;

        let u = region.u;
        let v = region.v2;
        let u2 = region.u2;
        let v2 = region.v;

        let color = self.base.color_packed.get();

        self.vertex(x2, y2, color, u, v2);
        self.vertex(x1, y1, color, u, v);
        self.vertex(x3, y3, color, u2, v2);

        self.vertex(x4, y4, color, u2, v);
        self.vertex(x3, y3, color, u2, v2);
        self.vertex(x1, y1, color, u, v);
        self.base.idx.set(self.base.idx.get() + 1);
    }

    fn draw_vertices(&self, texture: &Rc<Texture>, v: &[f32], offset: i32, count: i32) {
        let same = self.base.last_texture.borrow().as_ref().is_some_and(|t| Rc::ptr_eq(t, texture));
        if !same {
            self.switch_texture(texture);
        }

        let mut i = offset as usize;
        while (i as i32) < count {
            self.check_flush();
            self.vertex(v[i], v[i + 1], v[i + 2], v[i + 3], v[i + 4]);
            self.vertex(v[i + 12], v[i + 13], v[i + 14], v[i + 15], v[i + 16]);
            self.vertex(v[i + 6], v[i + 7], v[i + 8], v[i + 9], v[i + 10]);

            self.vertex(v[i + 12], v[i + 13], v[i + 14], v[i + 15], v[i + 16]);
            self.vertex(v[i], v[i + 1], v[i + 2], v[i + 3], v[i + 4]);
            self.vertex(v[i + 18], v[i + 19], v[i + 20], v[i + 21], v[i + 22]);
            self.base.idx.set(self.base.idx.get() + 1);
            i += SPRITE_SIZE as usize;
        }
    }
}
