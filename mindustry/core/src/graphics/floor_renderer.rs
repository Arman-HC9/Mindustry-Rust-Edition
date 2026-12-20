// port of: Mindustry-160.8/core/src/mindustry/graphics/FloorRenderer.java

//! general implementation:
//!
//! caching:
//! 1. create fixed-size float array for rendering into
//! 2. for each chunk, cache each layer into buffer; record layer boundary indices (alternatively, create mesh per layer for fast recache)
//! 3. create mesh for this chunk based on buffer size, copy buffer into mesh
//!
//! rendering:
//! 1. iterate through visible chunks
//! 2. activate the shader vertex attributes beforehand
//! 3. bind each mesh individually, draw it
//!
//! Port notes: `FloorRenderBatch` (inner class of the renderer, a `Batch` that writes packed vertices into the chunk buffer)
//! shares the vertex buffer and the pack parameters with the renderer through [`FloorShared`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::g2d::batch::{Batch, BatchBase, Runnable, ShaderRef};
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl::sprite_indices::SpriteIndices;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::graphics::texture::Texture;
use arc_core::graphics::vertex_attribute::VertexAttribute;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mat::Mat;
use arc_core::math::mathf::Mathf;
use arc_core::rt::global::Global;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::int_set::IntSet;
use arc_core::util::log::Log;
use arc_core::util::disposable::Disposable;
use arc_core::util::pack::Pack;
use arc_core::util::time::Time;

use crate::game::event_type::WorldLoadEvent;
use crate::graphics::cache_layer::{CacheLayer, CacheLayerT};
use crate::vars::Vars;
use crate::world::tile::Tile;

static GROW_SPRITES: Global<bool> = Global::lazy(|| true);

const CHUNKSIZE: i32 = 30; // todo 32?
const VERTEX_SIZE: i32 = 1 + 1 + 1;
const SPRITE_SIZE: i32 = VERTEX_SIZE * 4;
const MAX_SPRITES: i32 = CHUNKSIZE * CHUNKSIZE * 9;
const PACK_PAD: f32 = Vars::tilesize as f32 * 8.0;
const PAD: f32 = Vars::tilesize as f32 / 2.0;
/// if true, chunks are rendered on-demand; this causes small lag spikes and is generally not needed for most maps
const DYNAMIC: bool = false;

fn chunkunits() -> i32 {
    CHUNKSIZE * Vars::tilesize
}

/// `FloorRenderer.ChunkMesh`
struct ChunkMesh {
    mesh: Mesh,
    bounds: Rect,
}

impl ChunkMesh {
    #[allow(clippy::too_many_arguments)]
    fn new(is_static: bool, max_vertices: i32, max_indices: i32, attributes: Vec<VertexAttribute>, min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> ChunkMesh {
        let mut bounds = Rect::default();
        bounds.set(min_x, min_y, max_x - min_x, max_y - min_y);
        ChunkMesh { mesh: Mesh::new(is_static, max_vertices, max_indices, attributes), bounds }
    }
}

/// The state that the renderer shares with its batch.
struct FloorShared {
    vertices: RefCell<Vec<f32>>,
    vidx: Cell<i32>,
    pack_width: Cell<f32>,
    pack_height: Cell<f32>,
    texture: RefCell<Option<Rc<Texture>>>,
    error: RefCell<TextureRegion>,
}

/// `FloorRenderer.FloorRenderBatch`
struct FloorRenderBatch {
    base: BatchBase,
    s: Rc<FloorShared>,
}

impl FloorRenderBatch {
    fn pack(&self, x: f32, y: f32) -> f32 {
        Pack::pack_uv((x + PACK_PAD) / self.s.pack_width.get(), (y + PACK_PAD) / self.s.pack_height.get())
    }
}

impl Batch for FloorRenderBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_region(&self, region: &TextureRegion, x: f32, y: f32, origin_x: f32, origin_y: f32, width: f32, height: f32, rotation: f32) {
        // substitute invalid regions with error
        let error = self.s.error.borrow().clone();
        let same_tex = match (&region.texture, &*self.s.texture.borrow()) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        let is_error = error.texture.as_ref().zip(region.texture.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) && error.u == region.u && error.v == region.v && error.u2 == region.u2 && error.v2 == region.v2;
        if !same_tex && !is_error {
            self.draw_region(&error, x, y, origin_x, origin_y, width, height, rotation);
            return;
        }

        let mut verts = self.s.vertices.borrow_mut();
        let idx = self.s.vidx.get() as usize;
        self.s.vidx.set(self.s.vidx.get() + SPRITE_SIZE);

        // fixes graphical artifacting due to low precision positions/UVs. TODO: test for issues
        let grow = if *GROW_SPRITES.get() { 0.04 } else { 0.0 };
        let (mut x, mut y, mut origin_x, mut origin_y, mut width, mut height) = (x, y, origin_x, origin_y, width, height);
        x -= grow;
        y -= grow;
        origin_x += grow;
        origin_y += grow;
        width += grow * 2.0;
        height += grow * 2.0;

        let u = region.u;
        let v = region.v2;
        let u2 = region.u2;
        let v2 = region.v;
        let color = self.base.color_packed.get();

        if !Mathf::zero(rotation) {
            // bottom left and top right corner points relative to origin
            let world_origin_x = x + origin_x;
            let world_origin_y = y + origin_y;
            let fx = -origin_x;
            let fy = -origin_y;
            let fx2 = width - origin_x;
            let fy2 = height - origin_y;

            // rotate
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

            verts[idx] = self.pack(x1, y1);
            verts[idx + 1] = color;
            verts[idx + 2] = Pack::pack_uv(u, v);

            verts[idx + 3] = self.pack(x2, y2);
            verts[idx + 4] = color;
            verts[idx + 5] = Pack::pack_uv(u, v2);

            verts[idx + 6] = self.pack(x3, y3);
            verts[idx + 7] = color;
            verts[idx + 8] = Pack::pack_uv(u2, v2);

            verts[idx + 9] = self.pack(x4, y4);
            verts[idx + 10] = color;
            verts[idx + 11] = Pack::pack_uv(u2, v);
        } else {
            let fx2 = x + width;
            let fy2 = y + height;

            verts[idx] = self.pack(x, y);
            verts[idx + 1] = color;
            verts[idx + 2] = Pack::pack_uv(u, v);

            verts[idx + 3] = self.pack(x, fy2);
            verts[idx + 4] = color;
            verts[idx + 5] = Pack::pack_uv(u, v2);

            verts[idx + 6] = self.pack(fx2, fy2);
            verts[idx + 7] = color;
            verts[idx + 8] = Pack::pack_uv(u2, v2);

            verts[idx + 9] = self.pack(fx2, y);
            verts[idx + 10] = color;
            verts[idx + 11] = Pack::pack_uv(u2, v);
        }
    }

    fn flush(&self) {}

    fn set_shader_apply(&self, _shader: Option<ShaderRef>, _apply: bool) {
        panic!("IllegalArgumentException: cache shader unsupported");
    }

    fn draw_vertices(&self, _texture: &Rc<Texture>, sprite_vertices: &[f32], offset: i32, _count: i32) {
        if sprite_vertices.len() != 20 {
            panic!("IllegalArgumentException: cached vertices must be in non-mixcolor format (20 per sprite, 5 per vertex)");
        }

        let mut verts = self.s.vertices.borrow_mut();
        let src = sprite_vertices;
        let mut idx = self.s.vidx.get() as usize;
        let mut sidx = offset as usize;

        // convert 5-float format to internal packed 3-float format
        for _ in 0..4 {
            verts[idx] = self.pack(src[sidx], src[sidx + 1]);
            sidx += 2;
            idx += 1;
            verts[idx] = src[sidx];
            sidx += 1;
            idx += 1;
            verts[idx] = Pack::pack_uv(src[sidx], src[sidx + 1]);
            sidx += 2;
            idx += 1;
        }

        self.s.vidx.set(self.s.vidx.get() + SPRITE_SIZE);
    }
}

/// `FloorRenderer`
pub struct FloorRenderer {
    batch: Rc<FloorRenderBatch>,
    shader: Shader,
    combined_mat: RefCell<Mat>,
    cache: RefCell<Vec<Vec<Vec<Option<ChunkMesh>>>>>,
    dirty: RefCell<Vec<Vec<bool>>>,
    drawn_layer_set: RefCell<IntSet>,
    drawn_layers: RefCell<IntSeq>,
    used: RefCell<Vec<&'static dyn CacheLayerT>>,
    /// alpha value of pixels cannot exceed the alpha of the surface they're being drawn on
    underwater_blend: Blending,
    underwater_draw: RefCell<Vec<Runnable>>,
}

impl FloorRenderer {
    /// `growSprites`
    pub fn grow_sprites() -> bool {
        *GROW_SPRITES.get()
    }

    /// `growSprites`
    pub fn set_grow_sprites(v: bool) {
        *GROW_SPRITES.get() = v;
    }

    /// `FloorRenderer()`
    pub fn new() -> FloorRenderer {
        let shader = Shader::new(
            "attribute vec4 a_position;\n\
             attribute vec4 a_color;\n\
             attribute vec2 a_texCoord0;\n\
             \n\
             uniform mat4 u_projectionViewMatrix;\n\
             varying vec4 v_color;\n\
             varying vec2 v_texCoords;\n\
             void main(){\n\
                v_color = a_color;\n\
                v_color.a = v_color.a * (255.0/254.0);\n\
                v_texCoords = a_texCoord0;\n\
                gl_Position =  u_projectionViewMatrix * a_position;\n\
             }\n",
            "varying vec4 v_color;\n\
             varying vec2 v_texCoords;\n\
             uniform sampler2D u_texture;\n\
             void main(){\n\
               gl_FragColor = v_color * texture2D(u_texture, v_texCoords);\n\
             }\n",
        );

        let shared = Rc::new(FloorShared {
            vertices: RefCell::new(vec![0.0; (MAX_SPRITES * VERTEX_SIZE * 4) as usize]),
            vidx: Cell::new(0),
            pack_width: Cell::new(0.0),
            pack_height: Cell::new(0.0),
            texture: RefCell::new(None),
            error: RefCell::new(TextureRegion::default()),
        });

        let this = FloorRenderer {
            batch: Rc::new(FloorRenderBatch { base: BatchBase::default(), s: shared }),
            shader,
            combined_mat: RefCell::new(Mat::new()),
            cache: RefCell::new(Vec::new()),
            dirty: RefCell::new(Vec::new()),
            drawn_layer_set: RefCell::new(IntSet::new()),
            drawn_layers: RefCell::new(IntSeq::new()),
            used: RefCell::new(Vec::new()),
            underwater_blend: Blending::new4(Gl::srcAlpha, Gl::oneMinusSrcAlpha, Gl::dstAlpha, Gl::oneMinusSrcAlpha),
            underwater_draw: RefCell::new(Vec::new()),
        };

        Events::on(|_: &WorldLoadEvent| {
            if let Some(r) = Vars::renderer_opt() {
                r.blocks.floor.reload();
            }
        });

        this
    }

    /// `getVertexBuffer()`
    pub fn get_vertex_buffer(&self) -> std::cell::RefMut<'_, Vec<f32>> {
        self.batch.s.vertices.borrow_mut()
    }

    /// Queues up a cache change for a tile. Only runs in render loop.
    /// `recacheTile(Tile tile)`
    pub fn recache_tile(&self, tile: &Tile) {
        self.recache_tile_xy(tile.xi(), tile.yi());
    }

    /// `recacheTile(int x, int y)`
    pub fn recache_tile_xy(&self, x: i32, y: i32) {
        let mut dirty = self.dirty.borrow_mut();
        if dirty.is_empty() {
            return;
        }
        let (cx, cy) = (x / CHUNKSIZE, y / CHUNKSIZE);
        if cx >= 0 && cy >= 0 && (cx as usize) < dirty.len() && (cy as usize) < dirty[0].len() {
            dirty[cx as usize][cy as usize] = true;
        }
    }

    /// `drawFloor()`
    pub fn draw_floor(&self) {
        self.draw_floor_changes(true, false);
    }

    /// `drawFloor(boolean processChanges, boolean cacheIgnoreWalls)`
    pub fn draw_floor_changes(&self, process_changes: bool, cache_ignore_walls: bool) {
        if self.cache.borrow().is_empty() {
            return;
        }

        let camera = Core::camera();
        let pad = Vars::tilesize as f32 / 2.0;
        let (cache_w, cache_h) = {
            let c = self.cache.borrow();
            (c.len() as i32, c[0].len() as i32)
        };

        let cu = chunkunits() as f32;
        let minx = (((camera.position.x - camera.width / 2.0 - pad) / cu) as i32).max(0);
        let miny = (((camera.position.y - camera.height / 2.0 - pad) / cu) as i32).max(0);
        let maxx = Mathf::ceil((camera.position.x + camera.width / 2.0 + pad) / cu).min(cache_w);
        let maxy = Mathf::ceil((camera.position.y + camera.height / 2.0 + pad) / cu).min(cache_h);

        let layers = CacheLayer::all().len();

        self.drawn_layers.borrow_mut().clear();
        self.drawn_layer_set.borrow_mut().clear();

        let mut bounds = Rect::default();
        camera.bounds(&mut bounds);

        // preliminary layer check
        for x in minx..=maxx {
            for y in miny..=maxy {
                if !arc_core::util::structs::Structs::in_bounds_2d(x, y, cache_w as usize, cache_h as usize) {
                    continue;
                }
                let (xu, yu) = (x as usize, y as usize);

                let needs_cache = self.cache.borrow()[xu][yu].is_empty() || (self.dirty.borrow()[xu][yu] && process_changes);
                if needs_cache {
                    self.dirty.borrow_mut()[xu][yu] = false;
                    self.cache_chunk(x, y, cache_ignore_walls);
                }

                let cache = self.cache.borrow();
                let chunk = &cache[xu][yu];

                // loop through all layers, and add layer index if it exists
                for i in 0..layers {
                    if i < chunk.len() && chunk[i].as_ref().is_some_and(|m| m.bounds.overlaps(&bounds)) && i as i32 != CacheLayer::walls().id.get() {
                        self.drawn_layer_set.borrow_mut().add(i as i32);
                    }
                }
            }
        }

        {
            let set = self.drawn_layer_set.borrow();
            let mut layers = self.drawn_layers.borrow_mut();
            for l in set.iter() {
                layers.add(l);
            }
            layers.sort();
        }

        self.begin_draw();

        let n = self.drawn_layers.borrow().size;
        for i in 0..n {
            let id = self.drawn_layers.borrow().get(i);
            self.draw_layer(CacheLayer::all()[id as usize]);
        }

        self.underwater_draw.borrow_mut().clear();
    }

    /// `drawUnderwater(Runnable run)`
    pub fn draw_underwater(&self, run: Runnable) {
        self.underwater_draw.borrow_mut().push(run);
    }

    /// `beginDraw()`
    pub fn begin_draw(&self) {
        if self.cache.borrow().is_empty() {
            return;
        }

        Draw::flush();

        self.shader.bind();
        // coordinates of geometry are normalized to [0, 1] based on map size (normWidth/normHeight), so the matrix needs to be updated accordingly
        {
            let mut m = self.combined_mat.borrow_mut();
            m.set(&Core::camera().mat).translate(-PACK_PAD, -PACK_PAD).scale(self.batch.s.pack_width.get(), self.batch.s.pack_height.get());
            self.shader.set_uniform_matrix4("u_projectionViewMatrix", &m);
        }

        // only ever use the base environment texture
        self.batch.s.texture.borrow().as_ref().expect("NullPointerException: texture").bind_unit(0);

        Gl::enable(Gl::blend);
    }

    /// `drawLayer(CacheLayer layer)`
    pub fn draw_layer(&self, layer: &'static dyn CacheLayerT) {
        self.draw_layer_changes(layer, false);
    }

    /// `drawLayer(CacheLayer layer, boolean checkChanges)`
    pub fn draw_layer_changes(&self, layer: &'static dyn CacheLayerT, check_changes: bool) {
        if self.cache.borrow().is_empty() {
            return;
        }

        let camera = Core::camera();
        let (cache_w, cache_h) = {
            let c = self.cache.borrow();
            (c.len() as i32, c[0].len() as i32)
        };
        let cu = chunkunits() as f32;

        let minx = (((camera.position.x - camera.width / 2.0 - PAD) / cu) as i32).max(0);
        let miny = (((camera.position.y - camera.height / 2.0 - PAD) / cu) as i32).max(0);
        let maxx = Mathf::ceil((camera.position.x + camera.width / 2.0 + PAD) / cu).min(cache_w);
        let maxy = Mathf::ceil((camera.position.y + camera.height / 2.0 + PAD) / cu).min(cache_h);

        layer.begin();

        let mut bounds = Rect::default();
        camera.bounds(&mut bounds);

        for x in minx..=maxx {
            for y in miny..=maxy {
                if !arc_core::util::structs::Structs::in_bounds_2d(x, y, cache_w as usize, cache_h as usize) || self.cache.borrow()[x as usize][y as usize].is_empty() {
                    continue;
                }
                let (xu, yu) = (x as usize, y as usize);

                if self.dirty.borrow()[xu][yu] && check_changes {
                    self.dirty.borrow_mut()[xu][yu] = false;
                    self.cache_chunk(x, y, false);
                }

                let mut cache = self.cache.borrow_mut();
                if let Some(mesh) = cache[xu][yu][layer.id.get() as usize].as_mut() {
                    if mesh.bounds.overlaps(&bounds) {
                        let count = mesh.mesh.get_max_vertices() * 6 / 4;
                        mesh.mesh.render_range(&self.shader, Gl::triangles, 0, count);
                    }
                }
            }
        }

        // every underwater object needs to be drawn once per cache layer, which sucks.
        if layer.liquid.get() && !self.underwater_draw.borrow().is_empty() {
            Draw::blend(self.underwater_blend);

            let items: Vec<Runnable> = self.underwater_draw.borrow().clone();
            for item in items {
                item();
            }

            Draw::flush();
            Draw::blend(Blending::normal);
            Blending::normal.apply();

            self.begin_draw();
        }

        layer.end();
    }

    fn cache_chunk(&self, cx: i32, cy: i32, ignore_walls: bool) {
        self.used.borrow_mut().clear();
        let world = Vars::world();

        let mut tilex = (cx * CHUNKSIZE - 1).max(0);
        while tilex < (cx + 1) * CHUNKSIZE + 1 && tilex < world.width() {
            let mut tiley = (cy * CHUNKSIZE - 1).max(0);
            while tiley < (cy + 1) * CHUNKSIZE + 1 && tiley < world.height() {
                let tile = world.raw_tile(tilex, tiley);
                let wall = !ignore_walls && !tile.block().cache_layer.get().is_some_and(|l| CacheLayer::same(l, CacheLayer::normal()));

                if wall {
                    if let Some(l) = tile.block().cache_layer.get() {
                        self.add_used(l);
                    }
                }

                if !wall || world.is_accessible(tilex, tiley) {
                    if let Some(l) = tile.floor().cache_layer.get() {
                        self.add_used(l);
                    }
                }
                tiley += 1;
            }
            tilex += 1;
        }

        {
            let mut cache = self.cache.borrow_mut();
            let all = CacheLayer::all();
            if cache[cx as usize][cy as usize].is_empty() {
                cache[cx as usize][cy as usize] = (0..all.len()).map(|_| None).collect();
            }

            let meshes = &mut cache[cx as usize][cy as usize];
            for layer in all.iter() {
                if let Some(mut m) = meshes[layer.id.get() as usize].take() {
                    m.mesh.dispose();
                }
            }
        }

        let used: Vec<&'static dyn CacheLayerT> = self.used.borrow().clone();
        for layer in used {
            let mesh = self.cache_chunk_layer(cx, cy, layer, ignore_walls);
            self.cache.borrow_mut()[cx as usize][cy as usize][layer.id.get() as usize] = Some(mesh);
        }
    }

    fn add_used(&self, layer: &'static dyn CacheLayerT) {
        let mut used = self.used.borrow_mut();
        if !used.iter().any(|u| CacheLayer::same(*u, layer)) {
            used.push(layer);
        }
    }

    fn cache_chunk_layer(&self, cx: i32, cy: i32, layer: &'static dyn CacheLayerT, ignore_walls: bool) -> ChunkMesh {
        self.batch.s.vidx.set(0);

        let current = Core::batch();

        if CacheLayer::same(layer, CacheLayer::walls()) {
            Self::set_grow_sprites(true);
        }
        Core::set_batch(self.batch.clone());

        let world = Vars::world();
        for tilex in (cx * CHUNKSIZE)..((cx + 1) * CHUNKSIZE) {
            for tiley in (cy * CHUNKSIZE)..((cy + 1) * CHUNKSIZE) {
                let Some(tile) = world.tile(tilex, tiley) else { continue };
                let floor = tile.floor();

                let block_layer_is_layer = tile.block().cache_layer.get().is_some_and(|l| CacheLayer::same(l, layer));
                let floor_layer_is_layer = floor.cache_layer.get().is_some_and(|l| CacheLayer::same(l, layer));
                let block_is_wall_layer = tile.block().cache_layer.get().is_some_and(|l| CacheLayer::same(l, CacheLayer::walls()));

                if block_layer_is_layer && CacheLayer::same(layer, CacheLayer::walls()) && !(tile.is_darkened() && tile.data.get() >= 5) {
                    tile.block().draw_base(&tile);
                } else if floor_layer_is_layer && (ignore_walls || world.is_accessible(tile.xi(), tile.yi()) || !block_is_wall_layer || !tile.block().fills_tile.get()) {
                    floor.draw_base(&tile);
                } else if !floor_layer_is_layer && !CacheLayer::same(layer, CacheLayer::walls()) {
                    floor.draw_non_layer(&tile, layer);
                }
            }
        }

        Core::set_batch(current);
        Self::set_grow_sprites(false);

        let floats = self.batch.s.vidx.get();
        let ts = Vars::tilesize as f32;
        let mut mesh = ChunkMesh::new(
            true,
            floats / VERTEX_SIZE,
            0,
            vec![VertexAttribute::packed_position(), VertexAttribute::color(), VertexAttribute::packed_tex_coords()],
            cx as f32 * ts * CHUNKSIZE as f32 - ts / 2.0,
            cy as f32 * ts * CHUNKSIZE as f32 - ts / 2.0,
            (cx + 1) as f32 * ts * CHUNKSIZE as f32 + ts / 2.0,
            (cy + 1) as f32 * ts * CHUNKSIZE as f32 + ts / 2.0,
        );

        mesh.mesh.set_vertices_range(&self.batch.s.vertices.borrow(), 0, floats);

        // all indices are shared and identical
        mesh.mesh.indices = SpriteIndices::get();

        mesh
    }

    /// `reload()`
    pub fn reload(&self) {
        self.reload_walls(false);
    }

    /// `reload(boolean ignoreWalls)`
    pub fn reload_walls(&self, ignore_walls: bool) {
        // dispose all old meshes
        for x in self.cache.borrow_mut().iter_mut() {
            for y in x.iter_mut() {
                for mesh in y.iter_mut().flatten() {
                    mesh.mesh.dispose();
                }
            }
        }

        let world = Vars::world();
        let chunksx = Mathf::ceil(world.width() as f32 / CHUNKSIZE as f32);
        let chunksy = Mathf::ceil(world.height() as f32 / CHUNKSIZE as f32);
        let layers = if DYNAMIC { 0 } else { CacheLayer::all().len() };
        *self.cache.borrow_mut() = (0..chunksx).map(|_| (0..chunksy).map(|_| (0..layers).map(|_| None).collect()).collect()).collect();
        *self.dirty.borrow_mut() = vec![vec![false; chunksy as usize]; chunksx as usize];

        *self.batch.s.texture.borrow_mut() = Core::atlas().find("grass1").texture;
        *self.batch.s.error.borrow_mut() = Core::atlas().find("env-error");

        self.batch.s.pack_width.set(world.unit_width() as f32 + PACK_PAD * 2.0);
        self.batch.s.pack_height.set(world.unit_height() as f32 + PACK_PAD * 2.0);

        // pre-cache chunks
        if !DYNAMIC {
            Time::mark();

            for x in 0..chunksx {
                for y in 0..chunksy {
                    self.cache_chunk(x, y, ignore_walls);
                }
            }

            Log::debug("Generated world mesh: @ms", &[&Time::elapsed()]);
        }
    }
}

impl Default for FloorRenderer {
    fn default() -> Self {
        Self::new()
    }
}
