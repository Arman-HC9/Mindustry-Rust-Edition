// port of: Mindustry-160.8/core/src/mindustry/world/Tile.java

// PORT-INCOMPLETE: renderer calls of recache/recacheWall/setFloor (renderer.blocks, renderer.minimap: no-ops on a
// headless server), pathfinder.updateTile, the network setters (removeNet, setNet*, setFloorNet, setOverlayNet: Call),
// interactable (state.teams), getFloorColor (Floor.getColor), display (UI), reflowPower/setTeams power part
// (PowerGraph), setTeam/setTeams (Building.changeTeam, power graphs), the indexer call of buildHealthUpdate, EditorTile overrides (isEditorTile is not virtual yet).

//! Port notes: tiles are shared `Rc<Tile>` (see `Tiles`); methods that hand the tile to others (a building's `init`,
//! events) take `self: &Rc<Tile>`. Fields are `Cell`s: tiles are mutated through shared references. The events
//! reused by Java (`tileChange`...) are new values here (listeners must not keep them, as documented in Java).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::geometry::{d4, d8, Geometry};
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::quad_tree::QuadTreeObject;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::seq::Seq;
use arc_core::events::Events;

use crate::content::blocks::Blocks;
use crate::ctype::content::{same, ContentExt};
use crate::game::event_type::{TileChangeEvent, TileFloorChangeEvent, TileOverlayChangeEvent, TilePreChangeEvent};
use crate::game::team::Team;
use crate::gen_::{Buildingc, PackedTileData};
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::edges::Edges;

/// `PackedTileDataStruct`: read by the struct generator (`gen_::PackedTileData`).
#[cfg(any())]
#[struct_]
struct PackedTileDataStruct {
    extra_data: i32,
    data: i8,
    floor_data: i8,
    overlay_data: i8,
}

/// `Tile`
pub struct Tile {
    /// Extra data for specific blocks. Only saved if Block#saveData is true.
    /// It is generally recommended that blocks only access data in their own category unless necessary - for example,
    /// a floor should not read/write overlay data. However, one byte may sometimes not be enough to hold enough data,
    /// in which case "overlapping" data storage is necessary.
    pub data: Cell<i8>,
    pub floor_data: Cell<i8>,
    pub overlay_data: Cell<i8>,
    /// Even more data for blocks. Use with caution; any floor/block can access this value.
    pub extra_data: Cell<i32>,
    /// Tile entity, usually null.
    pub build: RefCell<Option<Rc<dyn Buildingc>>>,
    pub x: Cell<i16>,
    pub y: Cell<i16>,
    /// (protected in Java: subclasses and reflection)
    pub block: Cell<&'static dyn BlockT>,
    pub floor: Cell<&'static dyn BlockT>,
    pub overlay: Cell<&'static dyn BlockT>,
    pub changing: Cell<bool>,
    /// true for a `CachedTile` (a tile that does not trigger change events and whose entity types are cached).
    pub cached: bool,
    /// true for an `EditorTile` (`editor/EditorTile`: the overrides are in `crate::editor::editor_tile`).
    pub editor: bool,
    /// the override of `setBlock(Block)` of an anonymous `CachedTile` subclass (`MapIO.generatePreview`).
    pub cached_set_block: RefCell<Option<Rc<dyn Fn(&Rc<Tile>, &'static dyn BlockT)>>>,
}

fn same_block(a: &dyn BlockT, b: &dyn BlockT) -> bool {
    same(a, b)
}

/// `relativeTo` of two positions, shared by the overloads.
fn relative_to_xy(x: i32, y: i32, cx: i32, cy: i32) -> i8 {
    if x == cx && y == cy - 1 {
        return 1;
    }
    if x == cx && y == cy + 1 {
        return 3;
    }
    if x == cx - 1 && y == cy {
        return 0;
    }
    if x == cx + 1 && y == cy {
        return 2;
    }
    -1
}

impl Tile {
    /// `Tile(int x, int y)`
    pub fn new(x: i32, y: i32) -> Rc<Tile> {
        let air = Blocks::air();
        Rc::new(Tile {
            data: Cell::new(0),
            floor_data: Cell::new(0),
            overlay_data: Cell::new(0),
            extra_data: Cell::new(0),
            build: RefCell::new(None),
            x: Cell::new(x as i16),
            y: Cell::new(y as i16),
            block: Cell::new(air),
            floor: Cell::new(Floor::of_block(air)),
            overlay: Cell::new(Floor::of_block(air)),
            changing: Cell::new(false),
            cached: false,
            editor: false,
            cached_set_block: RefCell::new(None),
        })
    }

    /// `Tile(int x, int y, Block floor, Block overlay, Block wall)`
    pub fn new_blocks(x: i32, y: i32, floor: &'static dyn BlockT, overlay: &'static dyn BlockT, wall: &'static dyn BlockT) -> Rc<Tile> {
        Self::new_blocks_kind(x, y, floor, overlay, wall, false)
    }

    /// `EditorTile(int x, int y, int floor, int overlay, int wall)`
    pub fn new_editor(x: i32, y: i32, floor: i32, overlay: i32, wall: i32) -> Rc<Tile> {
        let c = Vars::content();
        Self::new_blocks_kind(x, y, c.block(floor), c.block(overlay), c.block(wall), true)
    }

    fn new_blocks_kind(x: i32, y: i32, floor: &'static dyn BlockT, overlay: &'static dyn BlockT, wall: &'static dyn BlockT, editor: bool) -> Rc<Tile> {
        let t = Rc::new(Tile {
            data: Cell::new(0),
            floor_data: Cell::new(0),
            overlay_data: Cell::new(0),
            extra_data: Cell::new(0),
            build: RefCell::new(None),
            x: Cell::new(x as i16),
            y: Cell::new(y as i16),
            block: Cell::new(wall),
            floor: Cell::new(Floor::of_block(floor)),
            overlay: Cell::new(Floor::of_block(overlay)),
            changing: Cell::new(false),
            cached: false,
            editor,
            cached_set_block: RefCell::new(None),
        });
        // update entity and create it if needed
        t.change_build(Team::derelict(), &|| wall.new_building(), 0);
        t.changed();
        t
    }

    /// `Tile(int x, int y, int floor, int overlay, int wall)`
    pub fn new_ids(x: i32, y: i32, floor: i32, overlay: i32, wall: i32) -> Rc<Tile> {
        let c = Vars::content();
        Self::new_blocks(x, y, c.block(floor), c.block(overlay), c.block(wall))
    }

    pub fn xi(&self) -> i32 {
        self.x.get() as i32
    }

    pub fn yi(&self) -> i32 {
        self.y.get() as i32
    }

    /// The tile entity (a clone of the shared handle).
    pub fn build(&self) -> Option<Rc<dyn Buildingc>> {
        self.build.borrow().clone()
    }

    /// `build = value`
    pub fn set_build(&self, value: Option<Rc<dyn Buildingc>>) {
        *self.build.borrow_mut() = value;
    }

    /// Returns this tile's position as a packed point.
    pub fn pos(&self) -> i32 {
        Point2::pack(self.xi(), self.yi())
    }

    /// this tile's position, packed to the world width - for use in width*height arrays.
    pub fn array(&self) -> i32 {
        self.xi() + self.yi() * Vars::world().tiles().width
    }

    /// `relativeTo(Tile tile)`
    pub fn relative_to_tile(&self, tile: &Tile) -> i8 {
        self.relative_to(tile.xi(), tile.yi())
    }

    /// Return relative rotation to a coordinate. Returns -1 if the coordinate is not near this tile.
    /// `relativeTo(int cx, int cy)`
    pub fn relative_to(&self, cx: i32, cy: i32) -> i8 {
        relative_to_xy(self.xi(), self.yi(), cx, cy)
    }

    /// `static relativeTo(int x, int y, int cx, int cy)`
    pub fn relative_to_static(x: i32, y: i32, cx: i32, cy: i32) -> i8 {
        relative_to_xy(x, y, cx, cy)
    }

    /// `static relativeTo(float x, float y, float cx, float cy)`
    pub fn relative_to_float(x: f32, y: f32, cx: f32, cy: f32) -> i32 {
        if (x - cx).abs() > (y - cy).abs() {
            if x <= cx - 1.0 {
                return 0;
            }
            if x >= cx + 1.0 {
                return 2;
            }
        } else {
            if y <= cy - 1.0 {
                return 1;
            }
            if y >= cy + 1.0 {
                return 3;
            }
        }
        -1
    }

    /// `absoluteRelativeTo(int cx, int cy)`
    pub fn absolute_relative_to(&self, cx: i32, cy: i32) -> i8 {
        let (x, y) = (self.xi(), self.yi());
        // very straightforward for odd sizes
        if self.block().size.get() % 2 == 1 {
            if (x - cx).abs() > (y - cy).abs() {
                if x <= cx - 1 {
                    return 0;
                }
                if x >= cx + 1 {
                    return 2;
                }
            } else {
                if y <= cy - 1 {
                    return 1;
                }
                if y >= cy + 1 {
                    return 3;
                }
            }
        } else {
            // need offsets here
            let (xf, yf, cxf, cyf) = (x as f32, y as f32, cx as f32, cy as f32);
            if (xf - cxf + 0.5).abs() > (yf - cyf + 0.5).abs() {
                if xf + 0.5 <= cxf - 1.0 {
                    return 0;
                }
                if xf + 0.5 >= cxf + 1.0 {
                    return 2;
                }
            } else {
                if yf + 0.5 <= cyf - 1.0 {
                    return 1;
                }
                if yf + 0.5 >= cyf + 1.0 {
                    return 3;
                }
            }
        }
        -1
    }

    /// Returns the flammability of the tile. Used for fire calculations.
    /// Takes flammability of floor liquid into account.
    pub fn get_flammability(&self) -> f32 {
        let block = self.block();
        if same_block(block, Blocks::air()) {
            if let Some(l) = self.floor().liquid_drop.get() {
                return l.flammability.get();
            }
            0.0
        } else if let Some(build) = self.build() {
            let mut result = 0.0;

            if block.has_items.get() && build.items().as_ref().unwrap().total() > 0 {
                let cap = block.item_capacity.get();
                result += build.items().as_ref().unwrap().sum(|item, amount| item.flammability.get() * amount as f32)
                    / cap.max(1) as f32
                    * Mathf::clamp(cap as f32 / 2.4, 1.0, 3.0);
            }

            if block.has_liquids.get() {
                let cap = block.liquid_capacity.get();
                result += build.liquids().as_ref().unwrap().sum(|liquid, amount| liquid.flammability.get() * amount / 1.6)
                    / arc_core::math::mathf::java_fmax(cap, 1.0)
                    * Mathf::clamp(cap / 30.0, 1.0, 2.0);
            }

            result
        } else {
            0.0
        }
    }

    /// `inMapArea()`
    pub fn in_map_area(&self) -> bool {
        Vars::world().is_in_map_area(self.xi(), self.yi())
    }

    /// `worldx()`
    pub fn worldx(&self) -> f32 {
        (self.xi() * Vars::tilesize) as f32
    }

    /// `worldy()`
    pub fn worldy(&self) -> f32 {
        (self.yi() * Vars::tilesize) as f32
    }

    /// `drawx()`: misleading and buggy for non-center tiles
    pub fn drawx(&self) -> f32 {
        self.block().offset.get() + self.worldx()
    }

    /// `drawy()`
    pub fn drawy(&self) -> f32 {
        self.block().offset.get() + self.worldy()
    }

    /// `isDarkened()`
    pub fn is_darkened(self: &Rc<Self>) -> bool {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::is_darkened(self);
        }
        self.block().is_darkened(self)
    }

    /// `floor()`
    pub fn floor(&self) -> &'static Floor {
        Floor::of_block(self.floor.get())
    }

    /// `block()`
    pub fn block(&self) -> &'static dyn BlockT {
        self.block.get()
    }

    /// `overlay()`
    pub fn overlay(&self) -> &'static Floor {
        Floor::of_block(self.overlay.get())
    }

    /// Internal method for data patches - do not use!!
    pub fn update_block_reference(&self, block: &'static dyn BlockT) {
        self.block.set(block);
    }

    /// `team()`
    pub fn team(&self) -> &'static Team {
        match self.build() {
            None => Team::derelict(),
            Some(b) => b.team(),
        }
    }

    /// Do not call unless you know what you are doing! This does not update the indexer!
    pub fn set_team(self: &Rc<Self>, team: &'static Team) {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::set_team(self, team);
        }
        self.set_team_base(team);
    }

    /// `Tile.setTeam` (the `super` call of `EditorTile.setTeam`)
    pub fn set_team_base(&self, team: &'static Team) {
        if let Some(b) = self.build() {
            b.set_team(team);
        }
    }

    /// `isCenter()`
    pub fn is_center(&self) -> bool {
        match self.build() {
            None => true,
            Some(b) => std::ptr::eq(Rc::as_ptr(&b.tile()), self),
        }
    }

    /// `centerX()`
    pub fn center_x(&self) -> i32 {
        match self.build() {
            None => self.xi(),
            Some(b) => b.tile().xi(),
        }
    }

    /// `centerY()`
    pub fn center_y(&self) -> i32 {
        match self.build() {
            None => self.yi(),
            Some(b) => b.tile().yi(),
        }
    }

    /// `interactable(Team team)`
    pub fn interactable(&self, team: &'static Team) -> bool {
        Vars::state().teams.can_interact(team, self.team())
    }

    /// `getTeamID()`
    pub fn get_team_id(&self) -> i32 {
        self.team().id
    }

    /// set()-s this tile, except it's synced across the network
    /// `setNet(Block block)`
    pub fn set_net_block(self: &Rc<Self>, block: &'static dyn BlockT) {
        crate::gen_::call::Call::set_tile(Some(self.clone()), Some(block), Some(Team::derelict()), 0);
    }

    /// set()-s this tile, except it's synced across the network
    /// `setNet(Block block, Team team, int rotation)`
    pub fn set_net(self: &Rc<Self>, block: &'static dyn BlockT, team: &'static Team, rotation: i32) {
        crate::gen_::call::Call::set_tile(Some(self.clone()), Some(block), Some(team), rotation);
    }

    /// set()-s this tile, except it's synced across the network
    /// `setFloorNet(Block floor, Block overlay)`
    pub fn set_floor_net_overlay(self: &Rc<Self>, floor: &'static dyn BlockT, overlay: &'static dyn BlockT) {
        crate::gen_::call::Call::set_floor_static(Some(self.clone()), Some(floor), Some(overlay));
    }

    /// set()-s this tile, except it's synced across the network
    /// `setFloorNet(Block floor)`
    pub fn set_floor_net(self: &Rc<Self>, floor: &'static dyn BlockT) {
        self.set_floor_net_overlay(floor, crate::content::blocks::Blocks::air());
    }

    /// set()-s this tile, except it's synced across the network
    /// `setOverlayNet(Block overlay)`
    pub fn set_overlay_net(self: &Rc<Self>, overlay: &'static dyn BlockT) {
        crate::gen_::call::Call::set_overlay_static(Some(self.clone()), Some(overlay));
    }

    /// `setBlock(Block type, Team team, int rotation)`
    pub fn set_block_rot(self: &Rc<Self>, type_: &'static dyn BlockT, team: &'static Team, rotation: i32) {
        self.set_block_prov(type_, team, rotation, &|| type_.new_building());
    }

    /// `setBlock(Block type, Team team, int rotation, Prov<Building> entityprov)`
    pub fn set_block_prov(self: &Rc<Self>, type_: &'static dyn BlockT, team: &'static Team, rotation: i32, entityprov: &dyn Fn() -> Rc<dyn Buildingc>) {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::set_block(self, type_, team, rotation, entityprov);
        }
        self.set_block_prov_base(type_, team, rotation, entityprov);
    }

    /// `Tile.setBlock(Block, Team, int, Prov)` (the `super` call of `EditorTile.setBlock`)
    pub fn set_block_prov_base(self: &Rc<Self>, type_: &'static dyn BlockT, team: &'static Team, rotation: i32, entityprov: &dyn Fn() -> Rc<dyn Buildingc>) {
        let mut team = team;
        self.changing.set(true);

        if type_.is_static() || self.block().is_static() {
            self.recache();
            self.recache_wall();
        }

        if let Some(t) = type_.force_team.get() {
            team = t;
        }

        self.pre_changed();

        self.block.set(type_);
        self.change_build(team, entityprov, Mathf::mod_int(rotation, 4) as i8 as i32);

        if let Some(b) = self.build() {
            b.set_team(team);
        }

        // set up multiblock
        if self.block().is_multiblock() {
            let offset = -(self.block().size.get() - 1) / 2;
            let entity = self.build();
            let block = self.block();

            // two passes: first one clears, second one sets
            for pass in 0..2 {
                for dx in 0..block.size.get() {
                    for dy in 0..block.size.get() {
                        let worldx = dx + offset + self.xi();
                        let worldy = dy + offset + self.yi();
                        if !(worldx == self.xi() && worldy == self.yi()) {
                            if let Some(other) = Vars::world().tile(worldx, worldy) {
                                if pass == 0 {
                                    // first pass: delete existing blocks - this should automatically trigger removal if
                                    // overlap exists
                                    other.set_block(Blocks::air());
                                } else {
                                    // second pass: assign changed data
                                    // assign entity and type to blocks, so they act as proxies for this one
                                    other.set_build(entity.clone());
                                    other.block.set(block);
                                }
                            }
                        }
                    }
                }
            }

            self.set_build(entity);
            self.block.set(block);
        }

        self.changed();
        self.changing.set(false);

        self.block().block_changed(self);
    }

    /// `setBlock(Block type, Team team)`
    pub fn set_block_team(self: &Rc<Self>, type_: &'static dyn BlockT, team: &'static Team) {
        self.set_block_rot(type_, team, 0);
    }

    /// `setBlock(Block type)`
    pub fn set_block(self: &Rc<Self>, type_: &'static dyn BlockT) {
        if self.cached {
            let hook = self.cached_set_block.borrow().clone();
            if let Some(hook) = hook {
                hook(self, type_);
                return;
            }
        }
        self.set_block_rot(type_, Team::derelict(), 0);
    }

    /// `getFloorColor()`
    pub fn get_floor_color(&self) -> arc_core::graphics::color::Color {
        // `floor.getColor(this)`: `Block.getColor` returns `mapColor`
        self.floor().map_color.get()
    }

    /// `setFloor(Floor type)`
    pub fn set_floor(self: &Rc<Self>, type_: &'static dyn BlockT) {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::set_floor(self, type_);
        }
        self.set_floor_base(type_);
    }

    /// `Tile.setFloor` (the `super` call of `EditorTile.setFloor`)
    pub fn set_floor_base(self: &Rc<Self>, type_: &'static dyn BlockT) {
        if same_block(self.floor.get(), type_) {
            return;
        }

        let prev = self.floor.get();
        self.floor.set(type_);

        if !Vars::headless() && !Vars::world().is_generating() && !self.is_editor_tile() {
            Vars::renderer().blocks.remove_floor_index(self);
        }

        self.recache();
        if let Some(b) = self.build() {
            b.on_proximity_update();
        }
        if !Vars::world().is_generating() && !Vars::state().is_editor() {
            if let Some(p) = Vars::pathfinder_opt() {
                p.update_tile(self);
            }
        }

        if !Vars::world().is_generating() {
            Events::fire(&TileFloorChangeEvent { tile: self.clone(), previous: Floor::of_block(prev), floor: Floor::of_block(type_) });
        }

        if !same_block(self.floor.get(), prev) {
            self.floor.get().floor_changed(self);
        }
    }

    /// `isEditorTile()`
    pub fn is_editor_tile(&self) -> bool {
        self.editor
    }

    /// Sets the block to air.
    pub fn set_air(self: &Rc<Self>) {
        self.set_block(Blocks::air());
    }

    /// `circle(int radius, Intc2 cons)`
    pub fn circle(&self, radius: i32, cons: impl FnMut(i32, i32)) {
        let w = Vars::world();
        Geometry::circle_bounded(self.xi(), self.yi(), w.width(), w.height(), radius, cons);
    }

    /// `circle(int radius, Cons<Tile> cons)`
    pub fn circle_tiles(&self, radius: i32, mut cons: impl FnMut(Rc<Tile>)) {
        self.circle(radius, |x, y| cons(Vars::world().raw_tile(x, y)));
    }

    /// `recacheWall()`
    pub fn recache_wall(self: &Rc<Self>) {
        if !Vars::headless() && !Vars::world().is_generating() {
            Vars::renderer().blocks.recache_wall(self);
        }
    }

    /// `recache()`
    pub fn recache(self: &Rc<Self>) {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::recache(self);
        }
        self.recache_base();
    }

    /// `Tile.recache` (the `super` call of `EditorTile.recache`)
    pub fn recache_base(self: &Rc<Self>) {
        if !Vars::headless() && !Vars::world().is_generating() {
            let renderer = Vars::renderer();
            renderer.blocks.floor.recache_tile(self);
            renderer.minimap.update_tile(self);
            renderer.blocks.invalidate_tile(self);
            renderer.blocks.add_floor_index(self);
            // update neighbor tiles as well
            for p in d8.iter() {
                if let Some(other) = Vars::world().tile(self.xi() + p.x, self.yi() + p.y) {
                    renderer.blocks.floor.recache_tile(&other);
                }
            }
        }
    }

    /// `remove()`: this automatically removes multiblock references to this block
    pub fn remove(self: &Rc<Self>) {
        self.set_block(Blocks::air());
    }

    /// `overlayID()`
    pub fn overlay_id(&self) -> i16 {
        self.overlay.get().id.get()
    }

    /// `blockID()`
    pub fn block_id(&self) -> i16 {
        self.block().id.get()
    }

    /// `floorID()`
    pub fn floor_id(&self) -> i16 {
        self.floor.get().id.get()
    }

    /// `setOverlay(Block block)`
    pub fn set_overlay(self: &Rc<Self>, block: &'static dyn BlockT) {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::set_overlay(self, block);
        }
        self.set_overlay_base(block);
    }

    /// `Tile.setOverlay` (the `super` call of `EditorTile.setOverlay`)
    pub fn set_overlay_base(self: &Rc<Self>, block: &'static dyn BlockT) {
        if same_block(self.overlay.get(), block) {
            return;
        }

        let prev = self.overlay.get();

        Floor::of_block(block);
        self.overlay.set(block);

        self.recache();

        if !Vars::world().is_generating() {
            Events::fire(&TileOverlayChangeEvent { tile: self.clone(), previous: Floor::of_block(prev), overlay: self.overlay() });
        }

        if !Vars::world().is_generating() {
            if let Some(b) = self.build() {
                b.on_proximity_update();
            }
        }
    }

    /// Sets the overlay without a recache.
    pub fn set_overlay_quiet(&self, block: &'static dyn BlockT) {
        Floor::of_block(block);
        self.overlay.set(block);
    }

    /// `clearOverlay()`
    pub fn clear_overlay(self: &Rc<Self>) {
        self.set_overlay(Blocks::air());
    }

    /// `passable()`
    pub fn passable(&self) -> bool {
        let (block, floor) = (self.block(), self.floor());
        !((floor.solid.get() && (same_block(block, Blocks::air()) || block.solidifes.get()))
            || (block.solid.get() && (!block.destructible.get() && !block.update.get())))
    }

    /// Whether this block was placed by a player/unit.
    pub fn synthetic(&self) -> bool {
        self.block().update.get() || self.block().destructible.get()
    }

    /// `solid()`
    pub fn solid(&self) -> bool {
        self.block().solid.get() || self.floor().solid.get() || self.build().is_some_and(|b| b.check_solid())
    }

    /// `breakable()`
    pub fn breakable(&self) -> bool {
        let b = self.block();
        b.destructible.get() || b.breakable.get() || b.update.get()
    }

    /// whether the floor on this tile deals damage or can be drowned on.
    pub fn dangerous(&self) -> bool {
        !self.block().solid.get() && (self.floor().is_deep() || self.floor().damages())
    }

    /// `isDeep()`
    pub fn is_deep(&self) -> bool {
        same_block(self.block(), Blocks::air()) && self.floor().is_deep()
    }

    /// Iterates through the list of all tiles linked to this multiblock, or just itself if it's not a multiblock.
    /// The result contains all linked tiles, including this tile itself.
    /// `getLinkedTiles(Cons<Tile> cons)`
    pub fn get_linked_tiles(self: &Rc<Self>, cons: impl FnMut(Rc<Tile>)) {
        self.get_linked_tiles_as(self.block(), cons);
    }

    /// Returns the list of all tiles linked to this multiblock.
    /// `getLinkedTiles(Seq<Tile> tmpArray)`
    pub fn get_linked_tiles_seq<'a>(self: &Rc<Self>, tmp_array: &'a mut Seq<Rc<Tile>>) -> &'a mut Seq<Rc<Tile>> {
        tmp_array.clear();
        self.get_linked_tiles(|t| {
            tmp_array.add(t);
        });
        tmp_array
    }

    /// Returns the list of all tiles linked to this multiblock if it were this block.
    /// `getLinkedTilesAs(Block block, Seq<Tile> tmpArray)`
    pub fn get_linked_tiles_as_seq<'a>(self: &Rc<Self>, block: &dyn BlockT, tmp_array: &'a mut Seq<Rc<Tile>>) -> &'a mut Seq<Rc<Tile>> {
        tmp_array.clear();
        self.get_linked_tiles_as(block, |t| {
            tmp_array.add(t);
        });
        tmp_array
    }

    /// Returns the list of all tiles linked to this multiblock if it were this block.
    /// `getLinkedTilesAs(Block block, Cons<Tile> tmpArray)`
    pub fn get_linked_tiles_as(self: &Rc<Self>, block: &dyn BlockT, mut cons: impl FnMut(Rc<Tile>)) {
        if block.is_multiblock() {
            let (size, o) = (block.size.get(), block.size_offset.get());
            for dx in 0..size {
                for dy in 0..size {
                    if let Some(other) = Vars::world().tile(self.xi() + dx + o, self.yi() + dy + o) {
                        cons(other);
                    }
                }
            }
        } else {
            cons(self.clone());
        }
    }

    /// `getHitbox(Rect rect)`
    pub fn get_hitbox<'a>(&self, rect: &'a mut Rect) -> &'a mut Rect {
        let s = (self.block().size.get() * Vars::tilesize) as f32;
        rect.set_centered_wh(self.drawx(), self.drawy(), s, s)
    }

    /// `getBounds(Rect rect)`
    pub fn get_bounds<'a>(&self, rect: &'a mut Rect) -> &'a mut Rect {
        let ts = Vars::tilesize as f32;
        rect.set((self.xi() * Vars::tilesize) as f32 - ts / 2.0, (self.yi() * Vars::tilesize) as f32 - ts / 2.0, ts, ts)
    }

    /// `nearby(Point2 relative)`
    pub fn nearby_point(&self, relative: Point2) -> Option<Rc<Tile>> {
        Vars::world().tile(self.xi() + relative.x, self.yi() + relative.y)
    }

    /// `nearby(int dx, int dy)`
    pub fn nearby(&self, dx: i32, dy: i32) -> Option<Rc<Tile>> {
        Vars::world().tile(self.xi() + dx, self.yi() + dy)
    }

    /// `nearby(int rotation)`
    pub fn nearby_rot(&self, rotation: i32) -> Option<Rc<Tile>> {
        let (x, y) = (self.xi(), self.yi());
        match rotation {
            0 => Vars::world().tile(x + 1, y),
            1 => Vars::world().tile(x, y + 1),
            2 => Vars::world().tile(x - 1, y),
            3 => Vars::world().tile(x, y - 1),
            _ => None,
        }
    }

    /// `nearbyBuild(int rotation)`
    pub fn nearby_build(&self, rotation: i32) -> Option<Rc<dyn Buildingc>> {
        let (x, y) = (self.xi(), self.yi());
        match rotation {
            0 => Vars::world().build(x + 1, y),
            1 => Vars::world().build(x, y + 1),
            2 => Vars::world().build(x - 1, y),
            3 => Vars::world().build(x, y - 1),
            _ => None,
        }
    }

    /// `drop()`
    pub fn drop(&self) -> Option<&'static Item> {
        let overlay = self.overlay();
        if same_block(self.overlay.get(), Blocks::air()) || overlay.item_drop.get().is_none() {
            self.floor().item_drop.get()
        } else {
            overlay.item_drop.get()
        }
    }

    /// `wallDrop()`
    pub fn wall_drop(&self) -> Option<&'static Item> {
        let block = self.block();
        if block.solid.get() {
            if block.item_drop.get().is_some() {
                block.item_drop.get()
            } else if self.overlay().wall_ore.get() && !block.synthetic() {
                self.overlay().item_drop.get()
            } else {
                None
            }
        } else {
            None
        }
    }

    /// `shouldSaveData()`
    pub fn should_save_data(&self) -> bool {
        self.floor().save_data.get() || self.overlay().save_data.get() || self.block().save_data.get()
    }

    /// `staticDarkness()`
    pub fn static_darkness(&self) -> i32 {
        let b = self.block();
        if b.solid.get() && b.fills_tile.get() && !b.synthetic() {
            self.data.get() as i32
        } else {
            0
        }
    }

    /// whether this tile is solid for legged units
    pub fn leg_solid(&self) -> bool {
        self.static_darkness() >= 2 || (self.floor().solid.get() && same_block(self.block(), Blocks::air()))
    }

    /// true if these tiles are right next to each other.
    pub fn adjacent_to(&self, tile: &Tile) -> bool {
        self.relative_to_tile(tile) != -1
    }

    /// `preChanged()`
    pub(crate) fn pre_changed(self: &Rc<Self>) {
        if self.cached {
            // `CachedTile.preChanged`: this basically overrides the old tile code and doesn't remove from proximity
            return;
        }
        self.fire_pre_changed();

        if let Some(build) = self.build() {
            // only call removed() for the center block - this only gets called once.
            build.on_removed();
            build.remove_from_proximity();

            // remove this tile's dangling entities
            if build.block().is_multiblock() {
                let (cx, cy) = (build.tile_x(), build.tile_y());
                let size = build.block().size.get();
                let offsetx = -(size - 1) / 2;
                let offsety = -(size - 1) / 2;
                for dx in 0..size {
                    for dy in 0..size {
                        if let Some(other) = Vars::world().tile(cx + dx + offsetx, cy + dy + offsety) {
                            // reset entity and block *manually* - thus, preChanged() will not be called anywhere
                            // else, for multiblocks
                            if !Rc::ptr_eq(&other, self) {
                                // do not remove own entity so it can be processed in changed()
                                // manually call pre-change event for other tile
                                other.fire_pre_changed();

                                other.set_build(None);
                                other.block.set(Blocks::air());

                                // manually call changed event
                                other.fire_changed();
                            }
                        }
                    }
                }
            }
        }
    }

    /// `changeBuild(Team team, Prov<Building> entityprov, int rotation)`
    pub(crate) fn change_build(self: &Rc<Self>, team: &'static Team, entityprov: &dyn Fn() -> Rc<dyn Buildingc>, rotation: i32) {
        if self.editor {
            return crate::editor::editor_tile::EditorTile::change_build(self, team, entityprov, rotation);
        }
        self.change_build_base(team, entityprov, rotation);
    }

    /// `Tile.changeBuild` (the `super` call of `EditorTile.changeBuild`)
    pub(crate) fn change_build_base(self: &Rc<Self>, team: &'static Team, entityprov: &dyn Fn() -> Rc<dyn Buildingc>, rotation: i32) {
        if self.cached {
            // `CachedTile.changeBuild`
            self.set_build(None);

            let block = self.block();
            if block.has_building() {
                let n = entityprov();
                n.set_tile(Some(self.clone()));
                n.set_block(Some(block));
                if block.has_items.get() {
                    n.set_items(Some(crate::world::modules::item_module::ItemModule::new()));
                }
                if block.has_liquids.get() {
                    n.set_liquids(Some(crate::world::modules::liquid_module::LiquidModule::new()));
                }
                if block.has_power.get() {
                    n.set_power(Some(crate::world::modules::power_module::PowerModule::new()));
                }
                self.set_build(Some(n));
            }
            let _ = (team, rotation);
            return;
        }
        if let Some(build) = self.build() {
            let size = build.block().size.get();
            build.remove();
            self.set_build(None);

            // update edge entities
            let mut tile_set: Vec<Rc<dyn Buildingc>> = Vec::new();
            for edge in Edges::get_edges(size) {
                if let Some(other) = Vars::world().build(self.xi() + edge.x, self.yi() + edge.y) {
                    crate::entities::comp::building_comp::set_add(&mut tile_set, other);
                }
            }

            // update proximity, since multiblock was just removed
            for t in crate::entities::comp::building_comp::set_iter(&tile_set) {
                t.update_proximity();
            }
        }

        if self.block().has_building() {
            let b = entityprov().init(self.clone(), team, self.block().update.get() && !Vars::state().is_editor(), rotation);
            self.set_build(Some(b));
        }
    }

    /// `changed()`
    pub(crate) fn changed(self: &Rc<Self>) {
        if self.editor && !Vars::state().is_game() {
            return;
        }
        if !Vars::world().is_generating() {
            if let Some(b) = self.build() {
                b.update_proximity();
            } else {
                // since the entity won't update proximity for us, update proximity for all nearby tiles manually
                for p in d4 {
                    if let Some(tile) = Vars::world().build(self.xi() + p.x, self.yi() + p.y) {
                        if !tile.tile().changing.get() {
                            tile.on_proximity_update();
                        }
                    }
                }
            }
        }

        self.fire_changed();

        // recache when static block is added
        if self.block().is_static() {
            self.recache();
        }
    }

    /// `fireChanged()`
    pub(crate) fn fire_changed(self: &Rc<Self>) {
        if self.editor && !Vars::state().is_game() {
            crate::editor::editor_tile::EditorTile::update_static(self);
            return;
        }
        if !Vars::world().is_generating() {
            Events::fire(&TileChangeEvent { tile: self.clone() });
        }
    }

    /// `firePreChanged()`
    pub(crate) fn fire_pre_changed(self: &Rc<Self>) {
        if self.editor && !Vars::state().is_game() {
            crate::editor::editor_tile::EditorTile::update_static(self);
            return;
        }
        if !Vars::world().is_generating() {
            Events::fire(&TilePreChangeEvent { tile: self.clone() });
        }
    }

    /// all extra tile data, packed into a single long for data transfer convenience.
    pub fn get_packed_data(&self) -> i64 {
        PackedTileData::get(self.extra_data.get(), self.data.get(), self.floor_data.get(), self.overlay_data.get())
    }

    /// Sets the packed data as obtained from `getPackedData()`
    pub fn set_packed_data(&self, packed: i64) {
        self.extra_data.set(PackedTileData::extra_data(packed));
        self.data.set(PackedTileData::data(packed));
        self.floor_data.set(PackedTileData::floor_data(packed));
        self.overlay_data.set(PackedTileData::overlay_data(packed));
    }

    /// `display(Table table)`: the info panel of a hovered tile.
    pub fn display(&self, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::scene::ui::image::Image;
        use arc_core::util::scaling::Scaling;

        let block = self.block();
        let overlay = self.overlay();
        let to_display: &'static dyn crate::world::block::BlockT = if block.item_drop.get().is_some() {
            block
        } else if overlay.item_drop.get().is_some() || self.wall_drop().is_some() {
            overlay
        } else {
            self.floor()
        };

        let (icon, name) = (to_display.get_display_icon(self), to_display.get_display_name(self));
        table
            .table_cons(move |t| {
                t.left();
                if let Some(icon) = &icon {
                    t.add(Image::new_region(icon)).scaling(Scaling::fit).size(8.0 * 4.0);
                }
                t.label_wrap(&name).left().width(190.0).pad_left(5.0);
            })
            .grow_x()
            .left();
    }

    /// `displayable()`
    pub fn displayable(&self) -> bool {
        let air = same_block(self.block(), Blocks::air());
        (self.drop().is_some() && air) || self.wall_drop().is_some() || (self.floor().liquid_drop.get().is_some() && air)
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        format!(
            "{}:{}:{}[{},{}] entity={}:{}",
            self.floor().name,
            self.block().name,
            self.overlay.get().to_string_(),
            self.x.get(),
            self.y.get(),
            match self.build() {
                None => "null".to_string(),
                Some(b) => b.simple_class_name(),
            },
            self.team()
        )
    }

    // remote utility methods

    /// Positions are in 'packed position' format - left bits x, right bits y.
    /// `@Remote setTileBlocks(Block block, Team team, int[] positions)`
    #[mindustry_attrs::remote(called = server, packet = "SetTileBlocksCallPacket")]
    pub fn set_tile_blocks(block: Option<&'static dyn BlockT>, team: Option<&'static Team>, positions: Vec<i32>) {
        let (Some(block), Some(team)) = (block, team) else { return };
        for pos in positions {
            if let Some(tile) = Vars::world().tile_pos(pos) {
                tile.set_block_team(block, team);
            }
        }
    }

    /// `@Remote setTileFloors(Block block, int[] positions)`
    #[mindustry_attrs::remote(called = server, packet = "SetTileFloorsCallPacket")]
    pub fn set_tile_floors(block: Option<&'static dyn BlockT>, positions: Vec<i32>) {
        let Some(block) = block else { return };
        if !block.is_floor() {
            return;
        }
        for pos in positions {
            if let Some(tile) = Vars::world().tile_pos(pos) {
                tile.set_floor(block);
            }
        }
    }

    /// `@Remote setTileOverlays(Block block, int[] positions)`
    #[mindustry_attrs::remote(called = server, packet = "SetTileOverlaysCallPacket")]
    pub fn set_tile_overlays(block: Option<&'static dyn BlockT>, positions: Vec<i32>) {
        let Some(block) = block else { return };
        if !block.is_overlay() {
            return;
        }
        for pos in positions {
            if let Some(tile) = Vars::world().tile_pos(pos) {
                tile.set_overlay(block);
            }
        }
    }

    /// `@Remote fillTileBlocks(int x, int y, int x2, int y2, Block block, Team team)`
    #[mindustry_attrs::remote(called = server, packet = "FillTileBlocksCallPacket")]
    pub fn fill_tile_blocks(x: i32, y: i32, x2: i32, y2: i32, block: Option<&'static dyn BlockT>, team: Option<&'static Team>) {
        let (Some(block), Some(team)) = (block, team) else { return };
        for cx in x..=x2 {
            for cy in y..=y2 {
                if let Some(tile) = Vars::world().tile(cx, cy) {
                    tile.set_block_team(block, team);
                }
            }
        }
    }

    /// `@Remote fillTileFloors(int x, int y, int x2, int y2, Block block)`
    #[mindustry_attrs::remote(called = server, packet = "FillTileFloorsCallPacket")]
    pub fn fill_tile_floors(x: i32, y: i32, x2: i32, y2: i32, block: Option<&'static dyn BlockT>) {
        let Some(block) = block else { return };
        if !block.is_floor() {
            return;
        }
        for cx in x..=x2 {
            for cy in y..=y2 {
                if let Some(tile) = Vars::world().tile(cx, cy) {
                    tile.set_floor(block);
                }
            }
        }
    }

    /// `@Remote fillTileOverlays(int x, int y, int x2, int y2, Block block)`
    #[mindustry_attrs::remote(called = server, packet = "FillTileOverlaysCallPacket")]
    pub fn fill_tile_overlays(x: i32, y: i32, x2: i32, y2: i32, block: Option<&'static dyn BlockT>) {
        let Some(block) = block else { return };
        if !block.is_overlay() {
            return;
        }
        for cx in x..=x2 {
            for cy in y..=y2 {
                if let Some(tile) = Vars::world().tile(cx, cy) {
                    tile.set_overlay(block);
                }
            }
        }
    }

    /// `@Remote setFloor(Tile tile, Block floor, Block overlay)`
    #[mindustry_attrs::remote(called = server, packet = "SetFloorCallPacket")]
    pub fn set_floor_static(tile: Option<Rc<Tile>>, floor: Option<&'static dyn BlockT>, overlay: Option<&'static dyn BlockT>) {
        let Some(tile) = tile else { return };
        tile.set_floor(floor.expect("NullPointerException: floor"));
        tile.set_overlay(overlay.expect("NullPointerException: overlay"));
    }

    /// `@Remote setOverlay(Tile tile, Block overlay)`
    #[mindustry_attrs::remote(called = server, packet = "SetOverlayCallPacket")]
    pub fn set_overlay_static(tile: Option<Rc<Tile>>, overlay: Option<&'static dyn BlockT>) {
        let Some(tile) = tile else { return };
        tile.set_overlay(overlay.expect("NullPointerException: overlay"));
    }

    /// `@Remote removeTile(Tile tile)`
    #[mindustry_attrs::remote(called = server, packet = "RemoveTileCallPacket")]
    pub fn remove_tile(tile: Option<Rc<Tile>>) {
        let Some(tile) = tile else { return };
        tile.remove();
    }

    /// `@Remote setTile(Tile tile, Block block, Team team, int rotation)`
    #[mindustry_attrs::remote(called = server, packet = "SetTileCallPacket")]
    pub fn set_tile(tile: Option<Rc<Tile>>, block: Option<&'static dyn BlockT>, team: Option<&'static Team>, rotation: i32) {
        let Some(tile) = tile else { return };
        tile.set_block_rot(block.expect("NullPointerException: block"), team.expect("NullPointerException: team"), rotation);
    }

    /// `@Remote setTeam(Building build, Team team)`
    #[mindustry_attrs::remote(called = server, packet = "SetTeamCallPacket")]
    pub fn set_team_static(build: Option<Rc<dyn Buildingc>>, team: Option<&'static Team>) {
        if let (Some(build), Some(team)) = (build, team) {
            build.change_team(team);
        }
    }

    /// `@Remote setTeams(int[] positions, Team team)`
    #[mindustry_attrs::remote(called = server, packet = "SetTeamsCallPacket")]
    pub fn set_teams(positions: Vec<i32>, team: Option<&'static Team>) {
        let team = team.expect("NullPointerException: team");
        let mut stale_graphs = std::collections::HashSet::new();
        let mut tile_set: Vec<Rc<dyn Buildingc>> = Vec::new();

        for &pos in &positions {
            if let Some(build) = Vars::world().build_pos(pos) {
                if let Some(power) = build.power().as_ref() {
                    stale_graphs.insert(power.graph.get_id());

                    for i in 0..power.links.size {
                        if let Some(other) = Vars::world().build_pos(power.links.items[i as usize]) {
                            if let Some(op) = other.power().as_ref() {
                                stale_graphs.insert(op.graph.get_id());
                                if !tile_set.iter().any(|t| Rc::ptr_eq(t, &other)) {
                                    tile_set.push(other.clone());
                                }
                            }
                        }
                    }
                }
                build.change_team_power(team, false);
            }
        }

        for external in &tile_set {
            Self::reflow_power(team, Some(external.clone()), &stale_graphs);
        }

        // update power graphs in a second pass
        for &pos in &positions {
            let build = Vars::world().build_pos(pos);
            Self::reflow_power(team, build, &stale_graphs);
        }
    }

    /// `reflowPower(Team team, Building build)`
    fn reflow_power(team: &'static Team, build: Option<Rc<dyn Buildingc>>, stale_graphs: &std::collections::HashSet<i32>) {
        let Some(build) = build else { return };
        let stale = build.power().as_ref().is_some_and(|p| stale_graphs.contains(&p.graph.get_id()));
        if stale {
            let mut i = 0;
            while build.power().as_ref().is_some_and(|p| i < p.links.size) {
                let link = build.power().as_ref().unwrap().links.items[i as usize];
                let other = Vars::world().build_pos(link);

                // only reflow links that were connected to the old power graph; ones that have a new one were already covered.
                if let Some(other) = other {
                    let covered = !std::ptr::eq(other.team(), team) && other.power().as_ref().is_some_and(|p| stale_graphs.contains(&p.graph.get_id()));
                    if covered {
                        build.power().as_mut().unwrap().links.remove_index(i);
                        other.power().as_mut().unwrap().links.remove_value(build.pos());

                        crate::world::blocks::power::power_graph::PowerGraph::new().reflow(&other);

                        i -= 1;
                    }
                }
                i += 1;
            }
            crate::world::blocks::power::power_graph::PowerGraph::new().reflow(&build);

            build.update_power_graph();
        }
    }

    /// `@Remote buildDestroyed(Building build)`
    #[mindustry_attrs::remote(called = server, packet = "BuildDestroyedCallPacket")]
    pub fn build_destroyed(build: Option<Rc<dyn Buildingc>>) {
        let Some(build) = build else { return };
        build.killed();
    }

    /// `@Remote buildHealthUpdate(IntSeq buildings)`
    #[mindustry_attrs::remote(packet = "BuildHealthUpdateCallPacket")]
    pub fn build_health_update(buildings: IntSeq) {
        let mut i = 0;
        while i < buildings.size {
            let pos = buildings.items[i as usize];
            let health = f32::from_bits(buildings.items[(i + 1) as usize] as u32);
            if let Some(build) = Vars::world().build_pos(pos) {
                if build.health() != health {
                    build.set_health(health);
                    Vars::indexer().notify_health_changed(build);
                }
            }
            i += 2;
        }
    }
}

impl Position for Tile {
    fn get_x(&self) -> f32 {
        self.drawx()
    }

    fn get_y(&self) -> f32 {
        self.drawy()
    }
}

impl QuadTreeObject for Tile {
    fn hitbox(&self, rect: &mut Rect) {
        self.get_hitbox(rect);
    }
}
