// port of: Mindustry-160.8/core/src/mindustry/ai/BlockIndexer.java

// Port notes: the `BuildingPriorityf`/`Boolf` forms of the overloads are closures.

//! Port notes: the Java arrays of `Seq`/`IntSeq` created lazily are `Vec<Option<…>>`; `ObjectIntMap<Item>` counts are
//! keyed by item id (never iterated); the shared `breturnArray` is a local vector per call (re-entrant calls cannot
//! corrupt it: the results are the same for non-re-entrant use). `Seq.remove(build)` compares by identity.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::geom::quad_tree::{QuadTree, QuadTreeObject};
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::struct_::seq::Seq;

use crate::ai::types::prebuild_ai::PrebuildAI;
use crate::content::blocks::Blocks;
use crate::ctype::content_type::ContentType;
use crate::entities::unit_sorts::UnitSorts;
use crate::entities::units_class::BuildingPriorityf;
use crate::game::event_type::{TileChangeEvent, TileFloorChangeEvent, TilePreChangeEvent, WorldLoadEvent};
use crate::game::team::Team;
use crate::gen_::{Buildingc, Teamc};
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::tile::Tile;

type Bld = Rc<dyn Buildingc>;

/// Size of one quadrant.
const QUADRANT_SIZE: i32 = 20;

fn same_build(a: &Bld, b: &Bld) -> bool {
    Rc::ptr_eq(a, b)
}

/// `((Ranged)build).range()` (see the file header)
fn building_range(build: &dyn Buildingc) -> f32 {
    build.as_ranged().map_or(0.0, |r| r.range())
}

/// `new TurretQuadtree(Rect bounds)`: the hitbox is the turret's range.
fn turret_tree(bounds: Rect) -> QuadTree<Bld> {
    QuadTree::with_hitbox(
        bounds,
        Rc::new(|b: &Bld, out: &mut Rect| {
            out.set_centered(b.x(), b.y(), building_range(&**b) * 2.0);
        }),
    )
}

fn building_tree(bounds: Rect) -> QuadTree<Bld> {
    QuadTree::with_hitbox(bounds, Rc::new(|b: &Bld, out: &mut Rect| QuadTreeObject::hitbox(&**b, out)))
}

type OreGrid = Vec<Vec<Option<IntSeq>>>;

/// Class used for indexing special target blocks for AI.
pub struct BlockIndexer {
    quad_width: Cell<i32>,
    quad_height: Cell<i32>,

    /// Stores all ore quadrants on the map. Maps ID to qX to qY to a list of tiles with that ore.
    ores: RefCell<Vec<Option<OreGrid>>>,
    wall_ores: RefCell<Vec<Option<OreGrid>>>,
    /// Stores all damaged tile entities by team.
    damaged_tiles: RefCell<Vec<Option<Seq<Bld>>>>,
    /// All ores present on the map - can be wall or floor.
    all_present_ores: RefCell<Seq<&'static Item>>,
    /// All ores available on this map (by item id).
    all_ores: RefCell<HashMap<i32, i32>>,
    all_wall_ores: RefCell<HashMap<i32, i32>>,
    /// Stores teams that are present here as tiles.
    active_teams: RefCell<Seq<&'static Team>>,
    /// Maps teams to a map of flagged tiles by flag.
    flag_map: RefCell<Vec<Vec<Seq<Bld>>>>,
    /// Counts whether a certain floor is present in the world upon load.
    blocks_present: RefCell<Option<Vec<bool>>>,
    /// Maps block flag to a list of floor tiles that have it.
    floor_map: RefCell<Vec<Option<Seq<Rc<Tile>>>>>,
}

impl Default for BlockIndexer {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockIndexer {
    /// `BlockIndexer()`: the listeners reach the indexer through `Vars.indexer`.
    pub fn new() -> BlockIndexer {
        let team_len = Team::all().len();
        let flag_len = BlockFlag::all.len();
        let indexer = BlockIndexer {
            quad_width: Cell::new(0),
            quad_height: Cell::new(0),
            ores: RefCell::new(Vec::new()),
            wall_ores: RefCell::new(Vec::new()),
            damaged_tiles: RefCell::new(vec![None; team_len]),
            all_present_ores: RefCell::new(Seq::new()),
            all_ores: RefCell::new(HashMap::new()),
            all_wall_ores: RefCell::new(HashMap::new()),
            active_teams: RefCell::new(Seq::new()),
            flag_map: RefCell::new(Vec::new()),
            blocks_present: RefCell::new(None),
            floor_map: RefCell::new(vec![None; flag_len]),
        };
        indexer.clear_flags();

        Events::on(|event: &TilePreChangeEvent| {
            Vars::indexer().remove_index(&event.tile);
        });

        Events::on(|event: &TileChangeEvent| {
            Vars::indexer().add_index(&event.tile);
        });

        Events::on(|event: &TileFloorChangeEvent| {
            let idx = Vars::indexer();
            idx.remove_floor_index(&event.tile, event.previous);
            idx.add_floor_index(&event.tile, event.floor);
        });

        Events::on(|_: &WorldLoadEvent| {
            let idx = Vars::indexer();
            let team_len = Team::all().len();
            let flag_len = BlockFlag::all.len();
            let world = Vars::world();
            let item_count = Vars::content().items().len();

            *idx.damaged_tiles.borrow_mut() = vec![None; team_len];
            *idx.floor_map.borrow_mut() = vec![None; flag_len];
            *idx.active_teams.borrow_mut() = Seq::new();

            idx.clear_flags();

            idx.all_ores.borrow_mut().clear();
            idx.all_wall_ores.borrow_mut().clear();
            *idx.ores.borrow_mut() = vec![None; item_count];
            *idx.wall_ores.borrow_mut() = vec![None; item_count];
            idx.quad_width.set(Mathf::ceil(world.width() as f32 / QUADRANT_SIZE as f32));
            idx.quad_height.set(Mathf::ceil(world.height() as f32 / QUADRANT_SIZE as f32));
            *idx.blocks_present.borrow_mut() = Some(vec![false; Vars::content().get_by(ContentType::block).len()]);

            // so WorldLoadEvent gets called twice sometimes... ugh
            for team in Team::all().iter().flatten() {
                if let Some(data) = Vars::state().teams.get_or_null(team) {
                    if let Some(tree) = &mut *data.building_tree.borrow_mut() {
                        tree.clear();
                    }
                    if let Some(tree) = &mut *data.turret_tree.borrow_mut() {
                        tree.clear();
                    }
                }
            }

            for tile in world.tiles().iter() {
                idx.process(&tile);

                idx.add_floor_index(&tile, tile.floor());

                let qx = (tile.x.get() as i32 / QUADRANT_SIZE) as usize;
                let qy = (tile.y.get() as i32 / QUADRANT_SIZE) as usize;
                let (qw, qh) = (idx.quad_width.get() as usize, idx.quad_height.get() as usize);
                if std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
                    if let Some(drop) = Tile::drop(&tile) {
                        let id = drop.id.get() as usize;
                        let mut ores = idx.ores.borrow_mut();
                        if ores.len() > id {
                            // add position of quadrant to list
                            let grid = ores[id].get_or_insert_with(|| vec![vec![None; qh]; qw]);
                            grid[qx][qy].get_or_insert_with(|| IntSeq::with_ordered_capacity(false, 16)).add(tile.pos());
                            *idx.all_ores.borrow_mut().entry(id as i32).or_insert(0) += 1;
                        }
                    }
                } else if let Some(drop) = tile.wall_drop() {
                    let id = drop.id.get() as usize;
                    let mut wall_ores = idx.wall_ores.borrow_mut();
                    if wall_ores.len() > id {
                        // add position of quadrant to list
                        let grid = wall_ores[id].get_or_insert_with(|| vec![vec![None; qh]; qw]);
                        grid[qx][qy].get_or_insert_with(|| IntSeq::with_ordered_capacity(false, 16)).add(tile.pos());
                        *idx.all_wall_ores.borrow_mut().entry(id as i32).or_insert(0) += 1;
                    }
                }
            }

            idx.update_present_ores();

            for team in Team::all().iter().flatten() {
                let data = Vars::state().teams.get(team);

                if team.rules().prebuild_ai && data.has_core() {
                    PrebuildAI::sort_plans(&mut data.plans.borrow_mut());
                }
            }
        });

        indexer
    }

    /// `getAllPresentOres()`
    pub fn get_all_present_ores(&self) -> Seq<&'static Item> {
        self.all_present_ores.borrow().clone()
    }

    /// `updatePresentOres()` (private)
    fn update_present_ores(&self) {
        let mut present = Seq::new();
        for item in Vars::content().items() {
            if self.has_ore(item) || self.has_wall_ore(item) {
                present.add(item);
            }
        }
        *self.all_present_ores.borrow_mut() = present;
    }

    /// `removeFloorIndex(Tile tile, Floor floor)` (private)
    fn remove_floor_index(&self, tile: &Rc<Tile>, floor: &'static Floor) {
        let flags = floor.flags.borrow().array.clone();
        if flags.is_empty() || self.floor_map.borrow().is_empty() {
            return;
        }

        for flag in flags {
            let mut floors = self.get_flagged_floors(flag);
            if let Some(i) = floors.index_of_by(|t| Rc::ptr_eq(t, tile)).checked_nonneg() {
                floors.remove(i);
            }
            self.set_flagged_floors(flag, floors);
        }
    }

    /// `addFloorIndex(Tile tile, Floor floor)` (private)
    fn add_floor_index(&self, tile: &Rc<Tile>, floor: &'static Floor) {
        let flags = floor.flags.borrow().array.clone();
        if flags.is_empty() || !floor.should_index(tile) || self.floor_map.borrow().is_empty() {
            return;
        }

        for flag in flags {
            let mut floors = self.get_flagged_floors(flag);
            floors.add(tile.clone());
            self.set_flagged_floors(flag, floors);
        }
    }

    /// `getFlaggedFloors(BlockFlag flag)` (a copy of the list)
    pub fn get_flagged_floors(&self, flag: BlockFlag) -> Seq<Rc<Tile>> {
        let mut map = self.floor_map.borrow_mut();
        map[flag.ordinal() as usize].get_or_insert_with(|| Seq::with_ordered(false)).clone()
    }

    fn set_flagged_floors(&self, flag: BlockFlag, floors: Seq<Rc<Tile>>) {
        self.floor_map.borrow_mut()[flag.ordinal() as usize] = Some(floors);
    }

    /// `removeIndex(Tile tile)`
    pub fn remove_index(&self, tile: &Rc<Tile>) {
        let team = tile.team();
        let Some(build) = tile.build() else { return };
        if !tile.is_center() {
            return;
        }

        let flags = tile.block().flags.borrow().array.clone();
        let data = team.data();

        if !flags.is_empty() {
            for flag in flags {
                let mut fm = self.flag_map.borrow_mut();
                let list = &mut fm[team.id as usize][flag.ordinal() as usize];
                list.remove_by(|b| same_build(b, &build));
            }
        }

        {
            let build_index = build.indexer_build_index();
            let mut buildings = data.buildings.borrow_mut();

            // remove from building list based on cached index
            if build_index >= 0 && (build_index as usize) < buildings.len() && same_build(&buildings[build_index as usize], &build) {
                buildings.swap_remove(build_index as usize);
                // update index of the building placed in the new position
                if (build_index as usize) < buildings.len() {
                    buildings[build_index as usize].set_indexer_build_index(build_index);
                }
            } else if let Some(index) = buildings.iter().position(|b| same_build(b, &build)) {
                buildings.swap_remove(index);
                // update index of the building placed in the new position
                if index < buildings.len() {
                    buildings[index].set_indexer_build_index(index as i32);
                }
            }
        }

        {
            let mut types = data.building_types.borrow_mut();
            let target_types = types.get_or_insert_with(build.block().id.get() as i32, Vec::new);
            let build_type_index = build.indexer_build_type_index();

            // remove from building list based on cached index
            if build_type_index >= 0 && (build_type_index as usize) < target_types.len() && same_build(&target_types[build_type_index as usize], &build) {
                target_types.swap_remove(build_type_index as usize);
                // update index of the building placed in the new position
                if (build_type_index as usize) < target_types.len() {
                    target_types[build_type_index as usize].set_indexer_build_type_index(build_type_index);
                }
            } else if let Some(index) = target_types.iter().position(|b| same_build(b, &build)) {
                target_types.swap_remove(index);
                // update index of the building placed in the new position
                if index < target_types.len() {
                    target_types[index].set_indexer_build_type_index(index as i32);
                }
            }
        }

        data.unit_cap.set(data.unit_cap.get() - tile.block().unit_cap_modifier.get());

        if let Some(tree) = &mut *data.building_tree.borrow_mut() {
            tree.remove_by(&build, &same_build);
        }

        if let Some(tree) = &mut *data.turret_tree.borrow_mut() {
            if build.block().attacks.get() {
                tree.remove_by(&build, &same_build);
            }
        }

        // unregister damaged buildings if applicable
        if build.was_damaged() {
            if let Some(Some(list)) = self.damaged_tiles.borrow_mut().get_mut(team.id as usize) {
                list.remove_by(|b| same_build(b, &build));
            }
        }

        build.set_was_damaged(false);
    }

    /// `addIndex(Tile base)`
    pub fn add_index(&self, base: &Rc<Tile>) {
        self.process(base);

        base.get_linked_tiles(|tile| {
            let drop = Tile::drop(&tile);
            let wall_drop = tile.wall_drop();
            if drop.is_none() && wall_drop.is_none() {
                return;
            }
            let qx = (tile.x.get() as i32 / QUADRANT_SIZE) as usize;
            let qy = (tile.y.get() as i32 / QUADRANT_SIZE) as usize;
            let (qw, qh) = (self.quad_width.get() as usize, self.quad_height.get() as usize);
            let pos = tile.pos();

            if std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
                if let Some(drop) = drop {
                    // floor
                    let id = drop.id.get() as usize;
                    let mut ores = self.ores.borrow_mut();
                    if ores.len() > id {
                        let grid = ores[id].get_or_insert_with(|| vec![vec![None; qh]; qw]);
                        if grid[qx][qy].get_or_insert_with(|| IntSeq::with_ordered_capacity(false, 16)).add_unique(pos) {
                            // increment ore count only if not already counted
                            let old = Self::increment(&self.all_ores, id as i32, 1);
                            drop_borrow(ores);
                            if old == 0 {
                                self.update_present_ores();
                            }
                        }
                    }
                }
                if let Some(wall_drop) = wall_drop {
                    // wall
                    let id = wall_drop.id.get() as usize;
                    let removed = {
                        let mut wall_ores = self.wall_ores.borrow_mut();
                        wall_ores.get_mut(id).and_then(|g| g.as_mut()).and_then(|g| g[qx][qy].as_mut()).is_some_and(|l| l.remove_value(pos))
                    };
                    if removed {
                        let old = Self::increment(&self.all_wall_ores, id as i32, -1);
                        if old == 1 {
                            self.update_present_ores();
                        }
                    }
                }
            } else {
                if let Some(wall_drop) = wall_drop {
                    // wall
                    let id = wall_drop.id.get() as usize;
                    let mut wall_ores = self.wall_ores.borrow_mut();
                    if wall_ores.len() > id {
                        let grid = wall_ores[id].get_or_insert_with(|| vec![vec![None; qh]; qw]);
                        if grid[qx][qy].get_or_insert_with(|| IntSeq::with_ordered_capacity(false, 16)).add_unique(pos) {
                            // increment ore count only if not already counted
                            let old = Self::increment(&self.all_wall_ores, id as i32, 1);
                            drop_borrow(wall_ores);
                            if old == 0 {
                                self.update_present_ores();
                            }
                        }
                    }
                }

                if let Some(drop) = drop {
                    // floor
                    let id = drop.id.get() as usize;
                    let removed = {
                        let mut ores = self.ores.borrow_mut();
                        ores.get_mut(id).and_then(|g| g.as_mut()).and_then(|g| g[qx][qy].as_mut()).is_some_and(|l| l.remove_value(pos))
                    };
                    if removed {
                        let old = Self::increment(&self.all_ores, id as i32, -1);
                        if old == 1 {
                            self.update_present_ores();
                        }
                    }
                }
            }
        });
    }

    /// `ObjectIntMap.increment(key, amount)`: returns the old value
    fn increment(map: &RefCell<HashMap<i32, i32>>, key: i32, amount: i32) -> i32 {
        let mut m = map.borrow_mut();
        let e = m.entry(key).or_insert(0);
        let old = *e;
        *e += amount;
        old
    }

    /// @return whether a certain block is anywhere on this map.
    /// `isBlockPresent(Block block)`
    pub fn is_block_present(&self, block: &dyn BlockT) -> bool {
        let present = self.blocks_present.borrow();
        present.as_ref().is_some_and(|p| (block.id.get() as usize) < p.len() && p[block.id.get() as usize])
    }

    /// `clearFlags()` (private)
    fn clear_flags(&self) {
        let team_len = Team::all().len();
        let flag_len = BlockFlag::all.len();
        *self.flag_map.borrow_mut() = (0..team_len).map(|_| (0..flag_len).map(|_| Seq::new()).collect()).collect();
    }

    /// @return whether this item is present on this map.
    /// `hasOre(Item item)`
    pub fn has_ore(&self, item: &'static Item) -> bool {
        self.all_ores.borrow().get(&(item.id.get() as i32)).copied().unwrap_or(0) > 0
    }

    /// @return whether this item is present on this map as a wall ore.
    /// `hasWallOre(Item item)`
    pub fn has_wall_ore(&self, item: &'static Item) -> bool {
        self.all_wall_ores.borrow().get(&(item.id.get() as i32)).copied().unwrap_or(0) > 0
    }

    /// Returns all damaged tiles by team.
    /// `getDamaged(Team team)`
    pub fn get_damaged(&self, team: &'static Team) -> Seq<Bld> {
        let mut damaged = self.damaged_tiles.borrow_mut();
        let slot = &mut damaged[team.id as usize];
        match slot {
            None => {
                *slot = Some(Seq::with_ordered(false));
                slot.as_ref().unwrap().clone()
            }
            Some(tiles) => {
                tiles.remove_all_by(|b| !b.damaged());
                tiles.clone()
            }
        }
    }

    /// Get all allied blocks with a flag.
    /// `getFlagged(Team team, BlockFlag type)`
    pub fn get_flagged(&self, team: &'static Team, flag: BlockFlag) -> Seq<Bld> {
        self.flag_map.borrow()[team.id as usize][flag.ordinal() as usize].clone()
    }

    /// `findClosestFlag(float x, float y, Team team, BlockFlag flag)`
    pub fn find_closest_flag(&self, x: f32, y: f32, team: &'static Team, flag: BlockFlag) -> Option<Bld> {
        // `Geometry.findClosest`
        let list = self.get_flagged(team, flag);
        let mut closest: Option<&Bld> = None;
        let mut cdist = 0.0;
        for b in list.iter() {
            let dist = b.dst2_xy(x, y);
            if closest.is_none() || dist < cdist {
                closest = Some(b);
                cdist = dist;
            }
        }
        closest.cloned()
    }

    /// `eachBlock(Teamc team, float range, Boolf<Building> pred, Cons<Building> cons)`
    pub fn each_block_teamc(&self, team: &dyn Teamc, range: f32, pred: impl FnMut(&Bld) -> bool, cons: impl FnMut(&Bld)) -> bool {
        self.each_block(Some(team.team()), team.x(), team.y(), range, pred, cons)
    }

    /// `eachBlock(Team team, float wx, float wy, float range, Boolf<Building> pred, Cons<Building> cons)`
    pub fn each_block(
        &self,
        team: Option<&'static Team>,
        wx: f32,
        wy: f32,
        range: f32,
        mut pred: impl FnMut(&Bld) -> bool,
        mut cons: impl FnMut(&Bld),
    ) -> bool {
        let Some(team) = team else {
            let mut return_bool = false;

            self.all_buildings(wx, wy, range, |b| {
                if pred(b) && !b.block().privileged.get() {
                    return_bool = true;
                    cons(b);
                }
            });
            return return_bool;
        };

        let mut breturn: Vec<Bld> = Vec::new();

        let data = team.data();
        let tree = data.building_tree.borrow();
        let Some(buildings) = tree.as_ref() else { return false };
        buildings.intersect_each(wx - range, wy - range, range * 2.0, range * 2.0, &mut |b: &Bld| {
            if b.within_xy(wx, wy, range + b.hit_size() / 2.0) && pred(b) && !b.block().privileged.get() {
                breturn.push(b.clone());
            }
        });
        drop(tree);

        let size = breturn.len();
        for b in &breturn {
            cons(b);
        }

        size > 0
    }

    /// Does not work with null teams.
    /// `eachBlock(Team team, Rect rect, Boolf<Building> pred, Cons<Building> cons)`
    pub fn each_block_rect(&self, team: Option<&'static Team>, rect: &Rect, mut pred: impl FnMut(&Bld) -> bool, mut cons: impl FnMut(&Bld)) -> bool {
        let Some(team) = team else { return false };

        let mut breturn: Vec<Bld> = Vec::new();

        let data = team.data();
        let tree = data.building_tree.borrow();
        let Some(buildings) = tree.as_ref() else { return false };
        buildings.intersect_rect_each(rect, &mut |b: &Bld| {
            if pred(b) && !b.block().privileged.get() {
                breturn.push(b.clone());
            }
        });
        drop(tree);

        for b in &breturn {
            cons(b);
        }

        !breturn.is_empty()
    }

    /// Get all enemy blocks with a flag.
    /// `getEnemy(Team team, BlockFlag type)`
    pub fn get_enemy(&self, team: &'static Team, flag: BlockFlag) -> Seq<Bld> {
        let mut breturn: Seq<Bld> = Seq::new();
        let state = Vars::state();
        let present = state.teams.present.borrow().clone();
        // when team data is not initialized, scan through every team. this is terrible
        if present.is_empty() {
            for enemy in Team::all().iter().flatten() {
                if std::ptr::eq(*enemy, team) || (std::ptr::eq(*enemy, Team::derelict()) && !state.rules.core_capture) {
                    continue;
                }
                let set = self.flag_map.borrow()[enemy.id as usize][flag.ordinal() as usize].clone();
                breturn.add_all(&set);
            }
        } else {
            for data in present.iter() {
                let enemy = data.team;
                if std::ptr::eq(enemy, team) || (std::ptr::eq(enemy, Team::derelict()) && !state.rules.core_capture) {
                    continue;
                }
                let set = self.flag_map.borrow()[enemy.id as usize][flag.ordinal() as usize].clone();
                breturn.add_all(&set);
            }
        }

        breturn
    }

    /// `notifyHealthChanged(Building build)`
    pub fn notify_health_changed(&self, build: Bld) {
        let damaged = build.damaged();

        if build.was_damaged() != damaged {
            let team = build.team();
            let mut tiles = self.damaged_tiles.borrow_mut();
            let list = tiles[team.id as usize].get_or_insert_with(|| Seq::with_ordered(false));

            if damaged {
                // is now damaged, add to array
                list.add(build.clone());
            } else {
                // no longer damaged, remove
                list.remove_by(|b| same_build(b, &build));
            }

            build.set_was_damaged(damaged);
        }
    }

    /// `allBuildings(float x, float y, float range, Cons<Building> cons)`
    pub fn all_buildings(&self, x: f32, y: f32, range: f32, mut cons: impl FnMut(&Bld)) {
        let mut breturn: Vec<Bld> = Vec::new();
        let teams = self.active_teams.borrow().clone();
        for team in teams.iter() {
            let data = team.data();
            let tree = data.building_tree.borrow();
            let Some(buildings) = tree.as_ref() else { continue };
            buildings.intersect_each(x - range, y - range, range * 2.0, range * 2.0, &mut |b: &Bld| breturn.push(b.clone()));
        }

        for b in &breturn {
            if b.within_xy(x, y, range + b.hit_size() / 2.0) {
                cons(b);
            }
        }
    }

    /// `findEnemyTile(Team team, float x, float y, float range, BuildingPriorityf priority, Boolf<Building> pred)`
    pub fn find_enemy_tile_priority(
        &self,
        team: &'static Team,
        x: f32,
        y: f32,
        range: f32,
        priority: &BuildingPriorityf,
        pred: impl FnMut(&Bld) -> bool,
    ) -> Option<Bld> {
        self.find_enemy_tile_source(team, x, y, range, priority, pred, None)
    }

    /// `findEnemyTile(Team team, float x, float y, float range, BuildingPriorityf priority, Boolf<Building> pred, Team source)`
    #[allow(clippy::too_many_arguments)]
    pub fn find_enemy_tile_source(
        &self,
        team: &'static Team,
        x: f32,
        y: f32,
        range: f32,
        priority: &BuildingPriorityf,
        pred: impl FnMut(&Bld) -> bool,
        source: Option<&'static Team>,
    ) -> Option<Bld> {
        self.find_enemy_tile_source_opt(Some(team), x, y, range, priority, pred, source)
    }

    /// `findEnemyTile(...)` where the team may be `null` (every team is then an enemy).
    #[allow(clippy::too_many_arguments)]
    pub fn find_enemy_tile_source_opt(
        &self,
        team: Option<&'static Team>,
        x: f32,
        y: f32,
        range: f32,
        priority: &BuildingPriorityf,
        mut pred: impl FnMut(&Bld) -> bool,
        source: Option<&'static Team>,
    ) -> Option<Bld> {
        let mut target: Option<Bld> = None;
        let mut target_dist = 0.0;

        let teams = self.active_teams.borrow().clone();
        for enemy in teams.iter() {
            if team.is_some_and(|t| std::ptr::eq(*enemy, t)) || (std::ptr::eq(*enemy, Team::derelict()) && !Vars::state().rules.core_capture) {
                continue;
            }

            let candidate = self.find_tile_source(enemy, x, y, range, |b| pred(b) && b.is_discovered(team), true, source);
            let Some(candidate) = candidate else { continue };

            // if a block has the same priority, the closer one should be targeted
            let dist = candidate.dst_xy(x, y) - candidate.hit_size() / 2.0;
            let better = match &target {
                None => true,
                Some(t) => {
                    // if it is closer and is at least equal priority
                    (dist < target_dist && priority(&*candidate) >= priority(&**t))
                        // block has higher priority (so range doesn't matter)
                        || priority(&*candidate) > priority(&**t)
                }
            };
            if better {
                target = Some(candidate);
                target_dist = dist;
            }
        }

        target
    }

    /// `findEnemyTile(Team team, float x, float y, float range, Boolf<Building> pred)`
    pub fn find_enemy_tile(&self, team: &'static Team, x: f32, y: f32, range: f32, pred: impl FnMut(&Bld) -> bool) -> Option<Bld> {
        self.find_enemy_tile_priority(team, x, y, range, &UnitSorts::building_default(), pred)
    }

    /// `findTile(Team team, float x, float y, float range, Boolf<Building> pred)`
    pub fn find_tile(&self, team: &'static Team, x: f32, y: f32, range: f32, pred: impl FnMut(&Bld) -> bool) -> Option<Bld> {
        self.find_tile_priority(team, x, y, range, pred, false)
    }

    /// `findTile(Team team, float x, float y, float range, Boolf<Building> pred, boolean usePriority)`
    pub fn find_tile_priority(&self, team: &'static Team, x: f32, y: f32, range: f32, pred: impl FnMut(&Bld) -> bool, use_priority: bool) -> Option<Bld> {
        self.find_tile_source(team, x, y, range, pred, use_priority, None)
    }

    /// `findTile(Team team, float x, float y, float range, Boolf<Building> pred, boolean usePriority, Team source)`
    #[allow(clippy::too_many_arguments)]
    pub fn find_tile_source(
        &self,
        team: &'static Team,
        x: f32,
        y: f32,
        range: f32,
        mut pred: impl FnMut(&Bld) -> bool,
        use_priority: bool,
        source: Option<&'static Team>,
    ) -> Option<Bld> {
        let mut closest: Option<Bld> = None;
        let mut dst = 0.0;
        let data = team.data();
        let tree = data.building_tree.borrow();
        let buildings = tree.as_ref()?;

        let mut breturn: Seq<Bld> = Seq::new();
        let mut rect = Rect::default();
        rect.set_centered(x, y, range * 2.0);
        buildings.intersect_rect(&rect, &mut breturn);
        drop(tree);

        for next in breturn.iter() {
            if !pred(next) || (!source.is_some_and(|s| std::ptr::eq(next.team(), s)) && !next.block().targetable.get()) {
                continue;
            }

            let bdst = next.dst_xy(x, y) - next.hit_size() / 2.0;
            let take = bdst < range
                && match &closest {
                    None => true,
                    Some(c) => {
                        // this one is closer, and it is at least of equal priority
                        (bdst < dst && (!use_priority || c.block().priority.get() <= next.block().priority.get()))
                            // priority is used, and new block has higher priority regardless of range
                            || (use_priority && c.block().priority.get() < next.block().priority.get())
                    }
                };
            if take {
                dst = bdst;
                closest = Some(next.clone());
            }
        }

        closest
    }

    /// Find the closest ore block relative to a position.
    /// `findClosestOre(float xp, float yp, Item item)`
    pub fn find_closest_ore(&self, xp: f32, yp: f32, item: &'static Item) -> Option<Rc<Tile>> {
        self.find_closest_ore_in(&self.ores, xp, yp, item, true)
    }

    /// Find the closest ore wall relative to a position.
    /// `findClosestWallOre(float xp, float yp, Item item)`
    pub fn find_closest_wall_ore(&self, xp: f32, yp: f32, item: &'static Item) -> Option<Rc<Tile>> {
        // (stolen from foo's client :))))
        self.find_closest_ore_in(&self.wall_ores, xp, yp, item, false)
    }

    fn find_closest_ore_in(&self, table: &RefCell<Vec<Option<OreGrid>>>, xp: f32, yp: f32, item: &'static Item, floor: bool) -> Option<Rc<Tile>> {
        let id = item.id.get() as usize;
        let table = table.borrow();
        if id < table.len() {
            if let Some(grid) = &table[id] {
                let mut min_dst = 0.0;
                let mut closest: Option<Rc<Tile>> = None;
                for qx in 0..self.quad_width.get() as usize {
                    for qy in 0..self.quad_height.get() as usize {
                        let Some(arr) = &grid[qx][qy] else { continue };
                        if arr.size > 0 {
                            let tile = Vars::world().tile_pos(arr.first()).unwrap_or_else(|| panic!("NullPointerException: ore tile"));
                            let is_air = std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT);
                            if is_air == floor {
                                let dst = Mathf::dst2(xp, yp, tile.worldx(), tile.worldy());
                                if closest.is_none() || dst < min_dst {
                                    closest = Some(tile);
                                    min_dst = dst;
                                }
                            }
                        }
                    }
                }
                return closest;
            }
        }

        None
    }

    /// Find the closest ore block relative to a position.
    /// `findClosestOre(Unit unit, Item item)`
    pub fn find_closest_ore_unit(&self, unit: &dyn crate::gen_::Unitc, item: &'static Item) -> Option<Rc<Tile>> {
        self.find_closest_ore(unit.x(), unit.y(), item)
    }

    /// Find the closest ore block relative to a position.
    /// `findClosestWallOre(Unit unit, Item item)`
    pub fn find_closest_wall_ore_unit(&self, unit: &dyn crate::gen_::Unitc, item: &'static Item) -> Option<Rc<Tile>> {
        self.find_closest_wall_ore(unit.x(), unit.y(), item)
    }

    /// `process(Tile tile)` (private)
    fn process(&self, tile: &Rc<Tile>) {
        let team = tile.team();
        // only process entity changes with centered tiles
        if let Some(build) = tile.build() {
            if tile.is_center() {
                let data = team.data();

                let flags = tile.block().flags.borrow().array.clone();
                if !flags.is_empty() {
                    let mut fm = self.flag_map.borrow_mut();
                    for flag in flags {
                        fm[team.id as usize][flag.ordinal() as usize].add(build.clone());
                    }
                }

                // record in list of buildings
                data.buildings.borrow_mut().push(build.clone());
                let type_index = {
                    let mut types = data.building_types.borrow_mut();
                    let target_types = types.get_or_insert_with(tile.block().id.get() as i32, Vec::new);
                    target_types.push(build.clone());
                    target_types.len() as i32 - 1
                };

                // save indices for fast lookup
                build.set_indexer_build_index(data.buildings.borrow().len() as i32 - 1);
                build.set_indexer_build_type_index(type_index);

                // update the unit cap when new tile is registered
                data.unit_cap.set(data.unit_cap.get() + tile.block().unit_cap_modifier.get());

                {
                    let mut active = self.active_teams.borrow_mut();
                    if !active.iter().any(|t| std::ptr::eq(*t, team)) {
                        active.add(team);
                    }
                }

                let world = Vars::world();
                let mut bounds = Rect::default();
                bounds.set(0.0, 0.0, world.unit_width() as f32, world.unit_height() as f32);

                // insert the new tile into the quadtree for targeting
                if data.building_tree.borrow().is_none() {
                    *data.building_tree.borrow_mut() = Some(building_tree(bounds));
                }
                data.building_tree.borrow_mut().as_mut().unwrap().insert(build.clone());

                if tile.block().attacks.get() && tile.build().is_some_and(|b| b.as_ranged().is_some()) {
                    if data.turret_tree.borrow().is_none() {
                        *data.turret_tree.borrow_mut() = Some(turret_tree(bounds));
                    }

                    data.turret_tree.borrow_mut().as_mut().unwrap().insert(build.clone());
                }

                self.notify_health_changed(build.clone());
            }
        }

        if let Some(present) = &mut *self.blocks_present.borrow_mut() {
            if !tile.block().is_static() {
                present[tile.floor_id() as usize] = true;
                present[tile.overlay_id() as usize] = true;
            }
            // bounds checks only needed in very specific scenarios
            if (tile.block_id() as usize) < present.len() {
                present[tile.block_id() as usize] = true;
            }
        }
    }
}

fn drop_borrow<T>(_b: std::cell::RefMut<'_, T>) {}

trait CheckedNonNeg {
    fn checked_nonneg(self) -> Option<i32>;
}

impl CheckedNonNeg for i32 {
    fn checked_nonneg(self) -> Option<i32> {
        if self >= 0 { Some(self) } else { None }
    }
}
