// port of: Mindustry-160.8/core/src/mindustry/ai/Pathfinder.java

//! Port notes: **no pathfinding thread**. The Java class is a `Runnable` whose loop (`run()`) processes the task queue
//! and the flowfield frontiers every 16 ms (at most 8 ms per field) while the game is playing. The Rust port shares
//! everything on the main thread (`Rc`, `Cell`), so `run()`'s loop body is [`Pathfinder::update`], to be called by the
//! main loop (the weights a flowfield converges to are the same; only the timing differs). `start()`/`stop()` just
//! enable/disable it. The `Flowfield` subclasses `EnemyCoreField` and `PositionTarget` are [`FlowfieldKind`]. The static
//! `wwidth`/`wheight` are fields of the pathfinder. `PathCost` lambdas are compared by identity like Java (`Rc::ptr_eq`).

#![allow(non_upper_case_globals)]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::geom::geometry::{d4, d8, d8edge};
use arc_core::math::geom::position::Position;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::struct_::int_queue::IntQueue;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::util::time::Time;

use crate::core::world::World;
use crate::game::event_type::{ResetEvent, TileChangeEvent, TilePreChangeEvent, Trigger, WorldLoadEvent};
use crate::game::team::Team;
use crate::gen_::PathTile;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::meta::block_status::BlockStatus;
use crate::world::tile::Tile;

/// `PathTileStruct`: read by the struct generator (`gen_::PathTile`). Holds a copy of tile data for a specific tile position.
#[cfg(any())]
#[struct_]
struct PathTileStruct {
    /// scaled block health
    #[struct_field(8)]
    health: i32,
    /// team of block, if applicable (0 by default)
    #[struct_field(8)]
    team: i32,
    /// general solid state
    solid: bool,
    /// whether this block is a liquid that boats can move on
    liquid: bool,
    /// whether this block is solid for leg units that can move over some solid blocks
    leg_solid: bool,
    /// whether this block is near liquids
    near_liquid: bool,
    /// whether this block is near a solid floor tile
    near_ground: bool,
    /// whether this block is near a solid object
    near_solid: bool,
    /// whether this block is near a block that is solid for legged units
    near_leg_solid: bool,
    /// whether this block is deep / drownable
    deep: bool,
    /// whether the floor damages
    damages: bool,
    /// whether all tiles nearby are deep
    all_deep: bool,
    /// whether it is near deep water
    near_deep: bool,
    /// block teamPassable is true
    team_passable: bool,
}

const MAX_UPDATE: i64 = 8_000_000;
const NEVER_REFRESH: i32 = i32::MAX;
const REFRESH_INTERVAL_MS: i64 = 100;

pub const impassable: i32 = -1;

pub const fieldCore: i32 = 0;
pub const maxFields: usize = 10;

pub const costGround: i32 = 0;
pub const costLegs: i32 = 1;
pub const costNaval: i32 = 2;
pub const costNeoplasm: i32 = 3;
pub const costNone: i32 = 4;
pub const costHover: i32 = 5;
pub const maxCosts: usize = 8;

/// `PathCost`: `int getCost(int team, int tile)`
pub type PathCost = Rc<dyn Fn(i32, i32) -> i32>;

thread_local! {
    /// `costTypes`
    static COST_TYPES: Vec<PathCost> = vec![
        // ground
        Rc::new(|team: i32, tile: i32| {
            if PathTile::all_deep(tile) || ((PathTile::team(tile) == team && !PathTile::team_passable(tile)) || PathTile::team(tile) == 0) && PathTile::solid(tile) {
                impassable
            } else {
                1 + PathTile::health(tile) * 5
                    + (if PathTile::near_solid(tile) { 2 } else { 0 })
                    + (if PathTile::near_liquid(tile) { 6 } else { 0 })
                    + (if PathTile::deep(tile) { 6000 } else { 0 })
                    + (if PathTile::damages(tile) { 30 } else { 0 })
            }
        }),
        // legs
        Rc::new(|_team: i32, tile: i32| {
            if PathTile::leg_solid(tile) {
                impassable
            } else {
                // leg units can now drown
                1 + (if PathTile::deep(tile) { 6000 } else { 0 }) + (if PathTile::solid(tile) { 5 } else { 0 })
            }
        }),
        // water
        Rc::new(|team: i32, tile: i32| {
            (if !PathTile::liquid(tile) || (PathTile::solid(tile) && (PathTile::team(tile) == team || PathTile::team(tile) == 0)) {
                7000
            } else {
                1 + PathTile::health(tile) * 5
            }) + (if PathTile::near_ground(tile) || PathTile::near_solid(tile) { 14 } else { 0 })
                + (if PathTile::deep(tile) { 0 } else { 1 })
                + (if PathTile::damages(tile) { 35 } else { 0 })
        }),
        // neoplasm veins
        Rc::new(|_team: i32, tile: i32| {
            if PathTile::deep(tile) || (PathTile::team(tile) == 0 && PathTile::solid(tile)) {
                impassable
            } else {
                1 + PathTile::health(tile) * 3 + (if PathTile::near_solid(tile) { 2 } else { 0 }) + (if PathTile::near_liquid(tile) { 2 } else { 0 })
            }
        }),
        // none (flat cost)
        Rc::new(|_team: i32, _tile: i32| 1),
        // hover
        Rc::new(|team: i32, tile: i32| {
            if ((PathTile::team(tile) == team && !PathTile::team_passable(tile)) || PathTile::team(tile) == 0) && PathTile::solid(tile) {
                impassable
            } else {
                1 + PathTile::health(tile) * 5 + (if PathTile::near_solid(tile) { 2 } else { 0 })
            }
        }),
    ];
}

/// `costTypes.get(costType)`
pub fn cost_type(id: i32) -> PathCost {
    COST_TYPES.with(|c| c.get(id as usize).unwrap_or_else(|| panic!("IndexOutOfBoundsException: cost type {id}")).clone())
}

const RANDOM_TARGETS: [BlockFlag; 8] =
    [BlockFlag::storage, BlockFlag::generator, BlockFlag::launchPad, BlockFlag::factory, BlockFlag::repair, BlockFlag::battery, BlockFlag::reactor, BlockFlag::drill];

/// The kinds of flowfield (`Flowfield` subclasses).
pub enum FlowfieldKind {
    /// `EnemyCoreField`
    EnemyCore(RefCell<Rand>),
    /// `PositionTarget`
    Position(Rc<dyn Position>),
}

/// Data for a flow field to some set of destinations.
/// Concrete subclasses must specify a way to fetch costs and destinations.
pub struct Flowfield {
    pub kind: FlowfieldKind,
    /// Refresh rate in milliseconds. <= 0 to disable.
    pub refresh_rate: Cell<i32>,
    /// Team this path is for. Set before using.
    pub team: Cell<&'static Team>,
    /// Function for calculating path cost. Set before using.
    pub cost: RefCell<PathCost>,
    /// Whether there are valid weights in the complete array.
    pub has_complete: Cell<bool>,
    /// If true, this flow field needs updating. This flag is only set to false once the flow field finishes and the
    /// weights are copied over.
    pub dirty: Cell<bool>,
    /// costs of getting to a specific tile
    pub weights: RefCell<Vec<i32>>,
    /// search IDs of each position - the highest, most recent search is prioritized and overwritten
    pub searches: RefCell<Vec<i16>>,
    /// the last "complete" weights of this tilemap.
    pub complete_weights: RefCell<Vec<i32>>,
    /// Scaling factor. For example, resolution = 2 means tiles are twice as large.
    pub resolution: i32,
    pub width: i32,
    pub height: i32,
    /// search frontier, these are Pos objects
    pub frontier: RefCell<IntQueue>,
    /// all target positions; these positions have a cost of 0
    pub targets: RefCell<IntSeq>,
    /// current search ID
    pub search: Cell<i32>,
    /// last updated time
    pub last_update_time: Cell<i64>,
    /// whether this flow field is ready to be used
    pub initialized: Cell<bool>,
}

impl Flowfield {
    /// `Flowfield(int resolution)` (the world size is the pathfinder's cached one)
    pub fn new(kind: FlowfieldKind, resolution: i32, wwidth: i32, wheight: i32) -> Flowfield {
        Flowfield {
            kind,
            refresh_rate: Cell::new(0),
            team: Cell::new(Team::derelict()),
            cost: RefCell::new(cost_type(costGround)),
            has_complete: Cell::new(false),
            dirty: Cell::new(false),
            weights: RefCell::new(Vec::new()),
            searches: RefCell::new(Vec::new()),
            complete_weights: RefCell::new(Vec::new()),
            resolution,
            width: Mathf::ceil(wwidth as f32 / resolution as f32),
            height: Mathf::ceil(wheight as f32 / resolution as f32),
            frontier: RefCell::new(IntQueue::new()),
            targets: RefCell::new(IntSeq::new()),
            search: Cell::new(1),
            last_update_time: Cell::new(0),
            initialized: Cell::new(false),
        }
    }

    /// `EnemyCoreField()`
    pub fn enemy_core(wwidth: i32, wheight: i32) -> Flowfield {
        Self::new(FlowfieldKind::EnemyCore(RefCell::new(Rand::new())), 1, wwidth, wheight)
    }

    /// `PositionTarget(Position position)`
    pub fn position_target(position: Rc<dyn Position>, wwidth: i32, wheight: i32) -> Flowfield {
        let f = Self::new(FlowfieldKind::Position(position), 1, wwidth, wheight);
        f.refresh_rate.set(900);
        f
    }

    /// `setup()`
    pub fn setup(&self) {
        let length = (self.width * self.height) as usize;
        *self.weights.borrow_mut() = vec![0; length];
        *self.searches.borrow_mut() = vec![0; length];
        *self.complete_weights.borrow_mut() = vec![0; length];
        self.frontier.borrow_mut().ensure_capacity(length as i32 / 4);
        self.initialized.set(true);
    }

    /// `getCost(int[] tiles, int pos)`
    pub fn get_cost(&self, tiles: &[i32], pos: i32) -> i32 {
        (self.cost.borrow())(self.team.get().id, tiles[pos as usize])
    }

    /// `hasTargets()`
    pub fn has_targets(&self) -> bool {
        self.targets.borrow().size > 0
    }

    /// @return the next tile to travel to for this flowfield. Main thread only.
    /// `getNextTile(Tile from, boolean diagonals)`
    pub fn get_next_tile_diagonals(&self, from: &Rc<Tile>, diagonals: bool) -> Option<Rc<Tile>> {
        Vars::pathfinder().get_target_tile_diagonals(Some(from), self, diagonals)
    }

    /// `getNextTile(Tile from)`
    pub fn get_next_tile(&self, from: &Rc<Tile>) -> Option<Rc<Tile>> {
        Vars::pathfinder().get_target_tile(Some(from), self)
    }

    /// `getNextTile(Tile from, int unitAvoidanceId)`
    pub fn get_next_tile_avoid(&self, from: &Rc<Tile>, unit_avoidance_id: i32) -> Option<Rc<Tile>> {
        Vars::pathfinder().get_target_tile_avoid(Some(from), self, true, unit_avoidance_id)
    }

    /// `hasCompleteWeights()`
    pub fn has_complete_weights(&self) -> bool {
        self.has_complete.get() && !self.complete_weights.borrow().is_empty()
    }

    /// `updateTargetPositions()`
    pub fn update_target_positions(&self) {
        self.targets.borrow_mut().clear();
        let mut out = IntSeq::new();
        self.get_positions(&mut out);
        *self.targets.borrow_mut() = out;
    }

    /// @return whether this flow field should be refreshed after the current block update
    /// `needsRefresh()`
    pub fn needs_refresh(&self) -> bool {
        self.refresh_rate.get() == 0
    }

    /// `passable(int pos)`
    pub fn passable(&self, pos: i32) -> bool {
        let tiles = Vars::pathfinder().tiles.borrow();
        let amount = (self.cost.borrow())(self.team.get().id, tiles[pos as usize]);
        // edge case: naval reports costs of 6000+ for non-liquids, even though they are not technically passable
        amount != impassable && !(Rc::ptr_eq(&self.cost.borrow(), &cost_type(costNaval)) && amount >= 6000)
    }

    /// Gets targets to pathfind towards. This must run on the main thread.
    /// `getPositions(IntSeq out)`
    pub fn get_positions(&self, out: &mut IntSeq) {
        match &self.kind {
            FlowfieldKind::EnemyCore(rand) => {
                let state = Vars::state();
                let team = self.team.get();
                if state.rules.random_wave_ai && std::ptr::eq(team, state.rules.wave_team) {
                    // the Java seed adds `hashCode()` (the identity hash of the field) in non-wave modes: the address here
                    let mut rand = rand.borrow_mut();
                    rand.set_seed(if state.rules.waves { state.wave as i64 } else { (state.tick / 5400.0) as i32 as i64 + (self as *const Flowfield as usize as i32 as i64) });
                    // maximum amount of different target flag types they will attack
                    let mut max = 1;
                    let mut attempt = 0;
                    while attempt < 5 && max > 0 {
                        let flag = RANDOM_TARGETS[rand.random_int(RANDOM_TARGETS.len() as i32 - 1) as usize];
                        let targets = Vars::indexer().get_enemy(team, flag);
                        if !targets.is_empty() {
                            let mut any = false;
                            for other in targets.iter() {
                                if (other.items().as_ref().is_some_and(|i| i.any()) || other.status() != BlockStatus::noInput) && other.block().targetable.get() {
                                    out.add(other.tile().array());
                                    any = true;
                                }
                            }

                            if any {
                                max -= 1;
                            }
                        }
                        attempt += 1;
                    }
                }

                for other in Vars::indexer().get_enemy(team, BlockFlag::core).iter() {
                    out.add(other.tile().array());
                }

                // spawn points are also enemies.
                if state.rules.waves && std::ptr::eq(team, state.rules.default_team) {
                    for other in Vars::spawner().get_spawns().iter() {
                        out.add(other.array());
                    }
                }
            }
            FlowfieldKind::Position(position) => {
                out.add(Vars::world().pack_array(World::to_tile(position.get_x()), World::to_tile(position.get_y())));
            }
        }
    }
}

/// `Pathfinder`
pub struct Pathfinder {
    /// cached world size
    wwidth: Cell<i32>,
    wheight: Cell<i32>,
    /// tile data, see PathTileStruct - kept as a separate array for threading reasons
    pub(crate) tiles: RefCell<Vec<i32>>,
    /// maps team, cost, type to flow field
    cache: RefCell<Vec<Vec<Vec<Option<Rc<Flowfield>>>>>>,
    /// unordered array of path data for iteration only
    thread_list: RefCell<Vec<Rc<Flowfield>>>,
    main_list: RefCell<Vec<Rc<Flowfield>>>,
    /// handles task scheduling on the update "thread".
    queue: RefCell<VecDeque<Box<dyn FnOnce()>>>,
    /// whether the update loop runs (`thread != null`)
    started: Cell<bool>,
    tmp_array: RefCell<IntSeq>,
    needs_refresh: Cell<bool>,
    /// Last time flowfields were refreshed, for timestamp-based refresh interval.
    last_refresh_time: Cell<i64>,
}

impl Default for Pathfinder {
    fn default() -> Self {
        Self::new()
    }
}

impl Pathfinder {
    /// `Pathfinder()`: the listeners reach the pathfinder through `Vars.pathfinder`.
    pub fn new() -> Pathfinder {
        let p = Pathfinder {
            wwidth: Cell::new(0),
            wheight: Cell::new(0),
            tiles: RefCell::new(Vec::new()),
            cache: RefCell::new(Vec::new()),
            thread_list: RefCell::new(Vec::new()),
            main_list: RefCell::new(Vec::new()),
            queue: RefCell::new(VecDeque::new()),
            started: Cell::new(false),
            tmp_array: RefCell::new(IntSeq::new()),
            needs_refresh: Cell::new(false),
            last_refresh_time: Cell::new(0),
        };
        p.clear_cache();

        Events::on(|_: &WorldLoadEvent| {
            let pf = Vars::pathfinder();
            pf.stop();

            let world = Vars::world();
            // reset and update internal tile array
            *pf.tiles.borrow_mut() = vec![0; (world.width() * world.height()) as usize];
            pf.wwidth.set(world.width());
            pf.wheight.set(world.height());
            pf.thread_list.borrow_mut().clear();
            pf.main_list.borrow_mut().clear();
            pf.clear_cache();

            let n = pf.tiles.borrow().len();
            for i in 0..n {
                let tile = world.tiles().geti(i as i32).unwrap_or_else(|| panic!("NullPointerException: tile {i}"));
                let packed = pf.pack_tile(&tile);
                pf.tiles.borrow_mut()[i] = packed;
            }

            // don't bother setting up paths unless necessary
            let state = Vars::state();
            if state.rules.wave_team.needs_flow_field() && !Vars::net().client() {
                pf.preload_path(&pf.get_field(state.rules.wave_team, costGround, fieldCore));
                arc_core::util::log::Log::debug("Preloading ground enemy flowfield.", &[]);

                // preload water on naval maps
                if Vars::spawner().get_spawns().contains_by(|t| t.floor().is_liquid.get()) {
                    pf.preload_path(&pf.get_field(state.rules.wave_team, costNaval, fieldCore));
                    arc_core::util::log::Log::debug("Preloading naval enemy flowfield.", &[]);
                }
            }

            pf.start();
        });

        Events::on(|_: &ResetEvent| Vars::pathfinder().stop());

        Events::on(|event: &TileChangeEvent| {
            if Vars::state().is_editor() {
                return;
            }
            Vars::pathfinder().update_tile(&event.tile);
        });

        // remove nearSolid flag for tiles
        Events::on(|event: &TilePreChangeEvent| {
            if Vars::state().is_editor() {
                return;
            }

            let pf = Vars::pathfinder();
            let tile = &event.tile;

            if tile.solid() {
                for i in 0..4 {
                    if let Some(other) = tile.nearby_rot(i) {
                        // other tile needs to update its nearSolid to be false if it's not solid and this tile just got un-solidified
                        if !other.solid() {
                            let mut other_near_solid = false;
                            for j in 0..4 {
                                if other.nearby_rot(j).is_some_and(|n| n.solid()) {
                                    other_near_solid = true;
                                    break;
                                }
                            }

                            let arr = other.array() as usize;

                            // the other tile is no longer near solid, remove the solid bit
                            let mut tiles = pf.tiles.borrow_mut();
                            if !other_near_solid && tiles.len() > arr {
                                tiles[arr] &= !PathTile::bitMaskNearSolid;
                            }
                        }
                    }
                }
            }
        });

        Events::run(Trigger::afterGameUpdate, || {
            let pf = Vars::pathfinder();
            if !pf.needs_refresh.get() {
                return;
            }

            let now = Time::millis();
            if now - pf.last_refresh_time.get() < REFRESH_INTERVAL_MS {
                return;
            }
            pf.last_refresh_time.set(now);
            pf.needs_refresh.set(false);

            // can't iterate through array so use the map, which should not lead to problems
            let main_list = pf.main_list.borrow().clone();
            for path in main_list.iter() {
                // paths with a refresh rate should not be updated by tiles changing
                if path.needs_refresh() {
                    // TODO: this is super slow and forces a refresh for every tile changed!
                    path.update_target_positions();
                }
            }

            // mark every flow field as dirty, so it updates when it's done
            pf.post(|| {
                for data in Vars::pathfinder().thread_list.borrow().iter() {
                    data.dirty.set(true);
                }
            });
        });

        p
    }

    /// `clearCache()` (private)
    fn clear_cache(&self) {
        *self.cache.borrow_mut() = vec![vec![vec![None; maxFields]; maxCosts]; 256];
    }

    /// `queue.post(...)`
    fn post(&self, task: impl FnOnce() + 'static) {
        self.queue.borrow_mut().push_back(Box::new(task));
    }

    /// Packs a tile into its internal representation.
    /// `packTile(Tile tile)`
    pub fn pack_tile(&self, tile: &Rc<Tile>) -> i32 {
        let mut near_liquid = false;
        let mut near_solid = false;
        let mut near_leg_solid = false;
        let mut near_ground = false;
        let solid = tile.solid();
        let mut all_deep = tile.is_deep();
        let mut near_deep = all_deep;

        for i in 0..4 {
            if let Some(other) = tile.nearby_rot(i) {
                let floor = other.floor();
                let osolid = other.solid();
                let deep = other.is_deep();

                if floor.is_liquid.get() && deep {
                    near_liquid = true;
                }
                // TODO potentially strange behavior when teamPassable is false for other teams?
                if osolid && !other.block().team_passable.get() {
                    near_solid = true;
                }
                if !floor.is_liquid.get() {
                    near_ground = true;
                }

                if !deep {
                    all_deep = false;
                } else {
                    near_deep = true;
                }

                if other.leg_solid() {
                    near_leg_solid = true;
                }

                // other tile is now near solid
                let mut tiles = self.tiles.borrow_mut();
                if solid && !tile.block().team_passable.get() && (other.array() as usize) < tiles.len() {
                    tiles[other.array() as usize] |= PathTile::bitMaskNearSolid;
                }
            }
        }

        // check diagonals for allDeep
        if all_deep {
            for i in 0..4 {
                let other = tile.nearby_point(d8edge[i]);
                if other.is_some_and(|o| !o.is_deep()) {
                    all_deep = false;
                    break;
                }
            }
        }

        let tid = tile.get_team_id();
        let build = tile.build();
        PathTile::get(
            match &build {
                Some(b) if solid && (tile.block() as &dyn crate::ctype::content::ContentT).find_class::<CoreBlock>().is_none() => ((b.health() / 40.0) as i32).min(80),
                _ => 0,
            },
            // use teamid = 255 when core capture is enabled to mark out derelict structures
            if tid == 0 && build.is_some() && Vars::state().rules.core_capture { 255 } else { tid },
            solid,
            tile.floor().is_liquid.get() && !tile.block().solid.get(),
            tile.leg_solid(),
            near_liquid,
            near_ground,
            near_solid,
            near_leg_solid,
            tile.is_deep(),
            tile.floor().damages(),
            all_deep,
            near_deep,
            tile.block().team_passable.get(),
        )
    }

    /// `get(int x, int y)`
    pub fn get(&self, x: i32, y: i32) -> i32 {
        self.tiles.borrow()[(x + y * self.wwidth.get()) as usize]
    }

    /// Starts or restarts the pathfinding "thread".
    /// `start()` (private)
    fn start(&self) {
        self.stop();

        if Vars::net().client() {
            return;
        }

        self.started.set(true);
    }

    /// Stops the pathfinding "thread".
    /// `stop()` (private)
    fn stop(&self) {
        self.started.set(false);

        self.queue.borrow_mut().clear();
        self.needs_refresh.set(false);
    }

    /// Update a tile in the internal pathfinding grid.
    /// Causes a complete pathfinding recalculation. Main thread only.
    /// `updateTile(Tile tile)`
    pub fn update_tile(&self, tile: &Rc<Tile>) {
        if Vars::net().client() {
            return;
        }

        tile.get_linked_tiles(|t| {
            let pos = t.array() as usize;
            if pos < self.tiles.borrow().len() {
                let packed = self.pack_tile(&t);
                self.tiles.borrow_mut()[pos] = packed;
            }
        });

        if let Some(cp) = Vars::control_path_opt() {
            cp.update_tile(tile);
        }

        // queue a refresh sometime in the future
        self.needs_refresh.set(true);
    }

    /// One iteration of the pathfinding thread's loop (`run()`), without the sleep: to be called every frame.
    pub fn update(&self) {
        if !self.started.get() || Vars::net().client() {
            return;
        }

        if Vars::state().is_playing() {
            self.run_queue();

            // each update time (not total!) no longer than maxUpdate
            let list = self.thread_list.borrow().clone();
            for data in list.iter() {
                // if it's dirty and there is nothing to update, begin updating once more
                if data.dirty.get() && data.frontier.borrow().size() == 0 {
                    self.update_targets(data);
                    data.dirty.set(false);
                }

                // (a scripted run with a fixed clock finishes the work at each frame, whatever the speed of the computer)
                self.update_frontier(data, if Time::fixed_millis().is_some() { -1 } else { MAX_UPDATE });
            }
        }
    }

    /// `queue.run()`
    fn run_queue(&self) {
        loop {
            let task = self.queue.borrow_mut().pop_front();
            match task {
                Some(t) => t(),
                None => break,
            }
        }
    }

    /// `wwidth`
    pub fn wwidth(&self) -> i32 {
        self.wwidth.get()
    }

    /// `wheight`
    pub fn wheight(&self) -> i32 {
        self.wheight.get()
    }

    /// `getField(Team team, int costType, int fieldType)`
    pub fn get_field(&self, team: &'static Team, cost_type_id: i32, field_type: i32) -> Rc<Flowfield> {
        let (t, c, f) = (team.id as usize, cost_type_id as usize, field_type as usize);
        if self.cache.borrow()[t][c][f].is_none() {
            // `fieldTypes.get(fieldType).get()`: `EnemyCoreField::new`
            let field = Rc::new(match field_type {
                fieldCore => Flowfield::enemy_core(self.wwidth.get(), self.wheight.get()),
                _ => panic!("IndexOutOfBoundsException: field type {field_type}"),
            });
            field.team.set(team);
            *field.cost.borrow_mut() = cost_type(cost_type_id);
            field.targets.borrow_mut().clear();
            let mut positions = IntSeq::new();
            field.get_positions(&mut positions);
            *field.targets.borrow_mut() = positions;
            self.cache.borrow_mut()[t][c][f] = Some(field.clone());
            let queued = field.clone();
            self.post(move || Vars::pathfinder().register_path(&queued));
        }
        self.cache.borrow()[t][c][f].clone().unwrap()
    }

    /// Gets next tile to travel to. Main thread only.
    /// `getTargetTile(Tile tile, Flowfield path)`
    pub fn get_target_tile(&self, tile: Option<&Rc<Tile>>, path: &Flowfield) -> Option<Rc<Tile>> {
        self.get_target_tile_diagonals(tile, path, true)
    }

    /// `getTargetTile(Tile tile, Flowfield path, boolean diagonals)`
    pub fn get_target_tile_diagonals(&self, tile: Option<&Rc<Tile>>, path: &Flowfield, diagonals: bool) -> Option<Rc<Tile>> {
        self.get_target_tile_avoid(tile, path, diagonals, 0)
    }

    /// `getTargetTile(Tile tile, Flowfield path, boolean diagonals, int avoidanceId)`
    pub fn get_target_tile_avoid(&self, tile: Option<&Rc<Tile>>, path: &Flowfield, diagonals: bool, avoidance_id: i32) -> Option<Rc<Tile>> {
        let tile = tile?;

        // uninitialized flowfields are not applicable
        // also ignore paths with no targets, there is no destination
        if !path.initialized.get() || path.targets.borrow().size == 0 {
            return Some(tile.clone());
        }

        // if refresh rate is positive, queue a refresh
        if path.refresh_rate.get() > 0
            && path.refresh_rate.get() != NEVER_REFRESH
            && Time::time_since_millis(path.last_update_time.get()) > path.refresh_rate.get() as i64
            && path.frontier.borrow().size() == 0
        {
            path.last_update_time.set(Time::millis());
            self.tmp_array.borrow_mut().clear();
            let mut tmp = IntSeq::new();
            path.get_positions(&mut tmp);
            *self.tmp_array.borrow_mut() = tmp;

            path.update_target_positions();
            // queue an update
            let queued = self.find_registered(path);
            if let Some(p) = queued {
                self.post(move || Vars::pathfinder().update_targets(&p));
            }
        }

        // use complete weights if possible; these contain a complete flow field that is not being updated
        let values = if path.has_complete.get() { path.complete_weights.borrow() } else { path.weights.borrow() };
        let res = path.resolution;
        let ww = path.width;

        let apos = tile.x.get() as i32 / res + tile.y.get() as i32 / res * ww;
        let value = values[apos as usize];

        let points: &[arc_core::math::geom::point2::Point2] = if diagonals { &d8 } else { &d4 };

        let avoid = if avoidance_id <= 0 { None } else { Vars::avoidance().get_avoidance() };
        let avoid = avoid.as_ref().map(|a| a.borrow());

        let mut current: Option<Rc<Tile>> = None;
        let mut tl = 0;
        let world = Vars::world();
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        for point in points {
            let dx = tx + point.x * res;
            let dy = ty + point.y * res;

            let Some(other) = world.tile(dx, dy) else { continue };

            let packed = dx / res + dy / res * ww;
            let avoidance = match &avoid {
                None => 0,
                Some(a) => i32::from(a[packed as usize] > i32::MAX - avoidance_id),
            };

            let cost = values[packed as usize] + avoidance;

            if cost < value
                && avoidance == 0
                && (current.is_none() || cost < tl)
                && path.passable(packed)
                // diagonal corner trap
                && !(point.x != 0 && point.y != 0 && (!path.passable((tx + point.x) / res + ty / res * ww) || !path.passable(tx / res + (ty + point.y) / res * ww)))
            {
                current = Some(other);
                tl = cost;
            }
        }

        let ground = Rc::ptr_eq(&path.cost.borrow(), &cost_type(costGround));
        match current {
            None => Some(tile.clone()),
            Some(c) => {
                if tl == impassable || (ground && c.dangerous() && !tile.dangerous()) {
                    Some(tile.clone())
                } else {
                    Some(c)
                }
            }
        }
    }

    /// the cached shared handle of a flowfield (the thread-safe Java code passes the object itself)
    fn find_registered(&self, path: &Flowfield) -> Option<Rc<Flowfield>> {
        self.main_list.borrow().iter().find(|p| std::ptr::eq(&***p, path)).cloned().or_else(|| self.thread_list.borrow().iter().find(|p| std::ptr::eq(&***p, path)).cloned())
    }

    /// Increments the search and sets up flow sources. Does not change the frontier.
    /// `updateTargets(Flowfield path)` (private)
    fn update_targets(&self, path: &Rc<Flowfield>) {
        // increment search, but do not clear the frontier
        path.search.set(path.search.get() + 1);

        // search overflow; reset everything.
        if path.search.get() >= i16::MAX as i32 {
            path.searches.borrow_mut().fill(0);
            path.search.set(1);
        }

        // add targets
        let targets = path.targets.borrow().clone();
        for i in 0..targets.size {
            let pos = targets.get(i);
            if pos as usize >= path.weights.borrow().len() {
                continue;
            }
            path.weights.borrow_mut()[pos as usize] = 0;
            path.searches.borrow_mut()[pos as usize] = path.search.get() as i16;
            path.frontier.borrow_mut().add_first(pos);
        }
    }

    /// `preloadPath(Flowfield path)` (private)
    fn preload_path(&self, path: &Rc<Flowfield>) {
        path.update_target_positions();
        self.register_path(path);
        self.update_frontier(path, -1);
    }

    /// Created a new flowfield that aims to get to a certain target for a certain team.
    /// Pathfinding thread only.
    /// `registerPath(Flowfield path)` (private)
    fn register_path(&self, path: &Rc<Flowfield>) {
        path.last_update_time.set(Time::millis());
        path.setup();

        self.thread_list.borrow_mut().push(path.clone());
        // add to main thread's list of paths
        self.main_list.borrow_mut().push(path.clone());

        // fill with impassables by default
        path.weights.borrow_mut().fill(impassable);

        // add targets
        let targets = path.targets.borrow().clone();
        for i in 0..targets.size {
            let pos = targets.get(i);
            path.weights.borrow_mut()[pos as usize] = 0;
            path.frontier.borrow_mut().add_first(pos);
        }
    }

    /// Update the frontier for a path. Pathfinding thread only.
    /// `updateFrontier(Flowfield path, long nsToRun)` (private)
    fn update_frontier(&self, path: &Rc<Flowfield>, ns_to_run: i64) {
        let had_any = path.frontier.borrow().size() > 0;

        let start = Time::nanos();
        let mut counter = 0;
        let (w, h) = (path.width, path.height);

        while path.frontier.borrow().size() > 0 {
            let tile = path.frontier.borrow_mut().remove_last();
            if path.weights.borrow().is_empty() {
                // something went horribly wrong, bail
                return;
            }
            let cost = path.weights.borrow()[tile as usize];

            // pathfinding overflowed for some reason, time to bail. the next block update will handle this, hopefully
            if path.frontier.borrow().size() >= w * h {
                path.frontier.borrow_mut().clear();
                return;
            }

            if cost != impassable {
                for point in d4.iter() {
                    let dx = (tile % w) + point.x;
                    let dy = (tile / w) + point.y;

                    if dx < 0 || dy < 0 || dx >= w || dy >= h {
                        continue;
                    }

                    let new_pos = dx + dy * w;
                    let other_cost = path.get_cost(&self.tiles.borrow(), new_pos);

                    let better = (path.weights.borrow()[new_pos as usize] > cost + other_cost) || ((path.searches.borrow()[new_pos as usize] as i32) < path.search.get());
                    if better && other_cost != impassable {
                        path.frontier.borrow_mut().add_first(new_pos);
                        path.weights.borrow_mut()[new_pos as usize] = cost + other_cost;
                        path.searches.borrow_mut()[new_pos as usize] = path.search.get() as i16;
                    }
                }
            }

            // every N iterations, check the time spent - this prevents extra calls to nano time, which itself is slow
            if ns_to_run >= 0 {
                let c = counter;
                counter += 1;
                if c >= 200 {
                    counter = 0;
                    if Time::time_since_nanos(start) >= ns_to_run {
                        return;
                    }
                }
            }
        }

        // there WERE some things in the frontier, but now they are gone, so the path is done; copy over latest data
        if had_any && path.frontier.borrow().size() == 0 {
            let src = path.weights.borrow().clone();
            path.complete_weights.borrow_mut()[..src.len()].copy_from_slice(&src);
            path.has_complete.set(true);
        }
    }
}
