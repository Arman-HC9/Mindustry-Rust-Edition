// port of: Mindustry-160.8/core/src/mindustry/graphics/BlockRenderer.java

//! Port notes: the Java quadtrees (`BlockQuadtree`, `BlockLightQuadtree`, `OverlayQuadtree`, `FloorQuadtree`) are
//! `QuadTree<Rc<Tile>>` with a hitbox function (`with_hitbox`), compared by tile identity. A `SpriteCache` is shared between
//! the chunk records and the `CacheBatch` in Java; here the cache of a layer list is swapped into the batch while a chunk is
//! cached.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;
use arc_core::graphics::g2d::cache_batch::CacheBatch;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::sprite_batch::SpriteBatch;
use arc_core::graphics::g2d::sprite_cache::SpriteCache;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::texture::TextureFilter;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::quad_tree::{HitboxFn, QuadTree};
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::int_set::IntSet;

use crate::content::blocks::Blocks;
use crate::game::event_type::{ClientLoadEvent, TileChangeEvent, TilePreChangeEvent, Trigger, WorldLoadEvent};
use crate::game::team::Team;
use crate::gen_::Buildingc;
use crate::graphics::building_cache_layer::BuildingCacheLayer;
use crate::graphics::cache_layer::CacheLayer;
use crate::graphics::floor_renderer::FloorRenderer;
use crate::graphics::layer::Layer;
use crate::graphics::shaders::Shaders;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::UpdateRenderState;
use crate::world::block::BlockT;
use crate::world::tile::Tile;

// TODO cracks take up far to much space, so I had to limit it to 7. this means larger blocks won't have cracks - draw tiling mirrored stuff instead?
pub const CRACK_REGIONS: i32 = 8;
pub const MAX_CRACK_SIZE: i32 = 7;
pub const CHUNK_SIZE: i32 = 30;
pub const MAX_SPRITES_PER_CACHE_TILE: i32 = 6;
/// `drawQuadtreeDebug`
pub const DRAW_QUADTREE_DEBUG: bool = false;
/// `blockDrawCountDebug`
pub const BLOCK_DRAW_COUNT_DEBUG: bool = false;

const INITIAL_REQUESTS: usize = 32 * 32;

/// `BlockRenderer.CacheChunk`
struct CacheChunk {
    /// whether the layer has a sprite cache
    has_cache: [bool; 2],
    /// index of cache variable in list of global sprite caches
    sprite_cache_indices: [i32; 2],
    cache_ids: [i32; 2],
    dirty: [bool; 2],
    last_seen_team: Option<&'static Team>,
}

impl CacheChunk {
    fn new() -> CacheChunk {
        CacheChunk { has_cache: [false; 2], sprite_cache_indices: [0; 2], cache_ids: [0; 2], dirty: [true; 2], last_seen_team: None }
    }
}

type TileTree = QuadTree<Rc<Tile>>;

fn new_tree(bounds: Rect, hitbox: HitboxFn<Rc<Tile>>) -> TileTree {
    QuadTree::with_hitbox(bounds, hitbox)
}

fn block_hitbox() -> HitboxFn<Rc<Tile>> {
    Rc::new(|tile: &Rc<Tile>, out: &mut Rect| {
        let block = tile.block();
        out.set_centered(tile.worldx() + block.offset.get(), tile.worldy() + block.offset.get(), block.clip_size.get());
    })
}

fn block_light_hitbox() -> HitboxFn<Rc<Tile>> {
    Rc::new(|tile: &Rc<Tile>, out: &mut Rect| {
        let block = tile.block();
        out.set_centered(tile.worldx() + block.offset.get(), tile.worldy() + block.offset.get(), block.light_clip_size.get());
    })
}

fn overlay_hitbox() -> HitboxFn<Rc<Tile>> {
    Rc::new(|tile: &Rc<Tile>, out: &mut Rect| {
        let overlay = tile.overlay();
        out.set_centered(tile.worldx(), tile.worldy(), overlay.light_clip_size.get());
    })
}

fn floor_hitbox() -> HitboxFn<Rc<Tile>> {
    Rc::new(|tile: &Rc<Tile>, out: &mut Rect| {
        let floor = tile.floor();
        out.set_centered(tile.worldx(), tile.worldy(), floor.light_clip_size.get());
    })
}

fn tree_remove(tree: &mut TileTree, tile: &Rc<Tile>) {
    tree.remove_by(tile, &|a, b| Rc::ptr_eq(a, b));
}

fn intersect_tiles(tree: &TileTree, bounds: &Rect) -> Vec<Rc<Tile>> {
    let mut out = Vec::new();
    tree.intersect_rect_each(bounds, &mut |t| out.push(t.clone()));
    out
}

/// The state of `BlockRenderer` (everything but `floor`, which `Renderer` needs while the world loads).
struct State {
    chunks_to_draw: IntSeq,
    chunks_to_draw_set: IntSet,
    tileview: Vec<Rc<Tile>>,
    tile_extra_cached_view: Vec<Rc<dyn Buildingc>>,
    tile_with_consumer_view: Vec<Rc<dyn Buildingc>>,
    lightview: Vec<Rc<Tile>>,
    update_floors: Vec<UpdateRenderState>,
    had_map_limit: bool,
    last_cam_x: i32,
    last_cam_y: i32,
    last_range_x: i32,
    last_range_y: i32,
    last_team: Option<&'static Team>,
    broken_fade: f32,
    shadows: FrameBuffer,
    dark: FrameBuffer,
    shadow_events: Vec<Rc<Tile>>,
    dark_events: IntSet,
    proc_links: IntSet,
    proc_lights: IntSet,
    block_tree: TileTree,
    block_cached_tree: TileTree,
    block_light_tree: TileTree,
    overlay_tree: TileTree,
    floor_tree: TileTree,
    cache_chunks: Vec<Vec<Option<CacheChunk>>>,
    cbatch: Rc<CacheBatch>,
    caches: [Vec<SpriteCache>; 2],
    queued_cache_draws: [Vec<IntSeq>; 2],
    queued_cache_indices: [IntSeq; 2],
    dirty_chunks: IntSet,
}

/// `BlockRenderer`
pub struct BlockRenderer {
    pub floor: FloorRenderer,
    pub cracks: RefCell<Vec<Vec<TextureRegion>>>,
    st: RefCell<State>,
    _unused: Cell<()>,
}

impl BlockRenderer {
    pub const crackRegions: i32 = CRACK_REGIONS;
    pub const maxCrackSize: i32 = MAX_CRACK_SIZE;
    pub const chunkSize: i32 = CHUNK_SIZE;
    pub const maxSpritesPerCacheTile: i32 = MAX_SPRITES_PER_CACHE_TILE;

    /// `shadowColor`
    pub fn shadow_color() -> Color {
        Color::rgbaf(0.0, 0.0, 0.0, 0.71)
    }

    /// `blendShadowColor`
    pub fn blend_shadow_color() -> Color {
        let mut c = Color::white;
        c.lerp(&Color::black, Self::shadow_color().a);
        c
    }

    /// `BlockRenderer()`
    pub fn new() -> BlockRenderer {
        let empty = || Rect::new(0.0, 0.0, 1.0, 1.0);
        let st = State {
            chunks_to_draw: IntSeq::new(),
            chunks_to_draw_set: IntSet::new(),
            tileview: Vec::with_capacity(INITIAL_REQUESTS),
            tile_extra_cached_view: Vec::new(),
            tile_with_consumer_view: Vec::new(),
            lightview: Vec::new(),
            update_floors: Vec::new(),
            had_map_limit: false,
            last_cam_x: 0,
            last_cam_y: 0,
            last_range_x: 0,
            last_range_y: 0,
            last_team: None,
            broken_fade: 0.0,
            shadows: FrameBuffer::new(),
            dark: FrameBuffer::new(),
            shadow_events: Vec::new(),
            dark_events: IntSet::new(),
            proc_links: IntSet::new(),
            proc_lights: IntSet::new(),
            block_tree: new_tree(empty(), block_hitbox()),
            block_cached_tree: new_tree(empty(), block_hitbox()),
            block_light_tree: new_tree(empty(), block_light_hitbox()),
            overlay_tree: new_tree(empty(), overlay_hitbox()),
            floor_tree: new_tree(empty(), floor_hitbox()),
            cache_chunks: Vec::new(),
            cbatch: Rc::new(CacheBatch::new_size(1)),
            caches: [Vec::new(), Vec::new()],
            queued_cache_draws: [Vec::new(), Vec::new()],
            queued_cache_indices: [IntSeq::new(), IntSeq::new()],
            dirty_chunks: IntSet::new(),
        };

        Events::on(|_: &ClientLoadEvent| {
            let r = Vars::renderer();
            *r.blocks.cracks.borrow_mut() = (1..=MAX_CRACK_SIZE)
                .map(|size| (0..CRACK_REGIONS).map(|i| Core::atlas().find(&format!("cracks-{size}-{i}"))).collect())
                .collect();
        });

        Events::on(|_: &WorldLoadEvent| {
            Vars::renderer().blocks.reload();
        });

        // sometimes darkness gets disabled.
        Events::run(Trigger::newGame, || {
            let r = Vars::renderer();
            if r.blocks.st.borrow().had_map_limit && !Vars::state().rules.limit_map_area {
                r.blocks.update_darkness();
                r.minimap.update_all();
            }
        });

        Events::on(|event: &TilePreChangeEvent| {
            let Some(r) = Vars::renderer_opt() else { return };
            let this = &r.blocks;
            let tile = &event.tile;
            if tile.block().draw_cached.get() {
                this.recache_building(tile.block().building_cache_layer.get(), tile);
            }

            let mut st = this.st.borrow_mut();
            if Self::index_block(tile) {
                tree_remove(&mut st.block_tree, tile);
                tree_remove(&mut st.block_light_tree, tile);
            }

            if Self::index_block_cached(tile) {
                tree_remove(&mut st.block_cached_tree, tile);
            }

            if Self::index_floor(tile) {
                tree_remove(&mut st.floor_tree, tile);
            }
            if Self::index_overlay(tile) {
                tree_remove(&mut st.overlay_tree, tile);
            }
        });

        Events::on(|event: &TileChangeEvent| {
            let Some(r) = Vars::renderer_opt() else { return };
            let this = &r.blocks;
            let tile = &event.tile;
            let visible = match tile.build() {
                None => true,
                Some(b) => !b.in_fog_to(Vars::player().team()),
            };
            if let Some(b) = tile.build() {
                b.set_was_visible(visible);
            }

            if tile.block().draw_cached.get() {
                this.recache_building(tile.block().building_cache_layer.get(), tile);
            }

            if visible {
                this.st.borrow_mut().shadow_events.push(tile.clone());
            }

            let camera = Core::camera();
            let tilesize = Vars::tilesize as f32;
            let avgx = (camera.position.x / tilesize) as i32;
            let avgy = (camera.position.y / tilesize) as i32;
            let rangex = (camera.width / tilesize / 2.0) as i32 + 2;
            let rangey = (camera.height / tilesize / 2.0) as i32 + 2;

            if (avgx - tile.xi()).abs() <= rangex && (avgy - tile.yi()).abs() <= rangey {
                let mut st = this.st.borrow_mut();
                st.last_cam_x = -99;
                st.last_cam_y = -99; // invalidate camera position so blocks get updated
            }

            this.invalidate_tile(tile);
            this.record_index(tile);
        });

        BlockRenderer { floor: FloorRenderer::new(), cracks: RefCell::new(Vec::new()), st: RefCell::new(st), _unused: Cell::new(()) }
    }

    /// `recacheBuilding(BuildingCacheLayer layer, Tile tile)`
    pub fn recache_building(&self, layer: BuildingCacheLayer, tile: &Rc<Tile>) {
        let mut st = self.st.borrow_mut();
        if st.cache_chunks.is_empty() {
            return;
        }

        let cx = tile.xi() / CHUNK_SIZE;
        let cy = tile.yi() / CHUNK_SIZE;

        if cx < 0 || cy < 0 || cx as usize >= st.cache_chunks.len() || cy as usize >= st.cache_chunks[0].len() {
            return;
        }

        let Some(chunk) = st.cache_chunks[cx as usize][cy as usize].as_mut() else { return };

        chunk.dirty[layer.ordinal() as usize] = true;

        let packed = Point2::pack(cx, cy);
        // don't re-cache the chunk unless it was in view
        if st.chunks_to_draw_set.contains(packed) {
            st.dirty_chunks.add(packed);
        }
    }

    /// `cacheChunk(int layer, int cx, int cy)`
    pub fn cache_chunk(&self, layer: i32, cx: i32, cy: i32) {
        let required = CHUNK_SIZE * CHUNK_SIZE * MAX_SPRITES_PER_CACHE_TILE;
        let l = layer as usize;
        let (cxu, cyu) = (cx as usize, cy as usize);

        let cbatch;
        let cache_index;
        {
            let mut st = self.st.borrow_mut();
            if st.cache_chunks[cxu][cyu].is_none() {
                st.cache_chunks[cxu][cyu] = Some(CacheChunk::new());
            }

            let has_cache = st.cache_chunks[cxu][cyu].as_ref().unwrap().has_cache[l];
            if !has_cache {
                let need_new = match st.caches[l].last_mut() {
                    None => true,
                    Some(last) => last.get_sprites_used() + required > last.get_sprite_capacity(),
                };
                if need_new {
                    // there's no sense adding leftover space, since it will never be used
                    st.caches[l].push(SpriteCache::new_size(16382 - (16382 % required), true));
                    st.queued_cache_draws[l].push(IntSeq::new());
                }

                cache_index = st.caches[l].len() as i32 - 1;
                let chunk = st.cache_chunks[cxu][cyu].as_mut().unwrap();
                chunk.has_cache[l] = true;
                chunk.sprite_cache_indices[l] = cache_index;
                st.caches[l][cache_index as usize].begin_cache();
            } else {
                cache_index = st.cache_chunks[cxu][cyu].as_ref().unwrap().sprite_cache_indices[l];
                let id = st.cache_chunks[cxu][cyu].as_ref().unwrap().cache_ids[l];
                st.caches[l][cache_index as usize].begin_cache_id(id);
            }

            cbatch = st.cbatch.clone();
            // `cbatch.cache = cache`
            std::mem::swap(&mut *cbatch.cache.borrow_mut(), &mut st.caches[l][cache_index as usize]);
        }

        let last_batch = Core::batch();
        Draw::flush();
        Core::set_batch(cbatch.clone());

        let pteam = Vars::player().team();
        self.st.borrow_mut().cache_chunks[cxu][cyu].as_mut().unwrap().last_seen_team = Some(pteam);

        let x1 = cx * CHUNK_SIZE;
        let y1 = cy * CHUNK_SIZE;
        let x2 = x1 + CHUNK_SIZE;
        let y2 = y1 + CHUNK_SIZE;
        let ts = Vars::tilesize as f32;

        let tiles = {
            let st = self.st.borrow();
            let mut out = Vec::new();
            st.block_cached_tree.intersect_each(
                (cx * CHUNK_SIZE) as f32 * ts,
                (cy * CHUNK_SIZE) as f32 * ts,
                CHUNK_SIZE as f32 * ts,
                CHUNK_SIZE as f32 * ts,
                &mut |t| out.push(t.clone()),
            );
            out
        };

        for tile in tiles {
            // only draw blocks strictly inside the chunk
            let (tx, ty) = (tile.xi(), tile.yi());
            if !(tx >= x1 && tx < x2 && ty >= y1 && ty < y2) || !tile.block().draw_cached.get() || tile.block().building_cache_layer.get().ordinal() != layer {
                continue;
            }

            let block = tile.block();
            let build = tile.build();

            let visible = build.as_ref().is_none_or(|b| !b.in_fog_to(pteam));

            if visible || build.as_ref().is_some_and(|b| b.was_visible()) {
                block.draw_base_cached(&tile);
                Draw::reset();
                Draw::z(Layer::block);

                if let Some(build) = &build {
                    if !std::ptr::eq(build.team(), pteam) && build.block().draw_team_overlay.get() {
                        build.draw_team();
                        Draw::z(Layer::block);
                    }
                }
                Draw::reset();
            }
        }

        Draw::flush();
        Core::set_batch(last_batch);

        let mut st = self.st.borrow_mut();
        st.cache_chunks[cxu][cyu].as_mut().unwrap().dirty[l] = false;
        std::mem::swap(&mut *cbatch.cache.borrow_mut(), &mut st.caches[l][cache_index as usize]);
        let cache = &mut st.caches[l][cache_index as usize];
        cache.reserve(required);
        let id = cache.end_cache();
        st.cache_chunks[cxu][cyu].as_mut().unwrap().cache_ids[l] = id;
    }

    /// `reload()`
    pub fn reload(&self) {
        let world = Vars::world();
        let (uw, uh) = (world.unit_width() as f32, world.unit_height() as f32);
        let player_team = Vars::player_opt().map(|p| p.team());
        {
            let mut st = self.st.borrow_mut();
            st.block_tree = new_tree(Rect::new(0.0, 0.0, uw, uh), block_hitbox());
            st.block_cached_tree = new_tree(Rect::new(0.0, 0.0, uw, uh), block_hitbox());
            st.block_light_tree = new_tree(Rect::new(0.0, 0.0, uw, uh), block_light_hitbox());
            st.overlay_tree = new_tree(Rect::new(0.0, 0.0, uw, uh), overlay_hitbox());
            st.floor_tree = new_tree(Rect::new(0.0, 0.0, uw, uh), floor_hitbox());

            for arr in st.caches.iter_mut() {
                for cache in arr.iter_mut() {
                    cache.dispose();
                }
                arr.clear();
            }
            for arr in st.queued_cache_draws.iter_mut() {
                arr.clear();
            }

            let chunksx = Mathf::ceil(world.width() as f32 / CHUNK_SIZE as f32);
            let chunksy = Mathf::ceil(world.height() as f32 / CHUNK_SIZE as f32);

            st.cache_chunks = (0..chunksx).map(|_| (0..chunksy).map(|_| None).collect()).collect();

            st.shadow_events.clear();
            st.update_floors.clear();
            st.last_cam_x = -99;
            st.last_cam_y = -99; // invalidate camera position so blocks get updated
            st.had_map_limit = Vars::state().rules.limit_map_area;

            st.shadows.get_texture().set_filter_min_mag(TextureFilter::linear, TextureFilter::linear);
            st.shadows.resize(world.width(), world.height());
            st.shadows.begin_clear(&Color::white);
            let (sw, sh) = (st.shadows.get_width(), st.shadows.get_height());
            Draw::proj_ortho(0.0, 0.0, sw as f32, sh as f32);

            Draw::color_c(&Self::blend_shadow_color());
        }

        let tiles = world.tiles();
        for tile in tiles.iter() {
            self.record_index(&tile);

            if tile.floor().update_render(&tile) {
                self.st.borrow_mut().update_floors.push(UpdateRenderState::new(tile.clone(), tile.floor()));
            }

            if tile.overlay().update_render(&tile) {
                self.st.borrow_mut().update_floors.push(UpdateRenderState::new(tile.clone(), tile.overlay()));
            }

            if let Some(build) = tile.build() {
                let state = Vars::state();
                if player_team.is_some_and(|pt| std::ptr::eq(tile.team(), pt) || !state.rules.fog || (build.visible_flags() & (1i64 << pt.id)) != 0) {
                    build.set_was_visible(true);
                }
            }

            if tile.block().display_shadow(&tile) && tile.build().is_none_or(|b| b.was_visible()) {
                Fill::rect(tile.xi() as f32 + 0.5, tile.yi() as f32 + 0.5, 1.0, 1.0);
            }
        }

        Draw::flush();
        Draw::color();
        self.st.borrow_mut().shadows.end();

        self.update_darkness();
    }

    /// `updateShadows(boolean ignoreBuildings, boolean ignoreTerrain)`
    pub fn update_shadows(&self, ignore_buildings: bool, ignore_terrain: bool) {
        let world = Vars::world();
        {
            let mut st = self.st.borrow_mut();
            st.shadows.get_texture().set_filter_min_mag(TextureFilter::linear, TextureFilter::linear);
            st.shadows.resize(world.width(), world.height());
            st.shadows.begin_clear(&Color::white);
            let (sw, sh) = (st.shadows.get_width(), st.shadows.get_height());
            Draw::proj_ortho(0.0, 0.0, sw as f32, sh as f32);
            Draw::color_c(&Self::blend_shadow_color());
        }

        let tiles = world.tiles();
        for tile in tiles.iter() {
            if tile.block().display_shadow(&tile)
                && tile.build().is_none_or(|b| b.was_visible())
                && !(ignore_buildings && !tile.block().is_static())
                && !(ignore_terrain && tile.block().is_static())
            {
                Fill::rect(tile.xi() as f32 + 0.5, tile.yi() as f32 + 0.5, 1.0, 1.0);
            }
        }

        Draw::flush();
        Draw::color();
        self.st.borrow_mut().shadows.end();
    }

    /// `updateDarkness()`
    pub fn update_darkness(&self) {
        let world = Vars::world();
        let rules = &Vars::state().rules;
        {
            let mut st = self.st.borrow_mut();
            st.dark_events.clear();
            st.dark.get_texture().set_filter(TextureFilter::linear);
            st.dark.resize(world.width(), world.height());

            // fill darkness with black when map area is limited
            st.dark.begin_clear(&if rules.limit_map_area { Color::black } else { Color::white });
            let (dw, dh) = (st.dark.get_width(), st.dark.get_height());
            Draw::proj_ortho(0.0, 0.0, dw as f32, dh as f32);

            // clear out initial starting area
            if rules.limit_map_area {
                Draw::color_c(&Color::white);
                Fill::crect(rules.limit_x as f32, rules.limit_y as f32, rules.limit_width as f32, rules.limit_height as f32);
            }
        }

        let tiles = world.tiles();
        for tile in tiles.iter() {
            // skip lighting outside rect
            if rules.limit_map_area
                && !Rect::contains_point_static(rules.limit_x as f32, rules.limit_y as f32, (rules.limit_width - 1) as f32, (rules.limit_height - 1) as f32, tile.xi() as f32, tile.yi() as f32)
            {
                continue;
            }

            let darkness = world.get_darkness(tile.xi(), tile.yi());

            if darkness > 0.0 {
                let dark = 1.0 - ((darkness + 0.5) / 4.0).min(1.0);
                Draw::colorl(dark);
                Fill::rect(tile.xi() as f32 + 0.5, tile.yi() as f32 + 0.5, 1.0, 1.0);
            }
        }

        Draw::flush();
        Draw::color();
        self.st.borrow_mut().dark.end();
    }

    /// `invalidateTile(Tile tile)`
    pub fn invalidate_tile(&self, tile: &Rc<Tile>) {
        let camera = Core::camera();
        let tilesize = Vars::tilesize as f32;
        let avgx = (camera.position.x / tilesize) as i32;
        let avgy = (camera.position.y / tilesize) as i32;
        let rangex = (camera.width / tilesize / 2.0) as i32 + 3;
        let rangey = (camera.height / tilesize / 2.0) as i32 + 3;

        if (avgx - tile.xi()).abs() <= rangex && (avgy - tile.yi()).abs() <= rangey {
            let mut st = self.st.borrow_mut();
            st.last_cam_x = -99;
            st.last_cam_y = -99; // invalidate camera position so blocks get updated
        }
    }

    /// `getShadowBuffer()`: runs `f` on the shadow buffer.
    pub fn with_shadow_buffer<R>(&self, f: impl FnOnce(&FrameBuffer) -> R) -> R {
        f(&self.st.borrow().shadows)
    }

    /// `removeFloorIndex(Tile tile)`
    pub fn remove_floor_index(&self, tile: &Rc<Tile>) {
        if Self::index_floor(tile) {
            tree_remove(&mut self.st.borrow_mut().floor_tree, tile);
        }
    }

    /// `addFloorIndex(Tile tile)`
    pub fn add_floor_index(&self, tile: &Rc<Tile>) {
        if Self::index_floor(tile) {
            self.st.borrow_mut().floor_tree.insert(tile.clone());
        }
    }

    /// `removeOverlayIndex(Tile tile)`
    pub fn remove_overlay_index(&self, tile: &Rc<Tile>) {
        if Self::index_overlay(tile) {
            tree_remove(&mut self.st.borrow_mut().overlay_tree, tile);
        }
    }

    /// `addOverlayIndex(Tile tile)`
    pub fn add_overlay_index(&self, tile: &Rc<Tile>) {
        if Self::index_overlay(tile) {
            self.st.borrow_mut().overlay_tree.insert(tile.clone());
        }
    }

    fn index_block(tile: &Rc<Tile>) -> bool {
        let block = tile.block();
        tile.is_center() && !block.is_air() && block.cache_layer.get().is_some_and(|l| CacheLayer::same(l, CacheLayer::normal()))
    }

    fn index_block_cached(tile: &Rc<Tile>) -> bool {
        tile.is_center() && tile.block().draw_cached.get()
    }

    fn index_overlay(tile: &Rc<Tile>) -> bool {
        !tile.block().obstructs_light.get() && tile.overlay().emit_light.get() && Vars::world().get_darkness(tile.xi(), tile.yi()) < 3.0
    }

    fn index_floor(tile: &Rc<Tile>) -> bool {
        !tile.block().obstructs_light.get() && tile.floor().emit_light.get() && Vars::world().get_darkness(tile.xi(), tile.yi()) < 3.0
    }

    fn record_index(&self, tile: &Rc<Tile>) {
        let mut st = self.st.borrow_mut();
        if Self::index_block(tile) {
            st.block_tree.insert(tile.clone());
            st.block_light_tree.insert(tile.clone());
        }

        if Self::index_block_cached(tile) {
            st.block_cached_tree.insert(tile.clone());
        }

        if Self::index_overlay(tile) {
            st.overlay_tree.insert(tile.clone());
        }

        if Self::index_floor(tile) {
            st.floor_tree.insert(tile.clone());
        }
    }

    /// `recacheWall(Tile tile)`
    pub fn recache_wall(&self, tile: &Rc<Tile>) {
        let world = Vars::world();
        let r = Vars::darkRadius;
        for cx in (tile.xi() - r)..=(tile.xi() + r) {
            for cy in (tile.yi() - r)..=(tile.yi() + r) {
                if let Some(other) = world.tile(cx, cy) {
                    self.st.borrow_mut().dark_events.add(other.pos());
                    self.floor.recache_tile(&other);
                    Vars::renderer().minimap.update_pixel(&other);
                }
            }
        }
    }

    /// `checkChanges()`
    pub fn check_changes(&self) {
        let world = Vars::world();
        let events: Vec<i32> = self.st.borrow().dark_events.iter().collect();
        for pos in events {
            if let Some(tile) = world.tile_pos(pos) {
                if tile.block().fills_tile.get() {
                    tile.data.set(world.get_wall_darkness(&tile));
                }
            }
        }
    }

    /// `drawDarkness()`
    pub fn draw_darkness(&self) {
        let world = Vars::world();
        let has_events = !self.st.borrow().dark_events.is_empty();
        if has_events {
            Draw::flush();
            {
                let mut st = self.st.borrow_mut();
                st.dark.begin();
                let (dw, dh) = (st.dark.get_width(), st.dark.get_height());
                Draw::proj_ortho(0.0, 0.0, dw as f32, dh as f32);
            }

            let events: Vec<i32> = self.st.borrow().dark_events.iter().collect();
            for pos in events {
                let Some(tile) = world.tile_pos(pos) else { continue };
                let darkness = world.get_darkness(tile.xi(), tile.yi());
                // then draw the shadow
                Draw::colorl(if darkness <= 0.0 { 1.0 } else { 1.0 - ((darkness + 0.5) / 4.0).min(1.0) });
                Fill::rect(tile.xi() as f32 + 0.5, tile.yi() as f32 + 0.5, 1.0, 1.0);
            }

            Draw::flush();
            Draw::color();
            let mut st = self.st.borrow_mut();
            st.dark.end();
            st.dark_events.clear();

            Draw::proj_camera(Core::camera());
        }

        Draw::shader(Shaders::darkness());
        Draw::fbo_offset(self.st.borrow().dark.get_texture(), world.width(), world.height(), Vars::tilesize, Vars::tilesize as f32 / 2.0);
        Draw::shader_reset();
    }

    /// `drawDestroyed()`
    pub fn draw_destroyed(&self) {
        if !Core::settings().get_bool("destroyedblocks") {
            return;
        }

        let input = Vars::control().input();
        let target = if input.is_placing() || input.is_breaking() || (input.is_rebuild_selecting() && !Core::scene().has_keyboard()) { 1.0 } else { 0.0 };
        let fade = {
            let mut st = self.st.borrow_mut();
            st.broken_fade = Mathf::lerp_delta(st.broken_fade, target, 0.1);
            st.broken_fade
        };

        if fade > 0.001 {
            let ts = Vars::tilesize as f32;
            let mut r1 = arc_core::math::geom::rect::Rect::default();
            Core::camera().bounds(&mut r1).grow(ts * 2.0);
            let plans = Vars::player().team().data().plans.borrow().clone();
            for plan in plans.iter() {
                let b = plan.block;
                let (px, py) = (plan.x as f32 * ts + b.offset.get(), plan.y as f32 * ts + b.offset.get());
                let mut r2 = arc_core::math::geom::rect::Rect::default();
                r2.set_size_xy(b.size.get() as f32 * ts).set_center(px, py);
                if !r1.overlaps(&r2) {
                    continue;
                }

                Draw::alpha(0.33 * fade);
                Draw::mixcol_a(&Color::white, 0.2 + Mathf::absin(Time::get().global_time, 6.0, 0.2));
                if let Some(icon) = b.full_icon.borrow().as_ref() {
                    Draw::rect_rot(icon, px, py, if b.rotate.get() { plan.rotation as f32 * 90.0 + b.visual_rotation_offset.get() } else { 0.0 });
                }
            }
            Draw::reset();
        }
    }

    /// `processShadows()`
    pub fn process_shadows(&self) {
        self.process_shadows_flags(false, false);
    }

    /// `processShadows(boolean ignoreBuildings, boolean ignoreTerrain)`
    pub fn process_shadows_flags(&self, ignore_buildings: bool, ignore_terrain: bool) {
        if !self.st.borrow().shadow_events.is_empty() {
            Draw::flush();
            {
                let mut st = self.st.borrow_mut();
                st.shadows.begin();
                let (sw, sh) = (st.shadows.get_width(), st.shadows.get_height());
                Draw::proj_ortho(0.0, 0.0, sw as f32, sh as f32);
            }

            let events = std::mem::take(&mut self.st.borrow_mut().shadow_events);
            let fog = Vars::state().rules.fog;
            for tile in events {
                // draw white/shadow color depending on blend
                let white = !tile.block().display_shadow(&tile)
                    || (fog && tile.build().is_some_and(|b| !b.was_visible()))
                    || (ignore_buildings && !tile.block().is_static())
                    || (ignore_terrain && tile.block().is_static());
                Draw::color_c(&if white { Color::white } else { Self::blend_shadow_color() });
                Fill::rect(tile.xi() as f32 + 0.5, tile.yi() as f32 + 0.5, 1.0, 1.0);
            }

            Draw::flush();
            Draw::color();
            self.st.borrow_mut().shadows.end();

            Draw::proj_camera(Core::camera());
        }
    }

    /// `drawShadows()`
    pub fn draw_shadows(&self) {
        self.process_shadows();

        let world = Vars::world();
        let ts = Vars::tilesize as f32;
        let camera = Core::camera();
        let ww = world.width() as f32 * ts;
        let wh = world.height() as f32 * ts;
        let x = camera.position.x + ts / 2.0;
        let y = camera.position.y + ts / 2.0;
        let u = (x - camera.width / 2.0) / ww;
        let v = (y - camera.height / 2.0) / wh;
        let u2 = (x + camera.width / 2.0) / ww;
        let v2 = (y + camera.height / 2.0) / wh;

        let mut tr = TextureRegion::default();
        tr.set_texture(self.st.borrow().shadows.get_texture());
        tr.set_uv(u, v2, u2, v);

        Draw::shader(Shaders::darkness());
        Draw::rect_wh(&tr, camera.position.x, camera.position.y, camera.width, camera.height);
        Draw::shader_reset();
    }

    /// Process all blocks to draw.
    /// `processBlocks()`
    pub fn process_blocks(&self) {
        let camera = Core::camera();
        let ts = Vars::tilesize as f32;
        let avgx = (camera.position.x / ts) as i32;
        let avgy = (camera.position.y / ts) as i32;
        let rangex = (camera.width / ts / 2.0) as i32;
        let rangey = (camera.height / ts / 2.0) as i32;

        if !Vars::state().is_paused() {
            let st = self.st.borrow();
            for tile in st.update_floors.iter() {
                tile.floor.render_update(tile);
            }
        }

        let pteam = Vars::player().team();
        {
            let st = self.st.borrow();
            if avgx == st.last_cam_x && avgy == st.last_cam_y && st.last_range_x == rangex && st.last_range_y == rangey && st.last_team.is_some_and(|t| std::ptr::eq(t, pteam)) {
                return;
            }
        }

        let mut bounds = Rect::default();
        camera.bounds(&mut bounds);
        bounds.grow(ts * 2.0);

        // collect everything that intersects the view first: the callbacks below touch the renderer state
        let (floor_tiles, overlay_tiles, light_tiles, block_tiles) = {
            let mut st = self.st.borrow_mut();
            st.chunks_to_draw.clear();
            st.chunks_to_draw_set.clear();
            st.last_team = Some(pteam);

            st.tileview.clear();
            st.tile_extra_cached_view.clear();
            st.tile_with_consumer_view.clear();
            st.lightview.clear();
            st.proc_links.clear();
            st.proc_lights.clear();
            st.dirty_chunks.clear();

            (
                intersect_tiles(&st.floor_tree, &bounds),
                intersect_tiles(&st.overlay_tree, &bounds),
                intersect_tiles(&st.block_light_tree, &bounds),
                intersect_tiles(&st.block_tree, &bounds),
            )
        };

        // draw floor lights
        {
            let mut st = self.st.borrow_mut();
            st.lightview.extend(floor_tiles);
            st.lightview.extend(overlay_tiles);
        }

        for tile in light_tiles {
            if tile.block().emit_light.get() {
                let add = match tile.build() {
                    None => true,
                    Some(b) => self.st.borrow_mut().proc_lights.add(b.pos()),
                };
                if add {
                    self.st.borrow_mut().lightview.push(tile);
                }
            }
        }

        for tile in block_tiles {
            let build = tile.build();
            let block = tile.block();

            if block.draw_cached.get() {
                let coords = Point2::pack(tile.xi() / CHUNK_SIZE, tile.yi() / CHUNK_SIZE);
                let mut st = self.st.borrow_mut();
                if st.chunks_to_draw_set.add(coords) {
                    st.chunks_to_draw.add(coords);
                }
            }

            if let Some(b) = &build {
                if block.has_consumers.get() && std::ptr::eq(b.team(), pteam) {
                    self.st.borrow_mut().tile_with_consumer_view.push(b.clone());
                }
            }

            if !block.draw_dynamic.get() {
                if let Some(b) = build {
                    self.st.borrow_mut().tile_extra_cached_view.push(b);
                }
                continue;
            }

            if build.as_ref().is_none_or(|b| self.st.borrow_mut().proc_links.add(b.id())) {
                self.st.borrow_mut().tileview.push(tile.clone());
            }

            if let Some(build) = &build {
                if build.power().as_ref().is_some_and(|p| p.links.size() > 0) {
                    let mut out = arc_core::struct_::seq::Seq::new();
                    build.get_power_connections(&mut out);
                    for other in out.iter() {
                        let c: &'static dyn crate::ctype::content::ContentT = other.block().this();
                        let is_node = c.find_class::<crate::world::blocks::power::power_node::PowerNode>().is_some();
                        if is_node && self.st.borrow_mut().proc_links.add(other.id()) {
                            // TODO need a generic way to render connections!
                            self.st.borrow_mut().tileview.push(other.tile());
                        }
                    }
                }
            }
        }

        {
            let mut st = self.st.borrow_mut();
            for seq in st.queued_cache_indices.iter_mut() {
                seq.clear();
            }

            for arr in st.queued_cache_draws.iter_mut() {
                for seq in arr.iter_mut() {
                    seq.clear();
                }
            }
        }

        // begin by checking any stale/uncached chunks, and caching them if necessary
        let n = self.st.borrow().chunks_to_draw.size;
        for k in 0..n {
            let xy = self.st.borrow().chunks_to_draw.get(k);
            let cx = Point2::x_of(xy) as i32;
            let cy = Point2::y_of(xy) as i32;

            let (stale, dirty) = {
                let st = self.st.borrow();
                match &st.cache_chunks[cx as usize][cy as usize] {
                    None => (true, [false; 2]),
                    Some(chunk) => (!chunk.last_seen_team.is_some_and(|t| std::ptr::eq(t, pteam)), chunk.dirty),
                }
            };

            if stale {
                for i in 0..BuildingCacheLayer::amount {
                    self.cache_chunk(i, cx, cy);
                }
            } else {
                for i in 0..BuildingCacheLayer::amount {
                    if dirty[i as usize] {
                        self.cache_chunk(i, cx, cy);
                    }
                }
            }

            // in case it was null (it can never be null after caching)
            let mut st = self.st.borrow_mut();
            for layer in 0..BuildingCacheLayer::amount as usize {
                // record the sprite cache IDs that will be drawn in queuedCacheIndices, and record the actual cache IDs of the respective sprite caches in queuedCacheDraws
                let (sci, cid) = {
                    let chunk = st.cache_chunks[cx as usize][cy as usize].as_ref().unwrap();
                    (chunk.sprite_cache_indices[layer], chunk.cache_ids[layer])
                };
                let empty = st.queued_cache_draws[layer][sci as usize].is_empty();
                if empty {
                    st.queued_cache_indices[layer].add(sci);
                }

                st.queued_cache_draws[layer][sci as usize].add(cid);
            }
        }

        let mut st = self.st.borrow_mut();
        st.last_cam_x = avgx;
        st.last_cam_y = avgy;
        st.last_range_x = rangex;
        st.last_range_y = rangey;
    }

    /// `drawBlocks()`
    pub fn draw_blocks(&self) {
        let pteam = Vars::player().team();

        self.draw_destroyed();

        if self.st.borrow().chunks_to_draw.size > 0 {
            for mlayer in 0..BuildingCacheLayer::amount {
                let layer = mlayer as usize;
                let z = BuildingCacheLayer::layers[layer];

                Draw::draw(
                    z,
                    Rc::new(move || {
                        let r = Vars::renderer();
                        let this = &r.blocks;
                        if layer == 0 {
                            let dirty: Vec<i32> = this.st.borrow().dirty_chunks.iter().collect();
                            for c in dirty {
                                let (cx, cy) = (Point2::x_of(c) as i32, Point2::y_of(c) as i32);
                                let chunk_dirty = this.st.borrow().cache_chunks[cx as usize][cy as usize].as_ref().map(|c| c.dirty);
                                for l in 0..BuildingCacheLayer::amount {
                                    if chunk_dirty.is_none_or(|d| d[l as usize]) {
                                        this.cache_chunk(l, cx, cy);
                                    }
                                }
                            }
                            this.st.borrow_mut().dirty_chunks.clear();

                            // minor optimization: don't transfer the matrix every time
                            let shader = SpriteCache::get_default_shader();
                            shader.shader().bind();
                            shader.shader().set_uniform_matrix4("u_projectionViewMatrix", &Core::camera().mat);
                        }

                        let indices: Vec<i32> = (0..this.st.borrow().queued_cache_indices[layer].size).map(|i| this.st.borrow().queued_cache_indices[layer].get(i)).collect();
                        for sprite_cache_index in indices {
                            Draw::flush();
                            let to_draw: Vec<i32> = {
                                let st = this.st.borrow();
                                let seq = &st.queued_cache_draws[layer][sprite_cache_index as usize];
                                (0..seq.size).map(|i| seq.get(i)).collect()
                            };
                            let mut st = this.st.borrow_mut();
                            let sprites = &mut st.caches[layer][sprite_cache_index as usize];
                            sprites.begin_uniforms(false);
                            for id in to_draw {
                                sprites.draw(id);
                            }
                            sprites.end();
                        }
                    }),
                );
            }
        }

        // only used when `BLOCK_DRAW_COUNT_DEBUG` = true
        let mut block_draw_sprites: Vec<(&'static dyn BlockT, i32)> = Vec::new();
        let mut block_draw_total: Vec<(&'static dyn BlockT, i32)> = Vec::new();
        let increment = |map: &mut Vec<(&'static dyn BlockT, i32)>, block: &'static dyn BlockT, amount: i32| match map.iter_mut().find(|(b, _)| b.id.get() == block.id.get()) {
            Some(e) => e.1 += amount,
            None => map.push((block, amount)),
        };

        // draw most tile stuff
        let tileview: Vec<Rc<Tile>> = self.st.borrow().tileview.clone();
        for tile in tileview {
            let block = tile.block();
            let build = tile.build();

            Draw::z(Layer::block);

            let visible = build.as_ref().is_none_or(|b| !b.in_fog_to(pteam));

            if !block.is_air() && (visible || build.as_ref().is_some_and(|b| b.was_visible())) {
                SpriteBatch::set_total_draw_calls(0);
                block.draw_base(&tile);
                Draw::reset();
                Draw::z(Layer::block);

                if block.custom_shadow.get() {
                    Draw::z(Layer::block - 1.0);
                    block.draw_shadow(&tile);
                    Draw::z(Layer::block);
                }

                if let Some(build) = &build {
                    if visible {
                        build.set_visible_flags(build.visible_flags() | (1i64 << pteam.id));
                        if !build.was_visible() {
                            build.set_was_visible(true);
                            self.update_shadow(build.as_ref());
                            Vars::renderer().minimap.update_tile(&build.tile());
                            if block.draw_cached.get() {
                                build.recache();
                            }
                        }
                    }

                    if build.damaged() {
                        Draw::z(Layer::blockCracks);
                        build.draw_cracks();
                        Draw::z(Layer::block);
                    }

                    if !std::ptr::eq(build.team(), pteam) && build.block().draw_team_overlay.get() {
                        build.draw_team();
                        Draw::z(Layer::block);
                    }
                }

                Draw::reset();

                if BLOCK_DRAW_COUNT_DEBUG {
                    increment(&mut block_draw_total, block, 1);
                    if SpriteBatch::total_draw_calls() > 0 {
                        increment(&mut block_draw_sprites, block, SpriteBatch::total_draw_calls() as i32);
                    }
                }
            }
        }

        if BLOCK_DRAW_COUNT_DEBUG && Core::graphics().get_frame_id() % 30 == 0 {
            let total: i32 = block_draw_sprites.iter().map(|e| e.1).sum();
            block_draw_sprites.sort_by_key(|e| std::cmp::Reverse(e.1));
            let entries: Vec<String> = block_draw_sprites
                .iter()
                .map(|(block, amount)| {
                    let count = block_draw_total.iter().find(|(b, _)| b.id.get() == block.id.get()).map_or(0, |e| e.1);
                    format!("{}: {amount} (average: {})", block.name, Strings::auto_fixed(*amount as f32 / count as f32, 1))
                })
                .collect();
            Log::info(&format!("Draw calls:\n{}\nTOTAL: {total}\n", entries.join("\n")), &[]);
        }

        // draw overlay of extra cached tiles (they otherwise wouldn't draw cracks / status overlays)
        let extra: Vec<Rc<dyn Buildingc>> = self.st.borrow().tile_extra_cached_view.clone();
        for build in extra {
            let visible = !build.in_fog_to(pteam);

            if visible || build.was_visible() {
                if visible {
                    build.set_visible_flags(build.visible_flags() | (1i64 << pteam.id));
                    if !build.was_visible() {
                        build.set_was_visible(true);
                        self.update_shadow(build.as_ref());
                        Vars::renderer().minimap.update_tile(&build.tile());
                        self.recache_building(build.block().building_cache_layer.get(), &build.tile());
                    }
                }

                if build.damaged() {
                    Draw::z(Layer::blockCracks);
                    build.draw_cracks();
                }
            }
        }

        let renderer = Vars::renderer();
        if renderer.draw_status.get() && crate::graphics::lod::STATE.get().l2 {
            let consumers: Vec<Rc<dyn Buildingc>> = self.st.borrow().tile_with_consumer_view.clone();
            for build in consumers {
                if build.was_visible() {
                    // always guaranteed to be player team
                    build.draw_status();
                }
            }
        }

        if renderer.lights.enabled() {
            // draw lights
            let lightview: Vec<Rc<Tile>> = self.st.borrow().lightview.clone();
            for tile in lightview {
                if let Some(entity) = tile.build() {
                    entity.draw_light();
                } else if tile.block().emit_light.get() {
                    tile.block().draw_environment_light(&tile);
                }

                if !tile.block().obstructs_light.get() {
                    let floor = tile.floor();
                    let overlay = tile.overlay();

                    if !floor.obstructs_light.get() && overlay.emit_light.get() {
                        overlay.draw_environment_light(&tile);
                    }

                    if floor.force_draw_light.get() || (!overlay.obstructs_light.get() && floor.emit_light.get()) {
                        floor.draw_environment_light(&tile);
                    }
                }
            }
        }

        if DRAW_QUADTREE_DEBUG {
            Draw::z(Layer::overlayUI);
            Lines::stroke_color(1.0, &Color::green);

            let mut bounds = Rect::default();
            Core::camera().bounds(&mut bounds);
            for tile in intersect_tiles(&self.st.borrow().block_tree, &bounds) {
                let mut hitbox = Rect::default();
                tile.get_hitbox(&mut hitbox);
                Lines::rect_r(&hitbox);
            }

            Draw::reset();
        }
    }

    /// `drawTree(QuadTree<Tile> tree)`: debug method for drawing block bounds
    #[allow(dead_code)]
    fn draw_tree(tree: &TileTree) {
        Draw::color_c(&Color::blue);
        Lines::rect_r(&tree.bounds);

        Draw::color_c(&Color::green);
        for tile in tree.objects.iter() {
            let block = tile.block();
            let mut r1 = Rect::default();
            r1.set_centered_wh(tile.worldx() + block.offset.get(), tile.worldy() + block.offset.get(), block.clip_size.get(), block.clip_size.get());
            Lines::rect_r(&r1);
        }

        if !tree.leaf {
            for child in [&tree.bot_left, &tree.bot_right, &tree.top_left, &tree.top_right].into_iter().flatten() {
                Self::draw_tree(child);
            }
        }
        Draw::reset();
    }

    /// `updateShadow(Building build)`
    pub fn update_shadow(&self, build: &dyn Buildingc) {
        let Some(tile) = build.tile_opt() else { return };
        let block = build.block();
        let size = block.size.get();
        let of = block.size_offset.get();
        let (tx, ty) = (tile.xi(), tile.yi());

        let world = Vars::world();
        for x in 0..size {
            for y in 0..size {
                if let Some(t) = world.tile(x + tx + of, y + ty + of) {
                    self.st.borrow_mut().shadow_events.push(t);
                }
            }
        }
    }

    /// `updateShadowTile(Tile tile)`
    pub fn update_shadow_tile(&self, tile: &Rc<Tile>) {
        self.st.borrow_mut().shadow_events.push(tile.clone());
    }
}

impl Default for BlockRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn unused(_: &Blocks) {}
