// port of: Mindustry-160.8/core/src/mindustry/editor/MapEditor.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::math::geom::geometry::d8;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::string_map::StringMap;

use crate::content::blocks::Blocks;
use crate::editor::draw_operation::DrawOperation;
use crate::editor::editor_renderer::EditorRenderer;
use crate::editor::editor_tile::EditorTile;
use crate::editor::operation_stack::OperationStack;
use crate::entities::units::build_plan::BuildPlan;
use crate::game::team::Team;
use crate::gen_::{Buildingc, TileOp, TileOpData};
use crate::io::map_io::MapIO;
use crate::maps::map::Map;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;
use crate::world::world_context::WorldContext;

/// `MapEditor`
pub struct MapEditor {
    pub tags: RefCell<StringMap>,
    pub renderer: EditorRenderer,

    stack: OperationStack,
    current_op: RefCell<Option<Rc<DrawOperation>>>,
    loading: Cell<bool>,

    pub brush_size: Cell<f32>,
    pub rotation: Cell<i32>,
    pub draw_block: Cell<&'static dyn BlockT>,
    pub draw_team: Cell<&'static Team>,
    pub show_terrain: Cell<bool>,
    pub show_floor: Cell<bool>,
    pub show_buildings: Cell<bool>,
}

impl MapEditor {
    pub const brushSizes: [f32; 9] = [1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 9.0, 15.0, 20.0];

    /// `MapEditor()`
    pub fn new() -> MapEditor {
        MapEditor {
            tags: RefCell::new(StringMap::new()),
            renderer: EditorRenderer::new(),
            stack: OperationStack::new(),
            current_op: RefCell::new(None),
            loading: Cell::new(false),
            brush_size: Cell::new(1.0),
            rotation: Cell::new(0),
            draw_block: Cell::new(Blocks::stone()),
            draw_team: Cell::new(Team::sharded()),
            show_terrain: Cell::new(true),
            show_floor: Cell::new(true),
            show_buildings: Cell::new(true),
        }
    }

    /// `isLoading()`
    pub fn is_loading(&self) -> bool {
        self.loading.get()
    }

    /// `beginEdit(int width, int height)`
    pub fn begin_edit(&self, width: i32, height: i32) {
        self.reset();

        self.loading.set(true);
        self.create_tiles(width, height);
        self.renderer.resize(width, height);
        self.loading.set(false);
    }

    /// `beginEdit(Map map)`
    pub fn begin_edit_map(&self, map: &Rc<Map>) {
        self.reset();

        self.loading.set(true);
        self.tags.borrow_mut().put_all(&map.tags.borrow().map);
        // (steam workshop maps: `map.file.parent().parent().name().equals("1127400") && steam`: Steam is not a target)
        let map2 = map.clone();
        self.load(|| {
            if let Err(e) = MapIO::load_map_context(&map2, Rc::new(Context)) {
                panic!("{e:?}");
            }
        });
        if !Vars::headless() {
            self.renderer.resize(self.width(), self.height());
        }
        self.loading.set(false);
    }

    /// `beginEdit(Pixmap pixmap)`
    pub fn begin_edit_pixmap(&self, pixmap: &Pixmap) {
        self.reset();

        self.create_tiles(pixmap.width, pixmap.height);
        self.load(|| MapIO::read_image(pixmap, &self.tiles()));
        if !Vars::headless() {
            self.renderer.resize(self.width(), self.height());
        }
    }

    /// `updateRenderer()`
    pub fn update_renderer(&self) {
        let tiles = Vars::world().tiles();
        let mut builds: Vec<Rc<dyn Buildingc>> = Vec::new();

        for i in 0..tiles.width * tiles.height {
            let tile = tiles.geti(i).expect("tile");
            let build = tile.build();
            if let Some(b) = &build {
                if tile.is_center() {
                    builds.push(b.clone());
                }
            }

            let new_tile = EditorTile::new(tile.xi(), tile.yi(), tile.floor_id() as i32, tile.overlay_id() as i32, if build.is_none() { tile.block_id() as i32 } else { 0 });
            new_tile.floor_data.set(tile.floor_data.get());
            new_tile.extra_data.set(tile.extra_data.get());
            tiles.seti(i, new_tile);
        }

        for build in builds {
            let b = build.clone();
            tiles.get(build.tile_x(), build.tile_y()).expect("tile").set_block_prov(build.block(), build.team(), build.rotation(), &move || b.clone());
        }

        self.renderer.resize(self.width(), self.height());
    }

    /// `load(Runnable r)`
    pub fn load(&self, r: impl FnOnce()) {
        self.loading.set(true);
        r();
        self.loading.set(false);
    }

    /// Creates a 2-D array of EditorTiles with stone as the floor block.
    /// `createTiles(int width, int height)`
    fn create_tiles(&self, width: i32, height: i32) {
        let tiles = Vars::world().resize(width, height);

        for x in 0..width {
            for y in 0..height {
                tiles.set(x, y, EditorTile::new(x, y, Blocks::stone().id.get() as i32, 0, 0));
            }
        }
    }

    /// `createMap(Fi file)`
    pub fn create_map(&self, file: Fi) -> Rc<Map> {
        Map::new(file, self.width(), self.height(), self.tags.borrow().clone(), true)
    }

    /// `reset()`
    fn reset(&self) {
        self.clear_op();
        self.brush_size.set(1.0);
        self.draw_block.set(Blocks::stone());
        *self.tags.borrow_mut() = StringMap::new();
    }

    /// `tiles()`
    pub fn tiles(&self) -> Rc<Tiles> {
        Vars::world().tiles()
    }

    /// `tile(int x, int y)`
    pub fn tile(&self, x: i32, y: i32) -> Rc<Tile> {
        Vars::world().raw_tile(x, y)
    }

    /// `width()`
    pub fn width(&self) -> i32 {
        Vars::world().width()
    }

    /// `height()`
    pub fn height(&self) -> i32 {
        Vars::world().height()
    }

    /// `drawBlocksReplace(int x, int y)`
    pub fn draw_blocks_replace(&self, x: i32, y: i32) {
        let draw_block = self.draw_block.get();
        self.draw_blocks_tester(x, y, &|tile: &Rc<Tile>| !crate::ctype::content::same(tile.block(), Blocks::air()) || draw_block.is_floor());
    }

    /// `drawBlocks(int x, int y)`
    pub fn draw_blocks(&self, x: i32, y: i32) {
        self.draw_blocks_full(x, y, false, false, &|_| true);
    }

    /// `drawBlocks(int x, int y, Boolf<Tile> tester)`
    pub fn draw_blocks_tester(&self, x: i32, y: i32, tester: &dyn Fn(&Rc<Tile>) -> bool) {
        self.draw_blocks_full(x, y, false, false, tester);
    }

    /// `drawBlocks(int x, int y, boolean square, boolean forceOverlay, Boolf<Tile> tester)`
    pub fn draw_blocks_full(&self, x: i32, y: i32, square: bool, force_overlay: bool, tester: &dyn Fn(&Rc<Tile>) -> bool) {
        let draw_block = self.draw_block.get();
        let draw_team = self.draw_team.get();
        if draw_block.is_multiblock() {
            let x = Mathf::clamp_int(x, (draw_block.size.get() - 1) / 2, self.width() - draw_block.size.get() / 2 - 1);
            let y = Mathf::clamp_int(y, (draw_block.size.get() - 1) / 2, self.height() - draw_block.size.get() / 2 - 1);
            if !self.has_overlap(x, y) {
                self.tile(x, y).set_block_rot(draw_block, draw_team, self.rotation.get());
                self.add_tile_op(TileOp::get(x, y, DrawOperation::opTeam as i32, draw_team.id as i8 as i32));
            }
        } else {
            let is_floor = draw_block.is_floor() && !crate::ctype::content::same(draw_block, Blocks::air());

            let drawer = |tile: &Rc<Tile>| {
                if !tester(tile) {
                    return;
                }
                let mut changed = false;

                let mut did_data_op = false;
                let (mut old_data1, mut old_data2) = (0, 0);

                if draw_block.save_data.get() || tile.should_save_data() {
                    self.add_tile_op(TileOp::get(tile.xi(), tile.yi(), DrawOperation::opData as i32, TileOpData::get(tile.data.get(), tile.floor_data.get(), tile.overlay_data.get())));
                    self.add_tile_op(TileOp::get(tile.xi(), tile.yi(), DrawOperation::opDataExtra as i32, tile.extra_data.get()));
                    old_data1 = TileOpData::get(tile.data.get(), tile.floor_data.get(), tile.overlay_data.get());
                    old_data2 = tile.extra_data.get();
                    did_data_op = true;
                }

                let pre_data_ops = self.ops();

                if is_floor {
                    let df = Floor::of_block(draw_block);
                    if force_overlay {
                        tile.set_overlay(draw_block);
                        changed = true;
                    } else if !(df.wall_ore.get() && !tile.block().solid.get()) {
                        tile.set_floor(draw_block);
                        let overlay_is_overlay_floor = (tile.overlay.get() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::overlay_floor::OverlayFloor>().is_some();
                        if !overlay_is_overlay_floor && !df.supports_overlay.get() {
                            tile.set_overlay(Blocks::air());
                        }
                        changed = true;
                    }
                } else if !(tile.block().is_multiblock() && !draw_block.is_multiblock()) {
                    if draw_block.rotate.get() && tile.build().is_some_and(|b| b.rotation() != self.rotation.get()) {
                        self.add_tile_op(TileOp::get(tile.xi(), tile.yi(), DrawOperation::opRotation as i32, self.rotation.get() as i8 as i32));
                    }

                    tile.set_block_rot(draw_block, draw_team, self.rotation.get());
                    changed = !draw_block.synthetic();

                    if draw_block.synthetic() {
                        self.add_tile_op(TileOp::get(tile.xi(), tile.yi(), DrawOperation::opTeam as i32, draw_team.id as i8 as i32));
                    }
                }

                if changed && draw_block.save_config.get() {
                    let cfg = draw_block.last_config.borrow().clone();
                    draw_block.place_ended(tile, None, self.rotation.get(), cfg.as_ref());
                    self.renderer.update_static(tile.xi(), tile.yi());
                }

                // data and block did not change, undo the data ops
                if did_data_op && self.ops() == pre_data_ops && old_data1 == TileOpData::get(tile.data.get(), tile.floor_data.get(), tile.overlay_data.get()) && old_data2 == tile.extra_data.get() {
                    self.remove_last_ops(2);
                }
            };

            if square {
                self.draw_square(x, y, &drawer);
            } else {
                self.draw_circle(x, y, &drawer);
            }
        }
    }

    /// `hasOverlap(int x, int y)`
    pub fn has_overlap(&self, x: i32, y: i32) -> bool {
        let draw_block = self.draw_block.get();
        let tile = Vars::world().tile(x, y);
        // allow direct replacement of blocks of the same size
        if let Some(tile) = &tile {
            if tile.is_center() && !crate::ctype::content::same(tile.block(), draw_block) && tile.block().size.get() == draw_block.size.get() && tile.xi() == x && tile.yi() == y {
                return false;
            }
        }

        // else, check for overlap
        let offsetx = -(draw_block.size.get() - 1) / 2;
        let offsety = -(draw_block.size.get() - 1) / 2;
        for dx in 0..draw_block.size.get() {
            for dy in 0..draw_block.size.get() {
                let worldx = dx + offsetx + x;
                let worldy = dy + offsety + y;
                if let Some(other) = Vars::world().tile(worldx, worldy) {
                    if other.block().is_multiblock() {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// `addCliffs()`
    pub fn add_cliffs(&self) {
        let world = Vars::world();
        for tile in world.tiles().iter() {
            if !tile.block().is_static() || crate::ctype::content::same(tile.block(), Blocks::cliff()) {
                continue;
            }

            let mut rotation = 0;
            for i in 0..8 {
                let other = world.tiles().get(tile.xi() + d8[i].x, tile.yi() + d8[i].y);
                if other.is_some_and(|o| !o.block().is_static()) {
                    rotation |= 1 << i;
                }
            }

            if rotation != 0 {
                tile.set_block(Blocks::cliff());
            }

            tile.data.set(rotation as i8);
        }

        for tile in world.tiles().iter() {
            if !crate::ctype::content::same(tile.block(), Blocks::cliff()) && tile.block().is_static() {
                tile.set_block(Blocks::air());
            }
        }
        self.flush_op();
    }

    /// `drawCircle(int x, int y, Cons<Tile> drawer)`
    pub fn draw_circle(&self, x: i32, y: i32, drawer: &dyn Fn(&Rc<Tile>)) {
        let brush = self.brush_size.get();
        let clamped = brush as i32;
        for rx in -clamped..=clamped {
            for ry in -clamped..=clamped {
                if Mathf::within_origin(rx as f32, ry as f32, brush - 0.5 + 0.0001) {
                    let (wx, wy) = (x + rx, y + ry);

                    if wx < 0 || wy < 0 || wx >= self.width() || wy >= self.height() {
                        continue;
                    }

                    drawer(&self.tile(wx, wy));
                }
            }
        }
    }

    /// `drawSquare(int x, int y, Cons<Tile> drawer)`
    pub fn draw_square(&self, x: i32, y: i32, drawer: &dyn Fn(&Rc<Tile>)) {
        let clamped = self.brush_size.get() as i32;
        for rx in -clamped..=clamped {
            for ry in -clamped..=clamped {
                let (wx, wy) = (x + rx, y + ry);

                if wx < 0 || wy < 0 || wx >= self.width() || wy >= self.height() {
                    continue;
                }

                drawer(&self.tile(wx, wy));
            }
        }
    }

    /// `resize(int width, int height, int shiftX, int shiftY)`
    pub fn resize(&self, width: i32, height: i32, shift_x: i32, shift_y: i32) {
        self.clear_op();

        let world = Vars::world();
        let previous = world.tiles();
        let offset_x = (self.width() - width) / 2 - shift_x;
        let offset_y = (self.height() - height) / 2 - shift_y;
        self.loading.set(true);

        world.clear_buildings();

        let tiles = Rc::new(Tiles::new(width, height));
        *world.tiles.borrow_mut() = tiles.clone();

        let ts = Vars::tilesize as f32;
        for x in 0..width {
            for y in 0..height {
                let (px, py) = (offset_x + x, offset_y + y);
                if previous.in_(px, py) {
                    tiles.set(x, y, previous.getn(px, py));
                    let tile = tiles.getn(x, y);

                    let mut config = None;

                    // fetch the old config first, configs can be relative to block position (tileX/tileY) before those are reassigned
                    if let Some(b) = tile.build() {
                        if tile.is_center() {
                            config = b.config();
                        }
                    }

                    tile.x.set(x as i16);
                    tile.y.set(y as i16);

                    if let Some(b) = tile.build() {
                        if tile.is_center() {
                            b.set_x(x as f32 * ts + tile.block().offset.get());
                            b.set_y(y as f32 * ts + tile.block().offset.get());

                            // shift links to account for map resize
                            if config.is_some() {
                                let ignore = b.block().ignore_resize_config.get();
                                // (Java compares identities: a config whose points were visited is a new object)
                                let mut visited = false;
                                let out = BuildPlan::point_config_of(Some(tile.block()), config.clone(), &mut |p| {
                                    visited = true;
                                    if !ignore {
                                        p.sub_xy(offset_x, offset_y);
                                    }
                                });
                                if visited {
                                    let state = Vars::state();
                                    let prev = state.rules.editor;
                                    state.rules.editor = true;
                                    b.configure_any(out);
                                    Vars::state().rules.editor = prev;
                                }
                            }
                        }
                    }
                } else {
                    tiles.set(x, y, EditorTile::new(x, y, Blocks::stone().id.get() as i32, 0, 0));
                }
            }
        }

        self.renderer.resize(width, height);
        self.loading.set(false);
    }

    /// `clearOp()`
    pub fn clear_op(&self) {
        self.stack.clear();
    }

    /// `undo()`
    pub fn undo(&self) {
        if self.stack.can_undo() {
            self.stack.undo();
        }
    }

    /// `redo()`
    pub fn redo(&self) {
        if self.stack.can_redo() {
            self.stack.redo();
        }
    }

    /// `canUndo()`
    pub fn can_undo(&self) -> bool {
        self.stack.can_undo()
    }

    /// `canRedo()`
    pub fn can_redo(&self) -> bool {
        self.stack.can_redo()
    }

    /// `flushOp()`
    pub fn flush_op(&self) {
        let op = self.current_op.borrow_mut().take();
        match op {
            Some(op) if !op.is_empty() => self.stack.add(op),
            other => *self.current_op.borrow_mut() = other,
        }
    }

    /// `addTileOp(long data)`
    pub fn add_tile_op(&self, data: i64) {
        if self.loading.get() {
            return;
        }

        self.current_op.borrow_mut().get_or_insert_with(|| Rc::new(DrawOperation::new())).add_operation(data);

        self.renderer.update_static(TileOp::x(data), TileOp::y(data));
    }

    /// `ops()`
    pub fn ops(&self) -> i32 {
        self.current_op.borrow().as_ref().map_or(0, |o| o.size())
    }

    /// `removeLastOps(int amount)`
    pub fn remove_last_ops(&self, amount: i32) {
        if self.loading.get() {
            return;
        }
        if let Some(op) = self.current_op.borrow().as_ref() {
            op.remove(amount);
        }
    }
}

impl Default for MapEditor {
    fn default() -> Self {
        Self::new()
    }
}

/// `MapEditor.Context`
struct Context;

impl WorldContext for Context {
    fn tile(&self, index: i32) -> Rc<Tile> {
        Vars::world().tiles().geti(index).expect("tile")
    }

    fn resize(&self, width: i32, height: i32) {
        Vars::world().resize(width, height);
    }

    fn create(&self, x: i32, y: i32, floor_id: i32, overlay_id: i32, wall_id: i32) -> Rc<Tile> {
        let tile = EditorTile::new(x, y, floor_id, overlay_id, wall_id);
        Vars::editor().tiles().set(x, y, tile.clone());
        tile
    }

    fn is_generating(&self) -> bool {
        Vars::world().is_generating()
    }

    fn begin(&self) {
        Vars::world().begin_map_load();
    }

    fn end(&self) {
        Vars::world().end_map_load();
    }
}
