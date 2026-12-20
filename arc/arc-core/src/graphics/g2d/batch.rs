// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/Batch.java

//! The base of sprite batches: state shared by all batches (z, color, blending, matrices, shaders) and the drawing operations
//! that `Draw`/`Fill`/`Lines` call on `Core.batch`.
//!
//! Port notes: `Core.batch` is shared and re-entered (a deferred `Draw.draw(z, Runnable)` request draws through `Core.batch`
//! while the batch flushes), so every method takes `&self` and the state is interior-mutable (`Cell`/`RefCell`, never kept
//! borrowed across a callback). The Java abstract class is the [`BatchBase`] state plus the [`Batch`] trait, whose default
//! methods are the Java base implementations (`*_base` for the ones subclasses call through `super`). A Java `Texture`
//! reference is an `Rc<Texture>` (identity = `Rc::ptr_eq`), a `Shader` reference an `Rc<dyn ShaderImpl>`.

use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;

use crate::graphics::blending::Blending;
use crate::graphics::color::{clearFloatBits, whiteFloatBits};
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::graphics::gl::shader::ShaderImpl;
use crate::graphics::texture::Texture;
use crate::math::mat::Mat;

/// `java.lang.Runnable` (a deferred draw request).
pub type Runnable = Rc<dyn Fn()>;

/// A shared `Shader` reference.
pub type ShaderRef = Rc<dyn ShaderImpl>;

/// `Texture == Texture` (reference identity) on nullable references.
pub fn same_texture(a: Option<&Rc<Texture>>, b: Option<&Rc<Texture>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

/// `Shader == Shader` (reference identity) on nullable references.
pub fn same_shader(a: Option<&ShaderRef>, b: Option<&ShaderRef>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)),
        _ => false,
    }
}

/// The fields of the Java `Batch`.
pub struct BatchBase {
    pub z: Cell<f32>,
    pub idx: Cell<i32>,
    pub last_texture: RefCell<Option<Rc<Texture>>>,
    pub apply: Cell<bool>,
    pub transform_matrix: RefCell<Mat>,
    pub projection_matrix: RefCell<Mat>,
    pub combined_matrix: RefCell<Mat>,
    pub blending: Cell<Blending>,
    pub shader: RefCell<Option<ShaderRef>>,
    pub custom_shader: RefCell<Option<ShaderRef>>,
    pub owns_shader: Cell<bool>,
    pub color_packed: Cell<f32>,
    pub mix_color_packed: Cell<f32>,
}

impl Default for BatchBase {
    fn default() -> Self {
        BatchBase {
            z: Cell::new(0.0),
            idx: Cell::new(0),
            last_texture: RefCell::new(None),
            apply: Cell::new(false),
            transform_matrix: RefCell::new(Mat::new()),
            projection_matrix: RefCell::new(Mat::new()),
            combined_matrix: RefCell::new(Mat::new()),
            blending: Cell::new(Blending::normal),
            shader: RefCell::new(None),
            custom_shader: RefCell::new(None),
            owns_shader: Cell::new(false),
            color_packed: Cell::new(whiteFloatBits()),
            mix_color_packed: Cell::new(clearFloatBits()),
        }
    }
}

pub trait Batch {
    fn base(&self) -> &BatchBase;

    /// `z(float z)`
    fn z(&self, z: f32) {
        self.base().z.set(z);
    }

    /// Enables or disables Z-sorting. Flushes the batch. Only does something on supported batches.
    fn set_sort(&self, _sort: bool) {}

    fn set_packed_color(&self, packed_color: f32) {
        self.base().color_packed.set(packed_color);
    }

    fn get_packed_color(&self) -> f32 {
        self.base().color_packed.get()
    }

    fn set_packed_mix_color(&self, packed_color: f32) {
        self.base().mix_color_packed.set(packed_color);
    }

    fn get_packed_mix_color(&self) -> f32 {
        self.base().mix_color_packed.get()
    }

    /// `draw(Texture texture, float[] spriteVertices, int offset, int count)`
    fn draw_vertices(&self, texture: &Rc<Texture>, sprite_vertices: &[f32], offset: i32, count: i32);

    /// `draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation)`
    #[allow(clippy::too_many_arguments)]
    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32);

    /// `draw(Runnable request)`
    fn draw_run(&self, request: Runnable) {
        request();
    }

    fn flush(&self);

    /// Discards any pending sprites.
    fn discard(&self) {
        self.base().idx.set(0);
    }

    fn set_blending(&self, blending: Blending) {
        self.set_blending_base(blending);
    }

    /// `Batch.setBlending` (the `super` implementation).
    fn set_blending_base(&self, blending: Blending) {
        if self.base().blending.get() != blending {
            self.flush();
        }
        self.base().blending.set(blending);
    }

    fn get_blending(&self) -> Blending {
        self.base().blending.get()
    }

    fn dispose(&self) {
        self.dispose_base();
    }

    /// `Batch.dispose` (the `super` implementation).
    fn dispose_base(&self) {
        let b = self.base();
        if b.owns_shader.get() {
            if let Some(s) = b.shader.borrow().as_ref() {
                s.shader().dispose();
            }
        }
    }

    /// `getProjection()`: the live projection matrix (do not keep the borrow across draws).
    fn get_projection(&self) -> RefMut<'_, Mat> {
        self.base().projection_matrix.borrow_mut()
    }

    /// `getTransform()`: the live transform matrix (do not keep the borrow across draws).
    fn get_transform(&self) -> RefMut<'_, Mat> {
        self.base().transform_matrix.borrow_mut()
    }

    fn set_projection(&self, projection: &Mat) {
        self.flush();
        self.base().projection_matrix.borrow_mut().set(projection);
    }

    fn set_transform(&self, transform: &Mat) {
        self.flush();
        self.base().transform_matrix.borrow_mut().set(transform);
    }

    fn setup_matrices(&self) {
        let b = self.base();
        {
            let mut combined = b.combined_matrix.borrow_mut();
            combined.set(&b.projection_matrix.borrow()).mul(&b.transform_matrix.borrow());
        }
        if let Some(shader) = self.get_shader() {
            shader.shader().set_uniform_matrix4("u_projTrans", &b.combined_matrix.borrow());
        }
    }

    fn switch_texture(&self, texture: &Rc<Texture>) {
        self.flush();
        *self.base().last_texture.borrow_mut() = Some(texture.clone());
    }

    /// `setShader(Shader shader)`
    fn set_shader(&self, shader: Option<ShaderRef>) {
        self.set_shader_apply(shader, true);
    }

    /// `setShader(Shader shader, boolean apply)`
    fn set_shader_apply(&self, shader: Option<ShaderRef>, apply: bool) {
        self.set_shader_apply_base(shader, apply);
    }

    /// `Batch.setShader(Shader, boolean)` (the `super` implementation).
    fn set_shader_apply_base(&self, shader: Option<ShaderRef>, apply: bool) {
        self.flush();
        *self.base().custom_shader.borrow_mut() = shader;
        self.base().apply.set(apply);
    }

    fn get_shader(&self) -> Option<ShaderRef> {
        let b = self.base();
        b.custom_shader.borrow().clone().or_else(|| b.shader.borrow().clone())
    }
}
