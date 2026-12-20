// port of: Mindustry-160.8/core/src/mindustry/editor/EditorRenderer.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::geom::vector::Vector;
use arc_core::graphics::color::whiteFloatBits;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::shader::Shader;
use arc_core::graphics::gl_class::Gl;
use arc_core::math::geom::point2::Point2;
use arc_core::struct_::int_set::IntSet;
use arc_core::util::tmp::Tmp;

use crate::content::blocks::Blocks;
use crate::editor::editor_sprite_cache::EditorSpriteCache;
use crate::graphics::cache_layer::CacheLayer;
use crate::graphics::shaders::Shaders;
use crate::vars::Vars;
use crate::world::tile::Tile;

const CHUNK_SIZE: i32 = 60;

fn pack_pad() -> f32 {
    Vars::tilesize as f32 * 10.0
}

/// `EditorRenderer`
pub struct EditorRenderer {
    chunks: RefCell<Vec<Vec<Option<EditorSpriteCache>>>>,
    recache_chunks: RefCell<IntSet>,
    width: Cell<i32>,
    height: Cell<i32>,
    pack_width: Cell<f32>,
    pack_height: Cell<f32>,

    shader: RefCell<Option<Rc<Shader>>>,
}

impl EditorRenderer {
    /// `EditorRenderer()`
    pub fn new() -> EditorRenderer {
        EditorRenderer {
            chunks: RefCell::new(Vec::new()),
            recache_chunks: RefCell::new(IntSet::new()),
            width: Cell::new(0),
            height: Cell::new(0),
            pack_width: Cell::new(0.0),
            pack_height: Cell::new(0.0),
            shader: RefCell::new(None),
        }
    }

    /// `resize(int width, int height)`
    pub fn resize(&self, width: i32, height: i32) {
        self.dispose();

        self.recache_chunks.borrow_mut().clear();
        let cw = (width as f32 / CHUNK_SIZE as f32).ceil() as usize;
        let ch = (height as f32 / CHUNK_SIZE as f32).ceil() as usize;
        *self.chunks.borrow_mut() = (0..cw).map(|_| (0..ch).map(|_| None).collect()).collect();

        self.width.set(width);
        self.height.set(height);
        let ts = Vars::tilesize as f32;
        self.pack_width.set(width as f32 * ts + pack_pad() * 2.0);
        self.pack_height.set(height as f32 * ts + pack_pad() * 2.0);

        // clear darkness
        for x in 0..width {
            for y in 0..height {
                if let Some(tile) = Vars::world().tile(x, y) {
                    if (tile.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::static_wall::StaticWall>().is_some() {
                        tile.data.set(0);
                    }
                }
            }
        }

        self.recache();
    }

    /// `draw(float tx, float ty, float tw, float th)`
    pub fn draw(&self, tx: f32, ty: f32, tw: f32, th: f32) {
        if self.shader.borrow().is_none() {
            *self.shader.borrow_mut() = Some(Shader::new_rc(
                "attribute vec4 a_position;
attribute vec4 a_color;
attribute vec2 a_texCoord0;
uniform mat4 u_projTrans;
varying vec4 v_color;
varying vec2 v_texCoords;
void main(){
   v_color = a_color;
   v_color.a = v_color.a * (255.0/254.0);
   v_texCoords = a_texCoord0;
   gl_Position = u_projTrans * a_position;
}
",
                "varying lowp vec4 v_color;
varying vec2 v_texCoords;
uniform sampler2D u_texture;

void main(){
  gl_FragColor = v_color * texture2D(u_texture, v_texCoords);
}
",
            ));
        }

        Draw::flush();

        let editor = Vars::editor();
        let renderer = Vars::renderer();
        let world = Vars::world();
        let ts = Vars::tilesize as f32;

        // don't process terrain updates every frame (helps with lag on low end devices)
        let do_update = Core::graphics().get_frame_id() % 2 == 0;

        let prev = renderer.animate_water.get();
        renderer.animate_water.set(false);

        Tmp::m4().set(&Draw::trans());
        Draw::trans_set(&arc_core::math::mat::Mat::new());

        let v3 = Core::camera().position;
        Core::camera().position.set_xy(world.width() as f32 / 2.0 * ts, world.height() as f32 / 2.0 * ts);
        Core::camera().width = 999999.0;
        Core::camera().height = 999999.0;
        let proj = Draw::proj();
        Core::camera().mat.set(&proj).mul(Tmp::m3().set_to_translation(tx, ty).scale(tw / (self.width.get() as f32 * ts), th / (self.height.get() as f32 * ts)).translate(4.0, 4.0));
        if editor.show_floor.get() {
            renderer.blocks.floor.draw_floor_changes(do_update, !editor.show_terrain.get());
        }

        Tmp::m2().set(&Draw::proj());

        // scissors are always enabled because this is drawn clipped in UI, make sure they don't interfere with drawing shadow events
        Gl::disable(Gl::scissorTest);

        if do_update {
            renderer.blocks.process_shadows_flags(!editor.show_buildings.get(), !editor.show_terrain.get());
        }

        Gl::enable(Gl::scissorTest);

        Draw::proj_set(&Core::camera().mat);

        Draw::shader(Shaders::darkness());
        let tex = renderer.blocks.with_shadow_buffer(|fb| fb.get_texture().clone());
        Draw::rect_wh(
            &Draw::wrap(&tex),
            world.width() as f32 * ts / 2.0 - ts / 2.0,
            world.height() as f32 * ts / 2.0 - ts / 2.0,
            world.width() as f32 * ts,
            -(world.height() as f32) * ts,
        );
        Draw::shader_reset();

        Draw::proj_set(Tmp::m2());

        renderer.blocks.floor.begin_draw();
        if editor.show_terrain.get() {
            renderer.blocks.floor.draw_layer_changes(CacheLayer::walls(), do_update);
        }
        renderer.animate_water.set(prev);

        if self.chunks.borrow().is_empty() {
            return;
        }

        if do_update {
            let mut pending = Vec::new();
            self.recache_chunks.borrow().each(|i| pending.push(i));
            for i in pending {
                self.recache_chunk(Point2::x_of(i) as i32, Point2::y_of(i) as i32);
            }
            self.recache_chunks.borrow_mut().clear();
        }

        if editor.show_buildings.get() {
            let shader = self.shader.borrow().clone().unwrap();
            shader.bind();
            let pp = pack_pad();
            shader.set_uniform_matrix4("u_projTrans", Tmp::m1().set(&Core::camera().mat).translate(-pp, -pp).scale(self.pack_width.get(), self.pack_height.get()));

            let mut chunks = self.chunks.borrow_mut();
            for column in chunks.iter_mut() {
                for mesh in column.iter_mut().flatten() {
                    mesh.render(&shader);
                }
            }
        }

        Core::camera().position.set(&v3);
        Draw::trans_set(Tmp::m4());
    }

    /// `updateStatic(int x, int y)`
    pub fn update_static(&self, x: i32, y: i32) {
        let floor = &Vars::renderer().blocks.floor;
        floor.recache_tile_xy(x, y);
        if x > 0 {
            floor.recache_tile_xy(x - 1, y);
        }
        if y > 0 {
            floor.recache_tile_xy(x, y - 1);
        }
        if x < Vars::world().width() - 1 {
            floor.recache_tile_xy(x + 1, y);
        }
        if y < Vars::world().height() - 1 {
            floor.recache_tile_xy(x, y + 1);
        }
    }

    /// `updateBlock(Tile tile)`
    pub fn update_block_tile(&self, tile: &Rc<Tile>) {
        self.update_block(tile.xi(), tile.yi());
        Vars::renderer().blocks.update_shadow_tile(tile);
    }

    /// `updateBlock(int x, int y)`
    pub fn update_block(&self, x: i32, y: i32) {
        self.recache_chunks.borrow_mut().add(Point2::pack(x / CHUNK_SIZE, y / CHUNK_SIZE));
    }

    /// `recache()`
    pub fn recache(&self) {
        let editor = Vars::editor();
        let renderer = Vars::renderer();
        renderer.blocks.floor.reload_walls(!editor.show_terrain.get());
        renderer.blocks.reload();

        let (cw, ch) = {
            let c = self.chunks.borrow();
            (c.len(), c.first().map_or(0, |x| x.len()))
        };
        for x in 0..cw {
            for y in 0..ch {
                self.recache_chunk(x as i32, y as i32);
            }
        }
        // this causes 2 recaches, but it's necessary to fix the wrong shadows after a reload
        if !editor.show_buildings.get() || !editor.show_terrain.get() {
            self.recache_shadows();
        }
    }

    /// `recacheTerrain()`
    pub fn recache_terrain(&self) {
        let editor = Vars::editor();
        let renderer = Vars::renderer();
        renderer.blocks.floor.reload_walls(!editor.show_terrain.get());
        renderer.blocks.reload();
        self.recache_shadows();
    }

    /// `recacheShadows()`
    pub fn recache_shadows(&self) {
        let editor = Vars::editor();
        Vars::renderer().blocks.update_shadows(!editor.show_buildings.get(), !editor.show_terrain.get());
    }

    /// `recacheChunk(int cx, int cy)`
    pub fn recache_chunk(&self, cx: i32, cy: i32) {
        {
            let mut chunks = self.chunks.borrow_mut();
            let Some(slot) = chunks.get_mut(cx as usize).and_then(|c| c.get_mut(cy as usize)) else { return };
            if let Some(mut old) = slot.take() {
                old.dispose();
            }
        }

        let pp = pack_pad();
        let mut cache = EditorSpriteCache::new(pp, pp, self.pack_width.get(), self.pack_height.get());

        let team_region: TextureRegion = Core::atlas().find("block-border");

        let mut tmp_tiles: Vec<Rc<Tile>> = Vec::new();
        let world = Vars::world();

        for x in cx * CHUNK_SIZE..(cx + 1) * CHUNK_SIZE {
            for y in cy * CHUNK_SIZE..(cy + 1) * CHUNK_SIZE {
                if let Some(tile) = world.tile(x, y) {
                    let block = tile.block();
                    if !crate::ctype::content::same(block, Blocks::air()) && block.cache_layer.get().is_some_and(|l| CacheLayer::same(l, CacheLayer::normal())) && tile.is_center() {
                        tmp_tiles.push(tile);
                    }
                }
            }
        }

        // Structs.comparingBool(b -> !b.block().synthetic()): stable sort, false first
        tmp_tiles.sort_by_key(|b| !b.block().synthetic());

        let ts = Vars::tilesize as f32;
        for tile in &tmp_tiles {
            let (x, y) = (tile.xi(), tile.yi());
            let block = tile.block();

            let Some(region) = block.full_icon.borrow().clone() else { continue };

            let width = region.width as f32 * region.scl();
            let height = region.height as f32 * region.scl();

            let build = tile.build();
            cache.draw(
                &region,
                x as f32 * ts + block.offset.get() - width / 2.0,
                y as f32 * ts + block.offset.get() - height / 2.0,
                width / 2.0,
                height / 2.0,
                width,
                height,
                match &build {
                    Some(b) if block.rotate.get() && block.rotate_draw_editor.get() => b.rotdeg(),
                    _ => 0.0,
                },
                whiteFloatBits(),
            );

            if let Some(b) = &build {
                cache.draw(
                    &team_region,
                    x as f32 * ts + block.offset.get() - width / 2.0,
                    y as f32 * ts + block.offset.get() - height / 2.0,
                    0.0,
                    0.0,
                    team_region.width as f32 * team_region.scl(),
                    team_region.height as f32 * team_region.scl(),
                    0.0,
                    b.team().color.get().to_float_bits(),
                );
            }
        }

        if !cache.is_empty() {
            cache.build();
            self.chunks.borrow_mut()[cx as usize][cy as usize] = Some(cache);
        }
    }

    /// `dispose()`
    pub fn dispose(&self) {
        let mut chunks = self.chunks.borrow_mut();
        for column in chunks.iter_mut() {
            for slot in column.iter_mut() {
                if let Some(c) = slot.as_mut() {
                    c.dispose();
                }
            }
        }
    }
}

impl Default for EditorRenderer {
    fn default() -> Self {
        Self::new()
    }
}
