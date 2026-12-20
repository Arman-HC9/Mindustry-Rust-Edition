// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/CacheBatch.java

//! A batch that records sprites into a `SpriteCache` instead of drawing them.

use std::cell::RefCell;
use std::rc::Rc;

use super::batch::{Batch, BatchBase, ShaderRef};
use super::sprite_cache::SpriteCache;
use super::texture_region::TextureRegion;
use crate::graphics::texture::Texture;
use crate::math::mat::Mat;

pub struct CacheBatch {
    base: BatchBase,
    pub cache: RefCell<SpriteCache>,
}

impl CacheBatch {
    /// `CacheBatch(int size)`
    pub fn new_size(size: i32) -> Self {
        Self::new(SpriteCache::new_size(size, false))
    }

    pub fn new(cache: SpriteCache) -> Self {
        CacheBatch { base: BatchBase::default(), cache: RefCell::new(cache) }
    }

    pub fn begin_cache(&self) {
        self.cache.borrow_mut().begin_cache();
    }

    pub fn end_cache(&self) -> i32 {
        self.cache.borrow_mut().end_cache()
    }

    pub fn begin_draw(&self) {
        self.cache.borrow_mut().begin();
    }

    pub fn end_draw(&self) {
        self.cache.borrow_mut().end();
    }

    pub fn draw_cache(&self, id: i32) {
        self.cache.borrow_mut().draw(id);
    }
}

impl Batch for CacheBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn flush(&self) {
        //does nothing, since flushing like this isn't needed
    }

    fn set_packed_color(&self, color: f32) {
        self.cache.borrow_mut().set_packed_color(color);
    }

    fn get_packed_color(&self) -> f32 {
        self.cache.borrow().get_packed_color()
    }

    fn set_projection(&self, projection: &Mat) {
        self.cache.borrow_mut().set_projection_matrix(projection);
    }

    fn draw_vertices(&self, texture: &Rc<Texture>, sprite_vertices: &[f32], offset: i32, count: i32) {
        //this creates a new array, but considering it's being cached garbage probably isn't important anyway
        let n = (count / 6) as usize;
        let mut vertices = vec![0.0f32; n * 5];
        for i in 0..n {
            let index = offset as usize + i * 6;
            let dest = i * 5;
            vertices[dest..dest + 5].copy_from_slice(&sprite_vertices[index..index + 5]);
        }
        //TODO do some copying to fix this for non-indexed batches
        let len = vertices.len() as i32;
        self.cache.borrow_mut().add(texture, &vertices, 0, len);
    }

    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        self.cache.borrow_mut().add_region_transformed(region, x, y, origin_x, origin_y, width, height, 1.0, 1.0, rotation);
    }

    fn set_shader(&self, shader: Option<ShaderRef>) {
        self.set_shader_apply(shader, true);
    }

    fn set_shader_apply(&self, shader: Option<ShaderRef>, apply: bool) {
        let mut cache = self.cache.borrow_mut();
        let drawing = cache.is_drawing();
        if drawing {
            cache.end();
        }
        cache.set_shader(shader.clone());
        if drawing {
            cache.begin();
        }
        drop(cache);
        if apply {
            if let Some(s) = shader {
                s.apply();
            }
        }
    }

    fn dispose(&self) {
        self.dispose_base();
        self.cache.borrow_mut().dispose();
    }
}
