// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/SpriteCache.java

//! Draws 2D images, optimized for geometry that does not change. Sprites and/or textures are cached and given an ID, which can
//! later be used for drawing. The size, color, and texture region for each cached image cannot be modified. This information is
//! stored in video memory and does not have to be sent to the GPU each time it is drawn.
//!
//! To cache sprites or textures, first call `beginCache()`, then call the appropriate add method to define the
//! images. To complete the cache, call `endCache()` and store the returned cache ID.
//!
//! To draw with SpriteCache, first call `begin()`, then call `draw(int)` with a cache ID. When SpriteCache drawing
//! is complete, call `end()`.
//!
//! By default, SpriteCache draws using screen coordinates and uses an x-axis pointing to the right, an y-axis pointing upwards
//! and the origin is the bottom left corner of the screen. The default transformation and projection matrices can be changed. If
//! the screen is resized, the SpriteCache's matrices must be updated.
//!
//! Note that SpriteCache does not manage blending. You will need to enable blending (*Gdx.gl.glEnable(GL20.GL_BLEND);*) and
//! set the blend func manually as needed before calling `draw(int)`.
//!
//! SpriteCache is managed. If the OpenGL context is lost and the restored, all OpenGL resources a SpriteCache uses internally are
//! restored.
//!
//! SpriteCache is a reasonably heavyweight object. Typically only one instance should be used for an entire application.
//!
//! SpriteCache works with OpenGL ES 1.x and 2.0. For 2.0, it uses its own custom shader to draw.
//!
//! SpriteCache must be disposed once it is no longer needed.
//! @author Nathan Sweet
//!
//! Port notes: shaders are `ShaderRef`s (the default shader is a thread-local singleton, compared by identity).

use std::cell::RefCell;
use std::rc::Rc;

use super::batch::{same_shader, same_texture, ShaderRef};
use super::texture_region::TextureRegion;
use crate::application::ApplicationType;
use crate::core::Core;
use crate::graphics::color::{whiteFloatBits, Color};
use crate::graphics::gl::shader::Shader;
use crate::graphics::gl::sprite_indices::SpriteIndices;
use crate::graphics::gl_class::Gl;
use crate::graphics::mesh::Mesh;
use crate::graphics::texture::Texture;
use crate::graphics::vertex_attribute::VertexAttribute;
use crate::math::mat::Mat;
use crate::math::mathf::Mathf;
use crate::struct_::int_seq::IntSeq;
use crate::struct_::seq::Seq;

//xy + color + uv
const VERTEX_SIZE: i32 = 2 + 1 + 2;

thread_local! {
    static DEFAULT_SHADER: RefCell<Option<ShaderRef>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug)]
pub struct Cache {
    pub id: i32,
    pub offset: i32,
    pub max_count: i32,
    pub texture_count: i32,
    pub textures: Option<Vec<Rc<Texture>>>,
    pub counts: Vec<i32>,
}

impl Cache {
    fn new(id: i32, offset: i32) -> Self {
        Cache { id, offset, max_count: 0, texture_count: 0, textures: None, counts: Vec::new() }
    }
}

pub struct SpriteCache {
    mesh: Mesh,
    transform_matrix: Mat,
    projection_matrix: Mat,
    combined_matrix: Mat,
    shader: ShaderRef,
    textures: Seq<Rc<Texture>>,
    counts: IntSeq,
    /// Number of render calls since the last `begin()`.
    pub render_calls: i32,
    /// Number of rendering calls, ever. Will not be reset unless set manually.
    pub total_render_calls: i32,
    drawing: bool,
    caches: Seq<Cache>,
    /// index of the cache being defined
    current_cache: Option<usize>,
    color_packed: f32,
    custom_shader: Option<ShaderRef>,
}

impl SpriteCache {
    /// Creates a cache that uses indexed geometry and can contain up to 1000 images.
    pub fn new() -> Self {
        Self::new_size(1000, false)
    }

    /// Creates a cache with the specified size, using a default shader.
    /// @param size The maximum number of images this cache can hold. The memory required to hold the images is allocated up front.
    /// Max of 8191 if indices are used.
    /// @param useIndices If true, indexed geometry will be used.
    pub fn new_size(size: i32, use_indices: bool) -> Self {
        Self::new_full(size, 16, Self::get_default_shader(), use_indices)
    }

    /// Creates a cache with the specified size, using a default shader.
    /// @param size The maximum number of images this cache can hold. The memory required to hold the images is allocated up front.
    /// Max of 8191 if indices are used.
    /// @param cacheSize The initial expected number of caches.
    /// @param useIndices If true, indexed geometry will be used.
    pub fn new_cache_size(size: i32, cache_size: i32, use_indices: bool) -> Self {
        Self::new_full(size, cache_size, Self::get_default_shader(), use_indices)
    }

    /// Creates a cache with the specified size and OpenGL ES 2.0 shader.
    /// @param size The maximum number of images this cache can hold. The memory required to hold the images is allocated up front.
    /// Max of 8191 if indices are used.
    /// @param cacheSize The initial expected number of caches.
    /// @param useIndices If true, indexed geometry will be used.
    pub fn new_full(size: i32, cache_size: i32, shader: ShaderRef, use_indices: bool) -> Self {
        if use_indices && size > 16382 {
            panic!("IllegalArgumentException: Can't have more than 16382 sprites per batch: {size}");
        }

        let mut mesh = Mesh::new(
            true,
            size * if use_indices { 4 } else { 6 },
            0,
            vec![VertexAttribute::position(), VertexAttribute::color(), VertexAttribute::tex_coords()],
        );
        if use_indices {
            mesh.indices = SpriteIndices::get();
        }
        mesh.set_auto_bind(false);

        let mut projection_matrix = Mat::new();
        projection_matrix.set_ortho(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

        SpriteCache {
            mesh,
            transform_matrix: Mat::new(),
            projection_matrix,
            combined_matrix: Mat::new(),
            shader,
            textures: Seq::with_capacity(8),
            counts: IntSeq::with_capacity(8),
            render_calls: 0,
            total_render_calls: 0,
            drawing: false,
            caches: Seq::with_capacity(cache_size),
            current_cache: None,
            color_packed: whiteFloatBits(),
            custom_shader: None,
        }
    }

    pub fn get_default_shader() -> ShaderRef {
        DEFAULT_SHADER.with(|d| {
            d.borrow_mut()
                .get_or_insert_with(|| {
                    let vertex_shader = format!(
                        "attribute vec4 {pos};\n\
attribute vec4 {col};\n\
attribute vec2 {tex}0;\n\
uniform mat4 u_projectionViewMatrix;\n\
varying vec4 v_color;\n\
varying vec2 v_texCoords;\n\
\n\
void main(){{\n   \
v_color = {col};\n   \
v_color.a = v_color.a * (255.0/254.0);\n   \
v_texCoords = {tex}0;\n   \
gl_Position =  u_projectionViewMatrix * {pos};\n\
}}\n",
                        pos = Shader::positionAttribute,
                        col = Shader::colorAttribute,
                        tex = Shader::texcoordAttribute
                    );
                    let fragment_shader = "varying vec4 v_color;\n\
varying vec2 v_texCoords;\n\
uniform sampler2D u_texture;\n\
void main(){\n  \
gl_FragColor = v_color * texture2D(u_texture, v_texCoords);\n\
}";
                    Rc::new(Shader::new(&vertex_shader, fragment_shader))
                })
                .clone()
        })
    }

    pub fn get_caches(&self) -> &Seq<Cache> {
        &self.caches
    }

    /// Sets the color used to tint images when they are added to the SpriteCache. Default is `Color#white`.
    pub fn set_color_rgba(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.color_packed = Color::to_float_bits_f(r, g, b, a);
    }

    /// Sets the color used to tint images when they are added to the SpriteCache. Default is `Color#white`.
    pub fn set_color(&mut self, tint: &Color) {
        self.color_packed = tint.to_float_bits();
    }

    pub fn get_packed_color(&self) -> f32 {
        self.color_packed
    }

    pub fn set_packed_color(&mut self, packed_color: f32) {
        self.color_packed = packed_color;
    }

    fn vertices_per_image(&self) -> i32 {
        if self.mesh.get_num_indices() > 0 { 4 } else { 6 }
    }

    /// Starts the definition of a new cache, allowing the add and `endCache()` methods to be called.
    pub fn begin_cache(&mut self) {
        if self.drawing {
            panic!("IllegalStateException: end must be called before beginCache");
        }
        if self.current_cache.is_some() {
            panic!("IllegalStateException: endCache must be called before begin.");
        }
        let pos = if self.caches.is_empty() { 0 } else { self.caches.peek().offset + self.caches.peek().max_count };
        self.mesh.get_vertices_buffer().set_position(pos);
        let position = self.mesh.get_vertices_buffer().position();
        self.caches.add(Cache::new(self.caches.size(), position));
        self.current_cache = Some(self.caches.size() as usize - 1);
        let buf = self.mesh.get_vertices_buffer();
        let cap = buf.capacity();
        buf.set_limit(cap);
    }

    /// Starts the redefinition of an existing cache, allowing the add and `endCache()` methods to be called. If this is not
    /// the last cache created, it cannot have more entries added to it than when it was first created. To do that, use
    /// `clear()` and then `begin()`.
    pub fn begin_cache_id(&mut self, cache_id: i32) {
        if self.drawing {
            panic!("IllegalStateException: end must be called before beginCache");
        }
        if self.current_cache.is_some() {
            panic!("IllegalStateException: endCache must be called before begin.");
        }
        self.current_cache = Some(cache_id as usize);
        let cache = &mut self.caches.items[cache_id as usize];
        cache.counts.iter_mut().for_each(|c| *c = 0);
        let offset = cache.offset;
        self.mesh.get_vertices_buffer().set_position(offset);
    }

    /// Ends the definition of a cache, returning the cache ID to be used with `draw(int)`.
    pub fn end_cache(&mut self) -> i32 {
        let Some(ci) = self.current_cache else {
            panic!("IllegalStateException: beginCache must be called before endCache.");
        };
        let position = self.mesh.get_vertices_buffer().position();
        let last_bounds = {
            let last = self.caches.peek();
            last.offset + last.max_count
        };
        let cache = &mut self.caches.items[ci];
        let cache_count = position - cache.offset;
        match &mut cache.textures {
            None => {
                // New cache.
                cache.max_count = cache_count;
                cache.texture_count = self.textures.size();
                cache.textures = Some(self.textures.items.clone());
                cache.counts = vec![0; cache.texture_count as usize];
                for i in 0..self.counts.size {
                    cache.counts[i as usize] = self.counts.get(i);
                }
            }
            Some(textures) => {
                // Redefine existing cache.
                if cache_count > cache.max_count {
                    panic!(
                        "ArcRuntimeException: If a cache is not the last created, it cannot be redefined with more entries than when it was first created: {cache_count} ({} max)",
                        cache.max_count
                    );
                }

                cache.texture_count = self.textures.size();

                if (textures.len() as i32) < cache.texture_count {
                    textures.resize(cache.texture_count as usize, self.textures.get(0).clone());
                }
                for i in 0..cache.texture_count {
                    textures[i as usize] = self.textures.get(i).clone();
                }

                if (cache.counts.len() as i32) < cache.texture_count {
                    cache.counts = vec![0; cache.texture_count as usize];
                }
                for i in 0..cache.texture_count {
                    cache.counts[i as usize] = self.counts.get(i);
                }

                let vertices = self.mesh.get_vertices_buffer();
                vertices.set_position(0);
                vertices.set_limit(last_bounds);
            }
        }
        let id = self.caches.items[ci].id;

        self.current_cache = None;
        self.textures.clear();
        self.counts.clear();

        //fixes teaVM bug, since it draws based on offset apparently
        if Core::app_type() == Some(ApplicationType::web) {
            self.mesh.get_vertices_buffer().set_position(0);
        }

        id
    }

    /// Invalidates all cache IDs and resets the SpriteCache so new caches can be added.
    pub fn clear(&mut self) {
        self.caches.clear();
        self.mesh.get_vertices_buffer().clear().flip();
    }

    /// Ensures the current cache has enough capacity for the specified number of sprites. Returns how many sprites were reserved.
    pub fn reserve(&mut self, sprites: i32) -> i32 {
        let Some(ci) = self.current_cache else {
            panic!("IllegalStateException: beginCache must be called before ensureSize.");
        };

        //size of each sprite
        let sprite_size = VERTEX_SIZE * self.vertices_per_image();
        let cache = &mut self.caches.items[ci];
        //currently used vertices
        let current_used = cache.max_count;
        //vertices that need to be guaranteed
        let required = sprites * sprite_size;
        //number of extra vertices to reserve
        let to_add = required - current_used;

        if to_add > 0 {
            cache.max_count += to_add;
            let pos = cache.offset + cache.max_count;
            self.mesh.get_vertices_buffer().set_position(pos);
            return to_add / sprite_size;
        }
        0
    }

    pub fn get_sprites_used(&self) -> i32 {
        let used = if self.caches.is_empty() { 0 } else { self.caches.peek().offset + self.caches.peek().max_count };
        used / (VERTEX_SIZE * self.vertices_per_image())
    }

    pub fn get_sprite_capacity(&mut self) -> i32 {
        let per = VERTEX_SIZE * self.vertices_per_image();
        self.mesh.get_vertices_buffer().limit() / per
    }

    /// Adds the specified vertices to the cache. Each vertex should have 5 elements, one for each of the attributes: x, y, color,
    /// u, and v. If indexed geometry is used, each image should be specified as 4 vertices, otherwise each image should be
    /// specified as 6 vertices.
    pub fn add(&mut self, texture: &Rc<Texture>, vertices: &[f32], offset: i32, length: i32) {
        if self.current_cache.is_none() {
            panic!("IllegalStateException: beginCache must be called before add.");
        }
        {
            let buf = self.mesh.get_vertices_buffer();
            if buf.position() + length >= buf.limit() {
                panic!("IllegalStateException: Out of vertex space! Size: {} Required: {}", buf.capacity(), buf.position() + length);
            }
        }

        let vertices_per_image = self.vertices_per_image();
        let count = length / (vertices_per_image * VERTEX_SIZE) * 6;
        let last_index = self.textures.size() - 1;
        if last_index < 0 || !same_texture(Some(self.textures.get(last_index)), Some(texture)) {
            self.textures.add(texture.clone());
            self.counts.add(count);
        } else {
            self.counts.incr(last_index, count);
        }

        self.mesh.get_vertices_buffer().put_slice_range(vertices, offset, length);
    }

    /// Adds the specified region to the cache. (Java: `add(TextureRegion region, float x, float y)`)
    pub fn add_region(&mut self, region: &TextureRegion, x: f32, y: f32) {
        self.add_region_wh(region, x, y, region.width as f32, region.height as f32);
    }

    /// Adds the specified region to the cache. (Java: `add(TextureRegion region, float x, float y, float width, float height)`)
    pub fn add_region_wh(&mut self, region: &TextureRegion, x: f32, y: f32, width: f32, height: f32) {
        let fx2 = x + width;
        let fy2 = y + height;
        let u = region.u;
        let v = region.v2;
        let u2 = region.u2;
        let v2 = region.v;
        let c = self.color_packed;
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));

        if self.mesh.get_num_indices() > 0 {
            let temp = [x, y, c, u, v, x, fy2, c, u, v2, fx2, fy2, c, u2, v2, fx2, y, c, u2, v];
            self.add(&texture, &temp, 0, 20);
        } else {
            let temp = [x, y, c, u, v, x, fy2, c, u, v2, fx2, fy2, c, u2, v2, fx2, fy2, c, u2, v2, fx2, y, c, u2, v, x, y, c, u, v];
            self.add(&texture, &temp, 0, 30);
        }
    }

    /// Adds the specified region to the cache.
    /// (Java: `add(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float scaleX, float scaleY, float rotation)`)
    #[allow(clippy::too_many_arguments)]
    pub fn add_region_transformed(
        &mut self,
        region: &TextureRegion,
        x: f32,
        y: f32,
        origin_x: f32,
        origin_y: f32,
        width: f32,
        height: f32,
        scale_x: f32,
        scale_y: f32,
        rotation: f32,
    ) {
        // bottom left and top right corner points relative to origin
        let world_origin_x = x + origin_x;
        let world_origin_y = y + origin_y;
        let mut fx = -origin_x;
        let mut fy = -origin_y;
        let mut fx2 = width - origin_x;
        let mut fy2 = height - origin_y;

        // scale
        if scale_x != 1.0 || scale_y != 1.0 {
            fx *= scale_x;
            fy *= scale_y;
            fx2 *= scale_x;
            fy2 *= scale_y;
        }

        // construct corner points, start from top left and go counter clockwise
        let (p1x, p1y) = (fx, fy);
        let (p2x, p2y) = (fx, fy2);
        let (p3x, p3y) = (fx2, fy2);
        let (p4x, p4y) = (fx2, fy);

        let (mut x1, mut y1, mut x2, mut y2, mut x3, mut y3, mut x4, mut y4);

        // rotate
        if rotation != 0.0 {
            let cos = Mathf::cos_deg(rotation);
            let sin = Mathf::sin_deg(rotation);

            x1 = cos * p1x - sin * p1y;
            y1 = sin * p1x + cos * p1y;

            x2 = cos * p2x - sin * p2y;
            y2 = sin * p2x + cos * p2y;

            x3 = cos * p3x - sin * p3y;
            y3 = sin * p3x + cos * p3y;

            x4 = x1 + (x3 - x2);
            y4 = y3 - (y2 - y1);
        } else {
            x1 = p1x;
            y1 = p1y;

            x2 = p2x;
            y2 = p2y;

            x3 = p3x;
            y3 = p3y;

            x4 = p4x;
            y4 = p4y;
        }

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
        let c = self.color_packed;
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));

        if self.mesh.get_num_indices() > 0 {
            let temp = [x1, y1, c, u, v, x2, y2, c, u, v2, x3, y3, c, u2, v2, x4, y4, c, u2, v];
            self.add(&texture, &temp, 0, 20);
        } else {
            let temp = [x1, y1, c, u, v, x2, y2, c, u, v2, x3, y3, c, u2, v2, x3, y3, c, u2, v2, x4, y4, c, u2, v, x1, y1, c, u, v];
            self.add(&texture, &temp, 0, 30);
        }
    }

    fn active_shader(&self) -> ShaderRef {
        self.custom_shader.clone().unwrap_or_else(|| self.shader.clone())
    }

    /// Prepares the OpenGL state for SpriteCache rendering.
    pub fn begin(&mut self) {
        self.begin_uniforms(true);
    }

    /// Prepares the OpenGL state for SpriteCache rendering. (Java: `begin(boolean writeUniforms)`)
    pub fn begin_uniforms(&mut self, write_uniforms: bool) {
        if self.drawing {
            panic!("IllegalStateException: end must be called before begin.");
        }
        if self.current_cache.is_some() {
            panic!("IllegalStateException: endCache must be called before begin");
        }
        self.render_calls = 0;

        let shader = self.active_shader();
        shader.shader().bind();
        if write_uniforms {
            self.combined_matrix.set(&self.projection_matrix).mul(&self.transform_matrix);
            shader.shader().set_uniform_matrix4("u_projectionViewMatrix", &self.combined_matrix);
        }
        self.mesh.bind(shader.shader());

        self.drawing = true;
    }

    /// Completes rendering for this SpriteCache.
    pub fn end(&mut self) {
        if !self.drawing {
            panic!("IllegalStateException: begin must be called before end.");
        }
        self.drawing = false;

        let shader = self.active_shader();
        self.mesh.unbind(shader.shader());
    }

    /// Draws all the images defined for the specified cache ID.
    pub fn draw(&mut self, cache_id: i32) {
        if !self.drawing {
            panic!("IllegalStateException: SpriteCache.begin must be called before draw.");
        }

        let cache = self.caches.get(cache_id).clone();
        let vertices_per_image = self.vertices_per_image();
        let mut offset = cache.offset / (vertices_per_image * VERTEX_SIZE) * 6;
        let textures = cache.textures.unwrap_or_default();
        let shader = self.active_shader();
        for i in 0..cache.texture_count as usize {
            let count = cache.counts[i];
            textures[i].bind();
            self.mesh.render_range(shader.shader(), Gl::triangles, offset, count);
            offset += count;
        }
        self.render_calls += cache.texture_count;
        self.total_render_calls += cache.texture_count;
    }

    /// Draws a subset of images defined for the specified cache ID.
    /// @param offset The first image to render.
    /// @param length The number of images from the first image (inclusive) to render.
    pub fn draw_range(&mut self, cache_id: i32, offset: i32, mut length: i32) {
        if !self.drawing {
            panic!("IllegalStateException: SpriteCache.begin must be called before draw.");
        }

        let cache = self.caches.get(cache_id).clone();
        let mut offset = offset * 6 + cache.offset;
        length *= 6;
        let textures = cache.textures.unwrap_or_default();
        let texture_count = cache.texture_count as usize;
        let shader = self.active_shader();
        let mut i = 0;
        while i < texture_count {
            textures[i].bind();
            let mut count = cache.counts[i];
            if count > length {
                i = texture_count;
                count = length;
            } else {
                length -= count;
            }
            self.mesh.render_range(shader.shader(), Gl::triangles, offset, count);
            offset += count;
            i += 1;
        }
        self.render_calls += cache.texture_count;
        self.total_render_calls += texture_count as i32;
    }

    /// Releases all resources held by this SpriteCache.
    pub fn dispose(&mut self) {
        crate::util::disposable::Disposable::dispose(&mut self.mesh);
        if !same_shader(Some(&self.shader), Some(&Self::get_default_shader())) {
            self.shader.shader().dispose();
        }
    }

    pub fn get_projection_matrix(&mut self) -> &mut Mat {
        &mut self.projection_matrix
    }

    pub fn set_projection_matrix(&mut self, projection: &Mat) {
        if self.drawing {
            panic!("IllegalStateException: Can't set the matrix within begin/end.");
        }
        self.projection_matrix.set(projection);
    }

    pub fn get_transform_matrix(&mut self) -> &mut Mat {
        &mut self.transform_matrix
    }

    pub fn set_transform_matrix(&mut self, transform: &Mat) {
        if self.drawing {
            panic!("IllegalStateException: Can't set the matrix within begin/end.");
        }
        self.transform_matrix.set(transform);
    }

    /// Sets the shader to be used in a GLES 2.0 environment. Vertex position attribute is called "a_position", the texture
    /// coordinates attribute is called called "a_texCoords", the color attribute is called "a_color". The projection matrix is
    /// uploaded via a mat4 uniform called "u_proj", the transform matrix is uploaded via a uniform called "u_trans", the combined
    /// transform and projection matrx is is uploaded via a mat4 uniform called "u_projTrans". The texture sampler is passed via a
    /// uniform called "u_texture".
    ///
    /// Call this method with a null argument to use the default shader.
    pub fn set_shader(&mut self, shader: Option<ShaderRef>) {
        self.custom_shader = shader;
    }

    pub fn is_drawing(&self) -> bool {
        self.drawing
    }
}

impl Default for SpriteCache {
    fn default() -> Self {
        Self::new()
    }
}
