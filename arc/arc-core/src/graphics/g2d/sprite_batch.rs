// port of: Arc-160.8/arc-core/src/arc/graphics/g2d/SpriteBatch.java

//! Draws batched quads using indices. With sorting enabled (`setSort(true)`), draw calls are recorded as requests and replayed
//! ordered by z when the batch flushes.
//!
//! Port notes: see [`Batch`] for the `&self` + interior mutability design (a request's `Runnable` draws through `Core.batch`
//! while this batch flushes). The vertex buffer is the mesh's own buffer (`buffer_field`, the Java `buffer` field). The z-sort
//! is the Java counting sort: a stable ordering of the contiguous same-z blocks by z; the multithreaded variant
//! (`sortRequestsThreaded`, `ForkJoinPool`) yields the same order and is run sequentially here.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicI64, Ordering};

use super::batch::{same_texture, Batch, BatchBase, Runnable, ShaderRef};
use super::fork_join_holder::ForkJoinHolder;
use super::texture_region::TextureRegion;
use crate::core::Core;
use crate::graphics::blending::Blending;
use crate::graphics::gl::shader::Shader;
use crate::graphics::gl_class::Gl;
use crate::graphics::mesh::Mesh;
use crate::graphics::texture::Texture;
use crate::graphics::vertex_attribute::VertexAttribute;
use crate::math::mathf::Mathf;
use crate::rt::java::float_to_raw_int_bits;
use crate::util::os::OS;

pub const VERTEX_SIZE: i32 = 2 + 1 + 2 + 1;
pub const SPRITE_SIZE: i32 = 4 * VERTEX_SIZE;
const INITIAL_SIZE: usize = 10000;

/// `SpriteBatch.totalDrawCalls`
pub static TOTAL_DRAW_CALLS: AtomicI64 = AtomicI64::new(0);

thread_local! {
    /// `SpriteBatch.commonPool`
    static COMMON_POOL: RefCell<Option<ForkJoinHolder>> = const { RefCell::new(None) };
}

#[derive(Clone, Default)]
pub struct DrawRequest {
    pub vertices_offset: i32,
    pub vertices_length: i32,
    pub texture: Option<Rc<Texture>>,
    pub blending: Option<Blending>,
    pub run: Option<Runnable>,
}

pub struct SpriteBatch {
    base: BatchBase,
    pub multithreaded: Cell<bool>,
    pub mesh: RefCell<Option<Mesh>>,
    tmp_vertices: RefCell<[f32; SPRITE_SIZE as usize]>,
    request_verts: RefCell<Vec<f32>>,
    request_vert_offset: Cell<i32>,
    pub sort: Cell<bool>,
    pub flushing: Cell<bool>,
    requests: RefCell<Vec<DrawRequest>>,
    /// `copy`: the requests in flush order (indices into `requests`).
    copy: RefCell<Vec<usize>>,
    request_z: RefCell<Vec<i32>>,
    num_requests: Cell<i32>,
    int_z: Cell<i32>,
}

impl SpriteBatch {
    /// Constructs a new SpriteBatch with a size of 4096, one buffer, and the default shader.
    pub fn new() -> Self {
        Self::new_full(4096, None)
    }

    /// Constructs a SpriteBatch with one buffer and the default shader.
    pub fn new_size(size: i32) -> Self {
        Self::new_full(size, None)
    }

    /// Constructs a new SpriteBatch. Sets the projection matrix to an orthographic projection with y-axis point upwards, x-axis
    /// point to the right and the origin being in the bottom left corner of the screen. The projection will be pixel perfect with
    /// respect to the current screen resolution.
    ///
    /// The defaultShader specifies the shader to use. Note that the names for uniforms for this default shader are different than
    /// the ones expect for shaders set with `setShader(Shader)`. See `createShader()`.
    /// @param size The max number of sprites in a single batch. Max of 8191.
    /// @param defaultShader The default shader to use. This is not owned by the SpriteBatch and must be disposed separately.
    pub fn new_full(size: i32, default_shader: Option<ShaderRef>) -> Self {
        // 32767 is max vertex index, so 32767 / 4 vertices per sprite = 8191 sprites max.
        if size > 8191 {
            panic!("IllegalArgumentException: Can't have more than 8191 sprites per batch: {size}");
        }
        let b = SpriteBatch {
            base: BatchBase::default(),
            multithreaded: Cell::new(!OS::get().is_ios && !OS::get().is_android),
            mesh: RefCell::new(None),
            tmp_vertices: RefCell::new([0.0; SPRITE_SIZE as usize]),
            request_verts: RefCell::new(vec![0.0; INITIAL_SIZE * SPRITE_SIZE as usize]),
            request_vert_offset: Cell::new(0),
            sort: Cell::new(false),
            flushing: Cell::new(false),
            requests: RefCell::new(vec![DrawRequest::default(); INITIAL_SIZE]),
            copy: RefCell::new(Vec::new()),
            request_z: RefCell::new(vec![0; INITIAL_SIZE]),
            num_requests: Cell::new(0),
            int_z: Cell::new(float_to_raw_int_bits(0.0 + 16.0)),
        };

        if size > 0 {
            b.base.projection_matrix.borrow_mut().set_ortho(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

            let mut mesh = Mesh::new_full(
                true,
                false,
                size * 4,
                size * 6,
                vec![VertexAttribute::position(), VertexAttribute::color(), VertexAttribute::tex_coords(), VertexAttribute::mix_color()],
            );

            let len = (size * 6) as usize;
            let mut indices = vec![0i16; len];
            let mut j: i16 = 0;
            let mut i = 0;
            while i < len {
                indices[i] = j;
                indices[i + 1] = j.wrapping_add(1);
                indices[i + 2] = j.wrapping_add(2);
                indices[i + 3] = j.wrapping_add(2);
                indices[i + 4] = j.wrapping_add(3);
                indices[i + 5] = j;
                i += 6;
                j = j.wrapping_add(4);
            }
            mesh.set_indices(&indices);
            {
                let buf = mesh.get_vertices_buffer();
                buf.set_position(0);
                let cap = buf.capacity();
                buf.set_limit(cap);
            }

            match default_shader {
                None => {
                    *b.base.shader.borrow_mut() = Some(Rc::new(Self::create_shader()));
                    b.base.owns_shader.set(true);
                }
                Some(s) => *b.base.shader.borrow_mut() = Some(s),
            }

            // mesh.getIndicesBuffer(): marks the index data dirty
            mesh.indices.borrow_mut().buffer();
            *b.mesh.borrow_mut() = Some(mesh);
        } else {
            *b.base.shader.borrow_mut() = None;
        }

        if b.multithreaded.get() {
            COMMON_POOL.with(|p| *p.borrow_mut() = Some(ForkJoinHolder::new()));
        }
        b
    }

    pub fn total_draw_calls() -> i64 {
        TOTAL_DRAW_CALLS.load(Ordering::Relaxed)
    }

    /// `SpriteBatch.totalDrawCalls = value`
    pub fn set_total_draw_calls(value: i64) {
        TOTAL_DRAW_CALLS.store(value, Ordering::Relaxed);
    }

    /// The capacity of the mesh's vertex buffer, in floats.
    fn buffer_capacity(&self) -> i32 {
        self.mesh.borrow_mut().as_mut().map_or(0, |m| m.vertices.buffer_field().capacity())
    }

    fn put_vertices(&self, vertices: &[f32], offset: i32, count: i32) {
        let mut mesh = self.mesh.borrow_mut();
        mesh.as_mut().unwrap().vertices.buffer_field().put_slice_range(vertices, offset, count);
    }

    /// `draw(Texture, float[], int, int)`; `None` vertices = the Java `emptyVertices` marker (already in `requestVerts`).
    fn draw_vertices_impl(&self, texture: &Rc<Texture>, sprite_vertices: Option<&[f32]>, offset: i32, count: i32) {
        TOTAL_DRAW_CALLS.fetch_add((count / SPRITE_SIZE) as i64, Ordering::Relaxed);

        if self.sort.get() && !self.flushing.get() {
            let num = self.num_requests.get() as usize;
            let blending = self.base.blending.get();
            let int_z = self.int_z.get();
            if num > 0 {
                let mut requests = self.requests.borrow_mut();
                let last = &mut requests[num - 1];
                if last.run.is_none()
                    && same_texture(last.texture.as_ref(), Some(texture))
                    && last.blending == Some(blending)
                    && self.request_z.borrow()[num - 1] == int_z
                {
                    if let Some(v) = sprite_vertices {
                        self.prepare(count);
                        let o = self.request_vert_offset.get();
                        self.request_verts.borrow_mut()[o as usize..(o + count) as usize].copy_from_slice(&v[offset as usize..(offset + count) as usize]);
                        self.request_vert_offset.set(o + count);
                    }
                    last.vertices_length += count;
                    return;
                }
            }
            if num >= self.requests.borrow().len() {
                self.expand_requests();
            }
            let vertices_offset = match sprite_vertices {
                Some(v) => {
                    let o = self.request_vert_offset.get();
                    self.prepare(count);
                    self.request_verts.borrow_mut()[o as usize..(o + count) as usize].copy_from_slice(&v[offset as usize..(offset + count) as usize]);
                    self.request_vert_offset.set(o + count);
                    o
                }
                None => offset,
            };
            let mut requests = self.requests.borrow_mut();
            let req = &mut requests[num];
            req.vertices_offset = vertices_offset;
            req.vertices_length = count;
            self.request_z.borrow_mut()[num] = int_z;
            req.texture = Some(texture.clone());
            req.blending = Some(blending);
            req.run = None;
            self.num_requests.set(num as i32 + 1);
        } else {
            match sprite_vertices {
                Some(v) => self.draw_super(texture, v, offset, count),
                None => {
                    let verts = self.request_verts.borrow().clone();
                    self.draw_super(texture, &verts, offset, count);
                }
            }
        }
    }

    pub fn prepare(&self, i: i32) {
        let mut rv = self.request_verts.borrow_mut();
        if (self.request_vert_offset.get() + i) as usize >= rv.len() {
            let n = rv.len() << 1;
            rv.resize(n, 0.0);
        }
    }

    pub fn expand_requests(&self) {
        let mut requests = self.requests.borrow_mut();
        let n = requests.len() * 7 / 4;
        requests.resize(n, DrawRequest::default());
        self.request_z.borrow_mut().resize(n, 0);
    }

    pub fn flush_requests(&self) {
        let num = self.num_requests.get() as usize;
        if num == 0 {
            return;
        }
        self.sort_requests();
        let pre_color = self.base.color_packed.get();
        let pre_mix_color = self.base.mix_color_packed.get();
        let pre_blending = self.base.blending.get();

        for j in 0..num {
            let index = self.copy.borrow()[j];
            let (blending, run, texture, vertices_offset, vertices_length) = {
                let mut requests = self.requests.borrow_mut();
                let req = &mut requests[index];
                (req.blending, req.run.take(), req.texture.clone(), req.vertices_offset, req.vertices_length)
            };

            self.set_blending_base(blending.unwrap_or(Blending::normal));

            if let Some(run) = run {
                run();
            } else if let Some(texture) = texture {
                let verts = std::mem::take(&mut *self.request_verts.borrow_mut());
                self.draw_super(&texture, &verts, vertices_offset, vertices_length);
                *self.request_verts.borrow_mut() = verts;
            } // the request is invalid, but crashing wouldn't be very nice, so it is simply ignored
        }

        self.base.color_packed.set(pre_color);
        self.base.mix_color_packed.set(pre_mix_color);
        self.base.blending.set(pre_blending);
        self.num_requests.set(0);
        self.request_vert_offset.set(0);
    }

    pub fn draw_super(&self, texture: &Rc<Texture>, sprite_vertices: &[f32], mut offset: i32, mut count: i32) {
        let vertices_length = self.buffer_capacity();
        let mut remaining_vertices = vertices_length;
        if !same_texture(Some(texture), self.base.last_texture.borrow().as_ref()) {
            self.switch_texture(texture);
        } else {
            remaining_vertices -= self.base.idx.get();
            if remaining_vertices == 0 {
                self.flush();
                remaining_vertices = vertices_length;
            }
        }
        let mut copy_count = remaining_vertices.min(count);

        self.put_vertices(sprite_vertices, offset, copy_count);
        self.base.idx.set(self.base.idx.get() + copy_count);
        count -= copy_count;
        while count > 0 {
            offset += copy_count;
            self.flush();
            copy_count = vertices_length.min(count);
            self.put_vertices(sprite_vertices, offset, copy_count);
            self.base.idx.set(self.base.idx.get() + copy_count);
            count -= copy_count;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_super_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        if !same_texture(Some(&texture), self.base.last_texture.borrow().as_ref()) {
            self.switch_texture(&texture);
        } else if self.base.idx.get() == self.buffer_capacity() {
            self.flush();
        }

        self.base.idx.set(self.base.idx.get() + SPRITE_SIZE);
        let mut tmp = self.tmp_vertices.borrow_mut();
        self.construct_vertices(&mut tmp[..], 0, region, x, y, origin_x, origin_y, width, height, rotation);
        let v = *tmp;
        drop(tmp);
        self.put_vertices(&v, 0, SPRITE_SIZE);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn construct_vertices(
        &self,
        vertices: &mut [f32],
        idx: usize,
        region: &TextureRegion,
        x: f32,
        y: f32,
        origin_x: f32,
        origin_y: f32,
        width: f32,
        height: f32,
        rotation: f32,
    ) {
        let u = region.u;
        let v = region.v2;
        let u2 = region.u2;
        let v2 = region.v;

        let color = self.base.color_packed.get();
        let mix_color = self.base.mix_color_packed.get();

        if !Mathf::zero(rotation) {
            //bottom left and top right corner points relative to origin
            let world_origin_x = x + origin_x;
            let world_origin_y = y + origin_y;
            let fx = -origin_x;
            let fy = -origin_y;
            let fx2 = width - origin_x;
            let fy2 = height - origin_y;

            let cos = Mathf::cos_deg(rotation);
            let sin = Mathf::sin_deg(rotation);

            let x1 = cos * fx - sin * fy + world_origin_x;
            let y1 = sin * fx + cos * fy + world_origin_y;
            let x2 = cos * fx - sin * fy2 + world_origin_x;
            let y2 = sin * fx + cos * fy2 + world_origin_y;
            let x3 = cos * fx2 - sin * fy2 + world_origin_x;
            let y3 = sin * fx2 + cos * fy2 + world_origin_y;
            let x4 = x1 + (x3 - x2);
            let y4 = y3 - (y2 - y1);

            vertices[idx..idx + 24].copy_from_slice(&[
                x1, y1, color, u, v, mix_color, //
                x2, y2, color, u, v2, mix_color, //
                x3, y3, color, u2, v2, mix_color, //
                x4, y4, color, u2, v, mix_color,
            ]);
        } else {
            let fx2 = x + width;
            let fy2 = y + height;

            vertices[idx..idx + 24].copy_from_slice(&[
                x, y, color, u, v, mix_color, //
                x, fy2, color, u, v2, mix_color, //
                fx2, fy2, color, u2, v2, mix_color, //
                fx2, y, color, u2, v, mix_color,
            ]);
        }
    }

    /// Returns a new instance of the default shader used by SpriteBatch for GL2 when no shader is specified.
    pub fn create_shader() -> Shader {
        Shader::new(
            "attribute vec4 a_position;\n\
attribute vec4 a_color;\n\
attribute vec2 a_texCoord0;\n\
attribute vec4 a_mix_color;\n\
uniform mat4 u_projTrans;\n\
varying vec4 v_color;\n\
varying vec4 v_mix_color;\n\
varying vec2 v_texCoords;\n\
\n\
void main(){\n   \
v_color = a_color;\n   \
v_color.a = v_color.a * (255.0/254.0);\n   \
v_mix_color = a_mix_color;\n   \
v_mix_color.a *= (255.0/254.0);\n   \
v_texCoords = a_texCoord0;\n   \
gl_Position = u_projTrans * a_position;\n\
}",
            "\n\
varying lowp vec4 v_color;\n\
varying lowp vec4 v_mix_color;\n\
varying highp vec2 v_texCoords;\n\
uniform highp sampler2D u_texture;\n\
\n\
void main(){\n  \
vec4 c = texture2D(u_texture, v_texCoords);\n  \
gl_FragColor = v_color * mix(c, vec4(v_mix_color.rgb, c.a), v_mix_color.a);\n\
}",
        )
    }

    /// `sortRequests()`: `sortRequestsThreaded()` or `sortRequestsStandard()` (same order).
    pub fn sort_requests(&self) {
        let num_requests = self.num_requests.get() as usize;
        let item_z = self.request_z.borrow();

        // contiguous same-z sections: (z, start, length)
        let mut contiguous: Vec<(i32, usize, usize)> = Vec::new();
        let mut z = item_z[0];
        let mut start_i = 0;
        for (i, &iz) in item_z.iter().enumerate().take(num_requests).skip(1) {
            if iz != z {
                // if contiguous section should end
                contiguous.push((z, start_i, i - start_i));
                start_i = i;
                z = iz;
            }
        }
        contiguous.push((z, start_i, num_requests - start_i));

        // counting sort by z: stable, keys compared as signed ints
        contiguous.sort_by_key(|c| c.0);

        let mut copy = self.copy.borrow_mut();
        copy.clear();
        for (_, pos, length) in contiguous {
            copy.extend(pos..pos + length);
        }
    }
}

impl Default for SpriteBatch {
    fn default() -> Self {
        Self::new()
    }
}

impl Batch for SpriteBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn dispose(&self) {
        self.dispose_base();
        if let Some(mesh) = self.mesh.borrow_mut().as_mut() {
            crate::util::disposable::Disposable::dispose(mesh);
        }
    }

    fn set_sort(&self, sort: bool) {
        if self.sort.get() != sort {
            self.flush();
        }
        self.sort.set(sort);
    }

    fn set_shader_apply(&self, shader: Option<ShaderRef>, apply: bool) {
        if !self.flushing.get() && self.sort.get() {
            panic!("IllegalArgumentException: Shaders cannot be set while sorting is enabled. Set shaders inside Draw.run(...).");
        }
        self.set_shader_apply_base(shader, apply);
    }

    fn set_blending(&self, blending: Blending) {
        self.base.blending.set(blending);
    }

    fn z(&self, z: f32) {
        if z == self.base.z.get() {
            return;
        }
        self.base.z.set(z);
        self.int_z.set(float_to_raw_int_bits(z + 16.0));
    }

    fn discard(&self) {
        self.base.idx.set(0);
        if let Some(m) = self.mesh.borrow_mut().as_mut() {
            m.vertices.buffer_field().set_position(0);
        }
    }

    fn draw_vertices(&self, texture: &Rc<Texture>, sprite_vertices: &[f32], offset: i32, count: i32) {
        self.draw_vertices_impl(texture, Some(sprite_vertices), offset, count);
    }

    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        if !self.sort.get() || self.flushing.get() {
            self.draw_super_region(region, x, y, origin_x, origin_y, width, height, rotation);
            return;
        }
        let pos = self.request_vert_offset.get();
        self.request_vert_offset.set(pos + 24);
        self.prepare(24);
        {
            let mut rv = self.request_verts.borrow_mut();
            self.construct_vertices(&mut rv, pos as usize, region, x, y, origin_x, origin_y, width, height, rotation);
        }
        let texture = region.texture.clone().unwrap_or_else(|| panic!("NullPointerException: region.texture is null"));
        self.draw_vertices_impl(&texture, None, pos, SPRITE_SIZE);
    }

    fn draw_run(&self, request: Runnable) {
        TOTAL_DRAW_CALLS.fetch_add(1, Ordering::Relaxed); //not accurate since there can be multiple draws inside the runnable, but it's the best that can be done
        if self.sort.get() && !self.flushing.get() {
            let num = self.num_requests.get() as usize;
            if num >= self.requests.borrow().len() {
                self.expand_requests();
            }
            let mut requests = self.requests.borrow_mut();
            let req = &mut requests[num];
            req.run = Some(request);
            req.blending = Some(self.base.blending.get());
            self.request_z.borrow_mut()[num] = self.int_z.get();
            req.texture = None;
            self.num_requests.set(num as i32 + 1);
        } else {
            request();
        }
    }

    fn flush(&self) {
        if !self.flushing.get() {
            self.flushing.set(true);
            self.flush_requests();
            self.flushing.set(false);
        }

        let idx = self.base.idx.get();
        if idx == 0 {
            return;
        }

        let shader = self.get_shader().unwrap_or_else(|| panic!("NullPointerException: shader is null"));
        shader.shader().bind();
        self.setup_matrices();

        if self.base.apply.get() {
            if let Some(custom) = self.base.custom_shader.borrow().clone() {
                custom.apply();
            }
        }

        Gl::depth_mask(false);
        let count = idx / SPRITE_SIZE * 6;

        self.base.blending.get().apply();

        if let Some(t) = self.base.last_texture.borrow().clone() {
            t.bind();
        }

        {
            let mut mesh_ref = self.mesh.borrow_mut();
            let mesh = mesh_ref.as_mut().unwrap();
            mesh.get_vertices_buffer();
            {
                let buffer = mesh.vertices.buffer_field();
                buffer.set_position(0);
                buffer.set_limit(idx);
            }
            mesh.render_range(shader.shader(), Gl::triangles, 0, count);
            let buffer = mesh.vertices.buffer_field();
            let cap = buffer.capacity();
            buffer.set_limit(cap);
            buffer.set_position(0);
        }

        self.base.idx.set(0);
    }
}
