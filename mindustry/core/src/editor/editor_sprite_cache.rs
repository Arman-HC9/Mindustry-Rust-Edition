// port of: Mindustry-160.8/core/src/mindustry/editor/EditorSpriteCache.java

use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl::sprite_indices::SpriteIndices;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::texture::Texture;
use arc_core::graphics::vertex_attribute::VertexAttribute;
use arc_core::math::mathf::Mathf;
use arc_core::util::disposable::Disposable;
use arc_core::util::pack::Pack;

/// packed xy + color + packed uv
const VERTEX_SIZE: usize = 1 + 1 + 1;

/// `EditorSpriteCache`
pub struct EditorSpriteCache {
    mesh: Option<Mesh>,
    textures: Vec<Rc<Texture>>,
    counts: Vec<i32>,
    pack_x: f32,
    pack_y: f32,
    pack_w: f32,
    pack_h: f32,

    /// Temporary buffer to hold vertices while building up sprites (`tmpVertices`, grown on demand).
    tmp_vertices: Vec<f32>,

    /// Index in tmpVertices of current vertex data.
    index: usize,
}

impl EditorSpriteCache {
    /// `EditorSpriteCache(float[] tmpVertices, float packX, float packY, float packW, float packH)`
    pub fn new(pack_x: f32, pack_y: f32, pack_w: f32, pack_h: f32) -> EditorSpriteCache {
        EditorSpriteCache { mesh: None, textures: Vec::with_capacity(8), counts: Vec::with_capacity(8), pack_x, pack_y, pack_w, pack_h, tmp_vertices: Vec::new(), index: 0 }
    }

    /// @return whether anything was added to the cache.
    /// `isEmpty()`
    pub fn is_empty(&self) -> bool {
        self.index == 0
    }

    /// Builds this cache into a mesh that can be used for rendering. Use after calling `draw`.
    /// Until this method is called, no mesh is created.
    /// `build(IndexData indices)` (the shared sprite indices)
    pub fn build(&mut self) {
        if let Some(m) = self.mesh.as_mut() {
            m.dispose();
        }

        let mut mesh = Mesh::new(true, (self.index / VERTEX_SIZE) as i32, 0, vec![VertexAttribute::packed_position(), VertexAttribute::color(), VertexAttribute::packed_tex_coords()]);
        mesh.indices = SpriteIndices::get();
        mesh.set_vertices_range(&self.tmp_vertices, 0, self.index as i32);
        self.mesh = Some(mesh);
    }

    /// Adds the specified region to the cache.
    /// `draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation, float colorPacked)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32, color_packed: f32) {
        if self.mesh.is_some() {
            panic!("IllegalStateException: This cache is already built. Call #clear() before drawing new sprites.");
        }

        // bottom left and top right corner points relative to origin
        let world_origin_x = x + origin_x;
        let world_origin_y = y + origin_y;
        let fx = -origin_x;
        let fy = -origin_y;
        let fx2 = width - origin_x;
        let fy2 = height - origin_y;

        let (mut x1, mut y1, mut x2, mut y2, mut x3, mut y3, mut x4, mut y4);

        // rotate
        if rotation != 0.0 {
            let cos = Mathf::cos_deg(rotation);
            let sin = Mathf::sin_deg(rotation);

            x1 = cos * fx - sin * fy;
            y1 = sin * fx + cos * fy;

            x2 = cos * fx - sin * fy2;
            y2 = sin * fx + cos * fy2;

            x3 = cos * fx2 - sin * fy2;
            y3 = sin * fx2 + cos * fy2;

            x4 = x1 + (x3 - x2);
            y4 = y3 - (y2 - y1);
        } else {
            x1 = fx;
            y1 = fy;

            x2 = fx;
            y2 = fy2;

            x3 = fx2;
            y3 = fy2;

            x4 = fx2;
            y4 = fy;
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

        let idx = self.index;
        if self.tmp_vertices.len() < idx + VERTEX_SIZE * 4 {
            self.tmp_vertices.resize(idx + VERTEX_SIZE * 4, 0.0);
        }
        let texture = region.texture.clone().expect("NullPointerException: region.texture");

        let p1 = self.pack(x1, y1);
        let p2 = self.pack(x2, y2);
        let p3 = self.pack(x3, y3);
        let p4 = self.pack(x4, y4);
        let verts = &mut self.tmp_vertices;

        verts[idx] = p1;
        verts[idx + 1] = color_packed;
        verts[idx + 2] = Pack::pack_uv(u, v);

        verts[idx + 3] = p2;
        verts[idx + 4] = color_packed;
        verts[idx + 5] = Pack::pack_uv(u, v2);

        verts[idx + 6] = p3;
        verts[idx + 7] = color_packed;
        verts[idx + 8] = Pack::pack_uv(u2, v2);

        verts[idx + 9] = p4;
        verts[idx + 10] = color_packed;
        verts[idx + 11] = Pack::pack_uv(u2, v);

        match self.textures.last() {
            Some(last) if Rc::ptr_eq(last, &texture) => {
                *self.counts.last_mut().unwrap() += 6;
            }
            _ => {
                self.textures.push(texture);
                self.counts.push(6);
            }
        }

        self.index += VERTEX_SIZE * 4;
    }

    fn pack(&self, x: f32, y: f32) -> f32 {
        Pack::pack_uv((x + self.pack_x) / self.pack_w, (y + self.pack_y) / self.pack_h)
    }

    /// Renders the cached mesh. The shader must already have the correct view matrix set as a uniform.
    /// `render(Shader shader)`
    pub fn render(&mut self, shader: &Shader) {
        let Some(mesh) = self.mesh.as_mut() else {
            panic!("IllegalStateException: Cache is empty, call build() first.");
        };

        let mut offset = 0;

        for i in 0..self.textures.len() {
            let count = self.counts[i];
            self.textures[i].bind_unit(0);

            mesh.render_range(shader, Gl::triangles, offset, count);
            offset += count;
        }
    }

    /// `dispose()`
    pub fn dispose(&mut self) {
        if let Some(mut m) = self.mesh.take() {
            m.dispose();
        }
    }
}
