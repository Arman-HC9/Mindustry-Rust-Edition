// port of: Mindustry-160.8/core/src/mindustry/ai/ControlPathfinder.java

// Deviations: Java runs the cluster/flowfield work on a daemon thread ("Control Pathfinder", 30 updates per second, tasks posted
// through a `TaskQueue`). The Rust world statics belong to the main thread, so `update()` is that thread's loop body, called from
// `Logic.update` and throttled to the same 30 updates per second; the posted tasks run at its beginning (same order, same results).
// `PathfindResult` is returned by value instead of a shared static.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::math::geom::geometry;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::struct_::int_int_map::IntIntMap;
use arc_core::struct_::int_map::IntMap;
use arc_core::struct_::int_queue::IntQueue;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::long_map::LongMap;
use arc_core::util::time::Time;

use crate::ai::pathfind_queue::PathfindQueue;
use crate::ai::pathfinder::{impassable, PathCost};
use crate::content::fx::Fx;
use crate::core::world::World;
use crate::game::event_type::{ResetEvent, TileChangeEvent, Trigger, WorldLoadEvent};
use crate::game::team::Team;
use crate::gen_::{PathTile, Unitc};
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::vars::Vars;
use crate::world::tile::Tile;

const WALL_IMPASSABLE_CAP: i32 = 1_000_000;
const SOLID_CAP: i32 = 7000;

pub const costIdGround: i32 = 0;
pub const costIdHover: i32 = 1;
pub const costIdLegs: i32 = 2;
pub const costIdNaval: i32 = 3;

const MAX_UPDATE: i64 = 12_000_000; // Time.millisToNanos(12)
const UPDATE_STEP_INTERVAL: i32 = 200;
const UPDATE_FPS: i64 = 30;
const UPDATE_INTERVAL: i64 = 1000 / UPDATE_FPS;
const INVALIDATE_CHECK_INTERVAL: i64 = 1000;

pub const clusterSize: i32 = 12;

const OFFSETS: [i32; 8] = [
    1, 0, // right: bottom to top
    0, 1, // top: left to right
    0, 0, // left: bottom to top
    0, 0, // bottom: left to right
];

const MOVE_DIRS: [i32; 8] = [0, 1, 1, 0, 0, 1, 1, 0];

const NEXT_OFFSETS: [i32; 8] = [1, 0, 0, 1, -1, 0, 0, -1];

fn cost_ground_fn(team: i32, tile: i32) -> i32 {
    // deep is impassable
    if PathTile::all_deep(tile) {
        return impassable;
    }
    // impassable same-team or neutral block
    if PathTile::solid(tile) && ((PathTile::team(tile) == team && !PathTile::team_passable(tile)) || PathTile::team(tile) == 0) {
        return impassable;
    }
    // impassable synthetic enemy block
    (if (PathTile::team(tile) != team && PathTile::team(tile) != 0) && PathTile::solid(tile) { WALL_IMPASSABLE_CAP } else { 0 })
        + 1
        + (if PathTile::near_solid(tile) { 6 } else { 0 })
        + (if PathTile::near_liquid(tile) { 8 } else { 0 })
        + (if PathTile::deep(tile) { 6000 } else { 0 })
        + (if PathTile::damages(tile) { 50 } else { 0 })
}

// same as ground but ignores liquids/deep stuff
fn cost_hover_fn(team: i32, tile: i32) -> i32 {
    // impassable same-team or neutral block
    if PathTile::solid(tile) && ((PathTile::team(tile) == team && !PathTile::team_passable(tile)) || PathTile::team(tile) == 0) {
        return impassable;
    }
    // impassable synthetic enemy block
    (if (PathTile::team(tile) != team && PathTile::team(tile) != 0) && PathTile::solid(tile) { WALL_IMPASSABLE_CAP } else { 0 })
        + 1
        + (if PathTile::near_solid(tile) { 6 } else { 0 })
}

fn cost_legs_fn(_team: i32, tile: i32) -> i32 {
    if PathTile::leg_solid(tile) {
        impassable
    } else {
        1 + (if PathTile::near_deep(tile) { 8 } else { 0 }) + (if PathTile::deep(tile) { 6000 } else { 0 }) + (if PathTile::near_leg_solid(tile) { 3 } else { 0 })
    }
}

fn cost_naval_fn(team: i32, tile: i32) -> i32 {
    // impassable same-team neutral block, or non-liquid
    if PathTile::solid(tile) && ((PathTile::team(tile) == team && !PathTile::team_passable(tile)) || PathTile::team(tile) == 0) {
        return impassable;
    }
    (if !PathTile::liquid(tile) { 6000 } else { 1 })
        // impassable synthetic enemy block
        + (if (PathTile::team(tile) != team && PathTile::team(tile) != 0) && PathTile::solid(tile) { WALL_IMPASSABLE_CAP } else { 0 })
        + (if PathTile::near_ground(tile) || PathTile::near_solid(tile) { 6 } else { 0 })
}

/// `Seq.remove(Object)` of an unordered `Seq`: the last element takes the free place.
fn remove_unordered<T>(list: &mut Vec<Rc<T>>, item: &Rc<T>) {
    if let Some(i) = list.iter().position(|o| Rc::ptr_eq(o, item)) {
        list.swap_remove(i);
    }
}

thread_local! {
    /// `costTypes`: ground, hover, legs, naval
    static COST_TYPES: Vec<PathCost> = vec![Rc::new(cost_ground_fn), Rc::new(cost_hover_fn), Rc::new(cost_legs_fn), Rc::new(cost_naval_fn)];
}

/// `costTypes.get(id)`
pub fn cost_type(id: i32) -> PathCost {
    COST_TYPES.with(|c| c[id as usize].clone())
}

/// `costTypes.indexOf(cost)` (identity)
pub fn cost_type_index(cost: &PathCost) -> i32 {
    COST_TYPES.with(|c| c.iter().position(|x| Rc::ptr_eq(x, cost)).map_or(-1, |i| i as i32))
}

/// `FieldIndex.get(pos, costId, team)`
fn field_index(pos: i32, cost_id: i32, team: i32) -> i64 {
    ((pos as u32 as i64) << 16) | ((cost_id as i64 & 0xff) << 8) | (team as i64 & 0xff)
}

/// `IntraEdge.get(dir, portal, cost)`
fn intra_edge(dir: i32, portal: i32, cost: f32) -> i64 {
    ((dir as i64 & 0xff) << 40) | ((portal as i64 & 0xff) << 32) | cost.to_bits() as i64
}

fn intra_edge_dir(e: i64) -> i32 {
    ((e >> 40) & 0xff) as i32
}

fn intra_edge_portal(e: i64) -> i32 {
    ((e >> 32) & 0xff) as i32
}

fn intra_edge_cost(e: i64) -> f32 {
    f32::from_bits(e as u32)
}

/// `NodeIndex.get(cluster, dir, portal)`
fn node_index(cluster: i32, dir: i32, portal: i32) -> i32 {
    (cluster << 10) | ((dir & 3) << 8) | (portal & 0xff)
}

fn node_cluster(n: i32) -> i32 {
    ((n as u32) >> 10) as i32
}

fn node_dir(n: i32) -> i32 {
    (n >> 8) & 3
}

fn node_portal(n: i32) -> i32 {
    n & 0xff
}

type PortalList = Rc<RefCell<Vec<i32>>>;

/// `Cluster`
#[derive(Default)]
struct Cluster {
    portals: [Option<PortalList>; 4],
    /// maps rotation + index of portal to list of IntraEdge objects
    portal_connections: [Option<Vec<Option<Vec<i64>>>>; 4],
}

type ClusterRef = Rc<RefCell<Cluster>>;

/// `PathRequest`: path requests are per-unit
pub struct PathRequest {
    unit: Rc<dyn Unitc>,
    destination: i32,
    team: i32,
    cost_id: i32,
    /// resulting path of nodes
    result_path: RefCell<Vec<i32>>,
    /// node index -> total cost
    costs: RefCell<Option<IntFloatMap>>,
    /// node index (NodeIndex struct) -> node it came from
    came_from: RefCell<Option<IntIntMap>>,
    /// frontier for A*
    frontier: RefCell<Option<PathfindQueue>>,
    // main thread only!
    last_update_id: Cell<i64>,
    last_recompute_time: Cell<i64>,
    not_found: Cell<bool>,
    invalidated: Cell<bool>,
    /// old field assigned before everything was recomputed
    old_cache: RefCell<Option<Rc<FieldCache>>>,
    last_raycast_result: Cell<bool>,
    last_raycast_tile: Cell<i32>,
    last_world_update: Cell<i32>,
    last_tile: Cell<i32>,
    last_target_tile: RefCell<Option<Rc<Tile>>>,
}

impl PathRequest {
    fn new(unit: Rc<dyn Unitc>, team: i32, cost_id: i32, destination: i32) -> PathRequest {
        PathRequest {
            unit,
            destination,
            team,
            cost_id,
            result_path: RefCell::new(Vec::new()),
            costs: RefCell::new(Some(IntFloatMap::new())),
            came_from: RefCell::new(Some(IntIntMap::new())),
            frontier: RefCell::new(Some(PathfindQueue::new())),
            last_update_id: Cell::new(Vars::state().update_id),
            last_recompute_time: Cell::new(0),
            not_found: Cell::new(false),
            invalidated: Cell::new(false),
            old_cache: RefCell::new(None),
            last_raycast_result: Cell::new(false),
            last_raycast_tile: Cell::new(0),
            last_world_update: Cell::new(0),
            last_tile: Cell::new(0),
            last_target_tile: RefCell::new(None),
        }
    }
}

/// `FieldCache`
pub struct FieldCache {
    cost: PathCost,
    cost_id: i32,
    team: i32,
    goal_pos: i32,
    /// frontier for flow fields
    frontier: RefCell<IntQueue>,
    /// maps cluster index to field weights; 0 means uninitialized
    fields: RefCell<IntMap<Vec<i32>>>,
    /// packed (goalPos | costId | team) long key to use in the global fields map
    map_key: i64,
    // main thread only!
    last_update_id: Cell<i64>,
}

impl FieldCache {
    fn new(cost: PathCost, cost_id: i32, team: i32, goal_pos: i32) -> FieldCache {
        FieldCache {
            cost,
            cost_id,
            team,
            goal_pos,
            frontier: RefCell::new(IntQueue::new()),
            fields: RefCell::new(IntMap::new()),
            map_key: field_index(goal_pos, cost_id, team),
            last_update_id: Cell::new(Vars::state().update_id),
        }
    }
}

/// `ControlPathfinder.PathfindResult`
pub struct PathfindResult {
    /// If true, the request cannot be satisfied.
    pub unreachable: bool,
    /// If true, the request is ready to execute.
    pub move_: bool,
    /// If move is true, this is the next tile to move on. Don't use this unless you know what you are doing.
    pub next: Option<Rc<Tile>>,
    /// Destination vector. Only valid if move is true.
    pub dest: Vec2,
}

impl PathfindResult {
    fn new() -> PathfindResult {
        PathfindResult { unreachable: false, move_: false, next: None, dest: Vec2::default() }
    }
}

type Task = Box<dyn FnOnce(&ControlPathfinder)>;

thread_local! {
    static INITIALIZED: Cell<bool> = const { Cell::new(false) };
    static SHOW_DEBUG: Cell<bool> = const { Cell::new(false) };
}

/// `ControlPathfinder`
pub struct ControlPathfinder {
    /// maps team -> pathCost -> flattened array of clusters in 2D
    clusters: RefCell<Vec<Option<Vec<Option<Vec<Option<ClusterRef>>>>>>>,
    cwidth: i32,
    cheight: i32,
    /// temporarily used for resolving connections for intra-edges
    used_edges: RefCell<IntSet>,
    /// tasks to run on the pathfinding "thread"
    queue: RefCell<VecDeque<Task>>,
    /// individual requests based on unit (keyed by entity id) - MAIN THREAD ONLY
    unit_requests: RefCell<IntMap<Rc<PathRequest>>>,
    thread_path_requests: RefCell<Vec<Rc<PathRequest>>>,
    /// maps position in world in (x + y * width format) | path type | team to a cache of flow fields
    fields: RefCell<LongMap<Rc<FieldCache>>>,
    field_list: RefCell<Vec<Rc<FieldCache>>>,
    // these are for inner edge A* (temporary!)
    inner_costs: RefCell<IntFloatMap>,
    inner_frontier: RefCell<PathfindQueue>,
    clusters_to_update: RefCell<IntSet>,
    clusters_to_inner_update: RefCell<IntSet>,
    /// requests that should be recomputed
    invalid_requests: RefCell<Vec<Rc<PathRequest>>>,
    /// requests to recompute after checking for invalid ones. a set, as invalid requests with the same destination all add each other
    requests_to_recalculate: RefCell<Vec<Rc<PathRequest>>>,
    /// whether the pathfinding loop runs (`thread != null`)
    started: Cell<bool>,
    /// If true, this pathfinder is no longer relevant (stopped) and its errors can be ignored.
    invalidated: Cell<bool>,
    last_invalid_check: Cell<i64>,
    last_run: Cell<i64>,
}

fn ww() -> i32 {
    Vars::pathfinder().wwidth()
}

fn wh() -> i32 {
    Vars::pathfinder().wheight()
}

fn push_unique(list: &mut Vec<Rc<PathRequest>>, r: &Rc<PathRequest>) {
    if !list.iter().any(|x| Rc::ptr_eq(x, r)) {
        list.push(r.clone());
    }
}

impl ControlPathfinder {
    /// The state of the pathfinding, for the scripted comparisons (`ui_tour`).
    pub(crate) fn describe(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for f in self.fields.borrow().values() {
            let mut clusters: Vec<String> = f.fields.borrow().entries().map(|(k, w)| format!("{k}:{:x}", w.iter().fold(0i64, |h, x| h.wrapping_mul(31).wrapping_add(*x as i64)) & 0xffff_ffff)).collect();
            clusters.sort();
            lines.push(format!("path field {} goal={} frontier={} clusters={}", f.map_key, f.goal_pos, f.frontier.borrow().size(), clusters.join("|")));
        }
        for r in self.unit_requests.borrow().values() {
            let path: Vec<String> = r.result_path.borrow().iter().map(|x| x.to_string()).collect();
            lines.push(format!(
                "path request {} {} to={} path={} tile={} target={} old={} notFound={} invalid={} ray={}",
                r.unit.type_().mappable.name,
                r.unit.id(),
                r.destination,
                path.join(","),
                r.last_tile.get(),
                r.last_target_tile.borrow().as_ref().map_or("null".to_string(), |t| format!("{},{}", t.x.get(), t.y.get())),
                r.old_cache.borrow().as_ref().map_or("null".to_string(), |c| c.map_key.to_string()),
                r.not_found.get(),
                r.invalidated.get(),
                r.last_raycast_result.get()
            ));
        }
        lines.sort();
        lines
    }

    /// `ControlPathfinder()`
    pub fn new() -> ControlPathfinder {
        Self::check_events();
        let world = Vars::world();
        ControlPathfinder {
            clusters: RefCell::new((0..256).map(|_| None).collect()),
            cwidth: Mathf::ceil(world.width() as f32 / clusterSize as f32),
            cheight: Mathf::ceil(world.height() as f32 / clusterSize as f32),
            used_edges: RefCell::new(IntSet::new()),
            queue: RefCell::new(VecDeque::new()),
            unit_requests: RefCell::new(IntMap::new()),
            thread_path_requests: RefCell::new(Vec::new()),
            fields: RefCell::new(LongMap::new()),
            field_list: RefCell::new(Vec::new()),
            inner_costs: RefCell::new(IntFloatMap::new()),
            inner_frontier: RefCell::new(PathfindQueue::new()),
            clusters_to_update: RefCell::new(IntSet::new()),
            clusters_to_inner_update: RefCell::new(IntSet::new()),
            invalid_requests: RefCell::new(Vec::new()),
            requests_to_recalculate: RefCell::new(Vec::new()),
            started: Cell::new(false),
            invalidated: Cell::new(false),
            last_invalid_check: Cell::new(0),
            last_run: Cell::new(0),
        }
    }

    /// this method is not run in a static initializer because it must only happen after Pathfinder registers its events, which means it should happen in the ControlPathfinder constructor
    fn check_events() {
        if INITIALIZED.with(|i| i.replace(true)) {
            return;
        }

        Events::on(|_: &ResetEvent| Vars::control_path().stop());

        Events::on(|_: &WorldLoadEvent| {
            Vars::control_path().stop();
            // create a new pathfinder to avoid contaminating the new pathfinding state with the old thread, which may still be running
            Vars::set_control_path(ControlPathfinder::new());
            Vars::control_path().start();
        });

        Events::on(|e: &TileChangeEvent| {
            Vars::control_path().update_tile(&e.tile);
        });

        // invalidate paths
        Events::run(Trigger::update, || {
            let cp = Vars::control_path();
            let update_id = Vars::state().update_id;

            let stale: Vec<(i32, Rc<PathRequest>)> = cp
                .unit_requests
                .borrow()
                .entries()
                .filter(|(_, req)| req.last_update_id.get() <= update_id - 10 || !req.unit.is_added())
                .map(|(k, r)| (k, r.clone()))
                .collect();
            for (key, req) in stale {
                // skipped N update -> drop it
                req.invalidated.set(true);
                remove_unordered(&mut cp.thread_path_requests.borrow_mut(), &req);
                cp.unit_requests.borrow_mut().remove(key);
            }

            let stale_fields: Vec<Rc<FieldCache>> = cp.field_list.borrow().iter().filter(|f| f.last_update_id.get() <= update_id - 30).cloned().collect();
            for field in stale_fields {
                // skipped N update -> drop it
                cp.fields.borrow_mut().remove(field.map_key);
                remove_unordered(&mut cp.field_list.borrow_mut(), &field);
            }
        });

        if Self::show_debug() {
            Events::run(Trigger::draw, || {
                Draw::draw(Layer::overlayUI, Rc::new(Self::draw_debug));

                Draw::reset();
            });
        }
    }

    /// `showDebug`
    pub fn show_debug() -> bool {
        SHOW_DEBUG.with(|s| s.get())
    }

    /// `showDebug = value`: set it before the game is loaded, the view is registered with the other events.
    pub fn set_show_debug(value: bool) {
        SHOW_DEBUG.with(|s| s.set(value));
    }

    /// `portalToVec(Cluster cluster, int cx, int cy, int direction, int portalIndex, Vec2 out)`
    fn portal_to_vec(cluster: &Cluster, cx: i32, cy: i32, direction: i32, portal_index: usize) -> Option<Vec2> {
        let pos = *cluster.portals[direction as usize].as_ref()?.borrow().get(portal_index)?;
        let (from, to) = (Point2::x_of(pos) as i32, Point2::y_of(pos) as i32);
        let d = (direction * 2) as usize;
        let average = (from + to) as f32 / 2.0;
        let axis = |i: usize, c: i32| {
            (MOVE_DIRS[d + i] as f32 * average + (c * clusterSize + OFFSETS[d + i] * (clusterSize - 1)) as f32 + NEXT_OFFSETS[d + i] as f32 / 2.0) * Vars::tilesize as f32
        };
        Some(Vec2::new(axis(0, cx), axis(1, cy)))
    }

    /// the drawing of `showDebug`: the clusters with their portals, then the flow fields
    fn draw_debug() {
        let cp = Vars::control_path();
        let team = Vars::player().team().id as usize;
        let cost = 0;
        let ts = Vars::tilesize as f32;

        Lines::stroke(1.0);

        let clusters = cp.clusters.borrow();
        if let Some(clusters) = clusters.get(team).and_then(|t| t.as_ref()).and_then(|t| t.get(cost)).and_then(|c| c.as_ref()) {
            for cx in 0..cp.cwidth {
                for cy in 0..cp.cheight {
                    let Some(cluster) = &clusters[(cy * cp.cwidth + cx) as usize] else { continue };
                    let cluster = cluster.borrow();
                    Draw::color_c(&Color::gray);
                    Lines::stroke(1.0);

                    let size = clusterSize as f32 * ts;
                    Lines::rect(cx as f32 * size - ts / 2.0, cy as f32 * size - ts / 2.0, size, size);

                    for d in 0..4 {
                        let Some(portals) = &cluster.portals[d as usize] else { continue };
                        let portals = portals.borrow().clone();

                        for (i, pos) in portals.iter().enumerate() {
                            let (from, to) = (Point2::x_of(*pos) as i32, Point2::y_of(*pos) as i32);
                            let (width, height) = (ts * ((from - to).abs() + 1) as f32, ts);

                            let Some(v1) = Self::portal_to_vec(&cluster, cx, cy, d, i) else { continue };

                            Draw::color_c(&Color::brown);
                            Lines::ellipse_sides(30, v1.x, v1.y, width / 2.0, height / 2.0, d as f32 * 90.0 - 90.0);

                            let connections = cluster.portal_connections[d as usize].as_ref().and_then(|c| c.get(i)).and_then(|c| c.as_ref());
                            if let Some(connections) = connections {
                                Draw::color_c(&Color::forest);
                                for con in connections {
                                    if let Some(v2) = Self::portal_to_vec(&cluster, cx, cy, intra_edge_dir(*con), intra_edge_portal(*con) as usize) {
                                        Lines::line(v1.x, v1.y, v2.x, v2.y);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let input = Core::input();
        let (mx, my) = (World::to_tile(input.mouse_world_x()), World::to_tile(input.mouse_world_y()));
        for fields in cp.field_list.borrow().iter() {
            let mut hover_value = -100;
            for (key, weights) in fields.fields.borrow().entries() {
                let (cx, cy) = (key % cp.cwidth, key / cp.cwidth);
                for y in 0..clusterSize {
                    for x in 0..clusterSize {
                        let value = weights[(x + y * clusterSize) as usize];
                        let mut color = Color { a: 1.0, ..Color::default() };
                        color.from_hsv(value as f32 * 3.0, 1.0, 1.0);
                        Lines::stroke_color(0.8, &color);
                        Draw::alpha(0.5);
                        let (tx, ty) = (x + cx * clusterSize, y + cy * clusterSize);
                        Fill::square(tx as f32 * ts, ty as f32 * ts, ts / 2.0);
                        if mx == tx && my == ty {
                            hover_value = value;
                        }
                    }
                }
            }
            if hover_value > -100 {
                let cost = (fields.cost)(Team::sharded().id, Vars::pathfinder().get(mx, my));
                Drawf::text_color(&format!("{hover_value} / {cost}"), input.mouse_world_x(), input.mouse_world_y(), &Color::white);
            }
        }
    }

    fn post(&self, task: impl FnOnce(&ControlPathfinder) + 'static) {
        self.queue.borrow_mut().push_back(Box::new(task));
    }

    /// `updateTile(Tile tile)`
    pub fn update_tile(&self, tile: &Rc<Tile>) {
        tile.get_linked_tiles(|t| self.update_single_tile(&t));
    }

    /// `updateSingleTile(Tile t)`
    pub fn update_single_tile(&self, t: &Rc<Tile>) {
        let (x, y) = (t.x.get() as i32, t.y.get() as i32);
        let (mx, my, cx, cy) = (x % clusterSize, y % clusterSize, x / clusterSize, y / clusterSize);
        let cluster = cx + cy * self.cwidth;

        // is at the edge of a cluster; this means the portals may have changed.
        if mx == 0 || my == 0 || mx == clusterSize - 1 || my == clusterSize - 1 {
            if mx == 0 {
                self.queue_cluster_update(cx - 1, cy); // left
            }
            if my == 0 {
                self.queue_cluster_update(cx, cy - 1); // bottom
            }
            if mx == clusterSize - 1 {
                self.queue_cluster_update(cx + 1, cy); // right
            }
            if my == clusterSize - 1 {
                self.queue_cluster_update(cx, cy + 1); // top
            }

            self.queue_cluster_update(cx, cy);
            // TODO: recompute edge clusters too.
        } else {
            // there is no need to recompute portals for block updates that are not on the edge.
            self.post(move |me| {
                me.clusters_to_inner_update.borrow_mut().add(cluster);
            });
        }
    }

    fn queue_cluster_update(&self, cx: i32, cy: i32) {
        if cx >= 0 && cy >= 0 && cx < self.cwidth && cy < self.cheight {
            let c = cx + cy * self.cwidth;
            self.post(move |me| {
                me.clusters_to_update.borrow_mut().add(c);
            });
        }
    }

    /// Starts or restarts the pathfinding thread.
    fn start(&self) {
        if Vars::net().client() || self.started.get() {
            return;
        }
        self.last_invalid_check.set(Time::millis() + INVALIDATE_CHECK_INTERVAL);
        self.started.set(true);
    }

    /// Stops the pathfinding thread.
    fn stop(&self) {
        self.started.set(false);
        self.invalidated.set(true);
        self.queue.borrow_mut().clear();
    }

    /// @return a cluster at coordinates; can be null if not cluster was created yet
    fn get_cluster(&self, team: i32, path_cost: i32, cluster_index: i32) -> Option<ClusterRef> {
        let clusters = self.clusters.borrow();
        let dim1 = clusters[team as usize].as_ref()?;
        let dim2 = dim1[path_cost as usize].as_ref()?;
        dim2.get(cluster_index as usize).and_then(|c| c.clone())
    }

    /// @return the cluster at specified coordinates; never null.
    fn get_create_cluster(&self, team: i32, path_cost: i32, cluster_index: i32) -> ClusterRef {
        match self.get_cluster(team, path_cost, cluster_index) {
            None => self.update_cluster(team, path_cost, cluster_index % self.cwidth, cluster_index / self.cwidth),
            Some(c) => c,
        }
    }

    fn update_cluster(&self, team: i32, path_cost: i32, cx: i32, cy: i32) -> ClusterRef {
        let cluster: ClusterRef;
        let dim2_len = (self.cwidth * self.cheight) as usize;
        {
            let mut clusters = self.clusters.borrow_mut();
            let dim1 = clusters[team as usize].get_or_insert_with(|| (0..4).map(|_| None).collect());
            let dim2 = dim1[path_cost as usize].get_or_insert_with(|| (0..dim2_len).map(|_| None).collect());
            let slot = &mut dim2[(cy * self.cwidth + cx) as usize];
            match slot {
                None => {
                    cluster = Rc::new(RefCell::new(Cluster::default()));
                    *slot = Some(cluster.clone());
                }
                Some(c) => {
                    cluster = c.clone();
                    // reset data
                    for p in cluster.borrow().portals.iter().flatten() {
                        p.borrow_mut().clear();
                    }
                }
            }
        }

        let cost = cost_type(path_cost);

        for direction in 0..4i32 {
            let other_x = cx + geometry::d4x[direction as usize];
            let other_y = cy + geometry::d4y[direction as usize];

            // out of bounds, no portals in this direction
            if other_x < 0 || other_y < 0 || other_x >= self.cwidth || other_y >= self.cheight {
                continue;
            }

            let other = self.get_cluster(team, path_cost, other_x + other_y * self.cwidth);

            let portals: PortalList = match other {
                None => {
                    // create new portals at direction
                    let p: PortalList = Rc::new(RefCell::new(Vec::with_capacity(4)));
                    cluster.borrow_mut().portals[direction as usize] = Some(p.clone());
                    p
                }
                Some(o) => {
                    // share portals with the other cluster
                    let p = o.borrow_mut().portals[((direction + 2) % 4) as usize].get_or_insert_with(|| Rc::new(RefCell::new(Vec::new()))).clone();
                    cluster.borrow_mut().portals[direction as usize] = Some(p.clone());
                    // clear the portals, they're being recalculated now
                    p.borrow_mut().clear();
                    p
                }
            };

            let add_x = MOVE_DIRS[(direction * 2) as usize];
            let add_y = MOVE_DIRS[(direction * 2 + 1) as usize];

            let base_x = cx * clusterSize + OFFSETS[(direction * 2) as usize] * (clusterSize - 1);
            let base_y = cy * clusterSize + OFFSETS[(direction * 2 + 1) as usize] * (clusterSize - 1);
            let next_base_x = base_x + geometry::d4[direction as usize].x;
            let next_base_y = base_y + geometry::d4[direction as usize].y;

            let mut last_portal = -1;
            let mut prev_solid = true;

            for i in 0..clusterSize {
                let x = base_x + add_x * i;
                let y = base_y + add_y * i;

                // scan for portals
                if Self::solid_xy(team, &cost, x, y) || Self::solid_xy(team, &cost, next_base_x + add_x * i, next_base_y + add_y * i) {
                    let previous = i - 1;

                    // hit a wall, create portals between the two points
                    if !prev_solid && previous >= last_portal {
                        // portals are an inclusive range
                        portals.borrow_mut().push(Point2::pack(previous, last_portal));
                    }

                    prev_solid = true;
                } else {
                    // empty area encountered, mark the location of portal start
                    if prev_solid {
                        last_portal = i;
                    }

                    prev_solid = false;
                }
            }

            // at the end of the loop, close any un-initialized portals; this is copy pasted code
            let previous = clusterSize - 1;

            if !prev_solid && previous >= last_portal {
                // portals are an inclusive range
                portals.borrow_mut().push(Point2::pack(previous, last_portal));
            }
        }

        self.update_inner_edges(team, &cost, cx, cy, &cluster);

        cluster
    }

    fn update_inner_edges(&self, team: i32, cost: &PathCost, cx: i32, cy: i32, cluster: &ClusterRef) {
        let w = ww();
        let min_x = cx * clusterSize;
        let min_y = cy * clusterSize;
        let max_x = std::cmp::min(min_x + clusterSize - 1, w - 1);
        let max_y = std::cmp::min(min_y + clusterSize - 1, wh() - 1);

        self.used_edges.borrow_mut().clear();

        let portals_all: [Option<PortalList>; 4] = cluster.borrow().portals.clone();
        // clear all connections, since portals changed, they need to be recomputed.
        let mut conns: [Option<Vec<Option<Vec<i64>>>>; 4] = [None, None, None, None];

        for direction in 0..4i32 {
            let Some(portals) = portals_all[direction as usize].as_ref() else { continue };
            let portals = portals.borrow().clone();

            let add_x = MOVE_DIRS[(direction * 2) as usize];
            let add_y = MOVE_DIRS[(direction * 2 + 1) as usize];

            for i in 0..portals.len() {
                self.used_edges.borrow_mut().add(Point2::pack(direction, i as i32));

                let portal = portals[i];
                let (from, to) = (Point2::x_of(portal) as i32, Point2::y_of(portal) as i32);
                let average = (from + to) / 2;
                let x = add_x * average + cx * clusterSize + OFFSETS[(direction * 2) as usize] * (clusterSize - 1);
                let y = add_y * average + cy * clusterSize + OFFSETS[(direction * 2 + 1) as usize] * (clusterSize - 1);

                for other_dir in 0..4i32 {
                    let Some(other_portals) = portals_all[other_dir as usize].as_ref() else { continue };
                    let other_portals = other_portals.borrow().clone();

                    for j in 0..other_portals.len() {
                        if !self.used_edges.borrow().contains(Point2::pack(other_dir, j as i32)) {
                            let other = other_portals[j];
                            let (other_from, other_to) = (Point2::x_of(other) as i32, Point2::y_of(other) as i32);
                            let other_average = (other_from + other_to) / 2;
                            let ox = cx * clusterSize + OFFSETS[(other_dir * 2) as usize] * (clusterSize - 1);
                            let oy = cy * clusterSize + OFFSETS[(other_dir * 2 + 1) as usize] * (clusterSize - 1);
                            let other_x = MOVE_DIRS[(other_dir * 2) as usize] * other_average + ox;
                            let other_y = MOVE_DIRS[(other_dir * 2 + 1) as usize] * other_average + oy;

                            // duplicate portal; should never happen.
                            if Point2::pack(x, y) == Point2::pack(other_x, other_y) {
                                continue;
                            }

                            let connection_cost = self.inner_astar(
                                team,
                                cost,
                                min_x,
                                min_y,
                                max_x,
                                max_y,
                                x + y * w,
                                other_x + other_y * w,
                                MOVE_DIRS[(other_dir * 2) as usize] * other_from + ox,
                                MOVE_DIRS[(other_dir * 2 + 1) as usize] * other_from + oy,
                                MOVE_DIRS[(other_dir * 2) as usize] * other_to + ox,
                                MOVE_DIRS[(other_dir * 2 + 1) as usize] * other_to + oy,
                            );

                            if connection_cost != -1.0 {
                                let dsz = portals.len();
                                let osz = other_portals.len();
                                conns[direction as usize].get_or_insert_with(|| vec![None; dsz]);
                                conns[other_dir as usize].get_or_insert_with(|| vec![None; osz]);

                                conns[direction as usize].as_mut().unwrap()[i].get_or_insert_with(|| Vec::with_capacity(8)).push(intra_edge(other_dir, j as i32, connection_cost));
                                conns[other_dir as usize].as_mut().unwrap()[j].get_or_insert_with(|| Vec::with_capacity(8)).push(intra_edge(direction, i as i32, connection_cost));
                            }
                        }
                    }
                }
            }
        }

        cluster.borrow_mut().portal_connections = conns;
    }

    /// distance heuristic: manhattan
    fn heuristic(a: i32, b: i32) -> f32 {
        let w = ww();
        let (x, x2, y, y2) = (a % w, b % w, a / w, b / w);
        ((x - x2).abs() + (y - y2).abs()) as f32
    }

    fn tcost(team: i32, cost: &PathCost, tile_pos: i32) -> i32 {
        cost(team, Vars::pathfinder().tiles.borrow()[tile_pos as usize])
    }

    fn tile_cost(team: i32, ty: &PathCost, _a: i32, b: i32) -> f32 {
        // currently flat cost
        Self::cost(team, ty, b) as f32
    }

    /// @return -1 if no path was found
    #[allow(clippy::too_many_arguments)]
    fn inner_astar(&self, team: i32, cost: &PathCost, min_x: i32, min_y: i32, max_x: i32, max_y: i32, start_pos: i32, goal_pos: i32, mut goal_x1: i32, mut goal_y1: i32, mut goal_x2: i32, mut goal_y2: i32) -> f32 {
        let mut frontier = self.inner_frontier.borrow_mut();
        let mut costs = self.inner_costs.borrow_mut();
        frontier.clear();
        costs.clear();

        let w = ww();

        // TODO: this can be faster and more memory efficient by making costs a NxN array... probably?
        costs.put(start_pos, 0.0);
        frontier.add(start_pos, 0.0);

        if goal_x2 < goal_x1 {
            std::mem::swap(&mut goal_x1, &mut goal_x2);
        }

        if goal_y2 < goal_y1 {
            std::mem::swap(&mut goal_y1, &mut goal_y2);
        }

        while frontier.size > 0 {
            let current = frontier.poll();
            let (cx, cy) = (current % w, current / w);

            // found the goal (it's in the portal rectangle)
            if (cx >= goal_x1 && cy >= goal_y1 && cx <= goal_x2 && cy <= goal_y2) || current == goal_pos {
                return costs.get_or(current, 0.0);
            }

            for point in geometry::d4.iter() {
                let (newx, newy) = (cx + point.x, cy + point.y);
                let next = newx + w * newy;

                if newx > max_x || newy > max_y || newx < min_x || newy < min_y || Self::tcost(team, cost, next) == impassable {
                    continue;
                }

                let add = Self::tile_cost(team, cost, current, next);

                if add < 0.0 {
                    continue;
                }

                let new_cost = costs.get_or(current, 0.0) + add;

                if new_cost < costs.get_or(next, f32::INFINITY) {
                    costs.put(next, new_cost);

                    let priority = new_cost + Self::heuristic(next, goal_pos);

                    frontier.add(next, priority);
                }
            }
        }

        -1.0
    }

    fn make_node_index(&self, mut cx: i32, mut cy: i32, mut dir: i32, portal: i32) -> i32 {
        // to make sure there's only one way to refer to each node, the direction must be 0 or 1 (referring to portals on the top or right edge)

        // direction can only be 2 if cluster X is 0 (left edge of map)
        if dir == 2 && cx != 0 {
            dir = 0;
            cx -= 1;
        }

        // direction can only be 3 if cluster Y is 0 (bottom edge of map)
        if dir == 3 && cy != 0 {
            dir = 1;
            cy -= 1;
        }

        node_index(cx + cy * self.cwidth, dir, portal)
    }

    /// uses A* to find the closest node index to specified coordinates
    /// this node is used in cluster A*
    /// @return MAX_VALUE if no node is found
    fn find_closest_node(&self, team: i32, path_cost: i32, tile_x: i32, tile_y: i32) -> i32 {
        let cx = tile_x / clusterSize;
        let cy = tile_y / clusterSize;

        if cx < 0 || cy < 0 || cx >= self.cwidth || cy >= self.cheight {
            return i32::MAX;
        }

        let cost = cost_type(path_cost);
        let cluster = self.get_create_cluster(team, path_cost, cx + cy * self.cwidth);
        let w = ww();

        let min_x = cx * clusterSize;
        let min_y = cy * clusterSize;
        let max_x = std::cmp::min(min_x + clusterSize - 1, w - 1);
        let max_y = std::cmp::min(min_y + clusterSize - 1, wh() - 1);

        let mut best_portal_pair = i32::MAX;
        let mut best_cost = f32::MAX;

        let portals_all: [Option<PortalList>; 4] = cluster.borrow().portals.clone();

        // A* to every node, find the best one (I know there's a better algorithm for this, probably dijkstra)
        for dir in 0..4i32 {
            let Some(portals) = portals_all[dir as usize].as_ref() else { continue };
            let portals = portals.borrow().clone();

            for (j, &other) in portals.iter().enumerate() {
                let (other_from, other_to) = (Point2::x_of(other) as i32, Point2::y_of(other) as i32);
                let other_average = (other_from + other_to) / 2;
                let ox = cx * clusterSize + OFFSETS[(dir * 2) as usize] * (clusterSize - 1);
                let oy = cy * clusterSize + OFFSETS[(dir * 2 + 1) as usize] * (clusterSize - 1);
                let other_x = MOVE_DIRS[(dir * 2) as usize] * other_average + ox;
                let other_y = MOVE_DIRS[(dir * 2 + 1) as usize] * other_average + oy;

                let connection_cost = self.inner_astar(
                    team,
                    &cost,
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    tile_x + tile_y * w,
                    other_x + other_y * w,
                    MOVE_DIRS[(dir * 2) as usize] * other_from + ox,
                    MOVE_DIRS[(dir * 2 + 1) as usize] * other_from + oy,
                    MOVE_DIRS[(dir * 2) as usize] * other_to + ox,
                    MOVE_DIRS[(dir * 2 + 1) as usize] * other_to + oy,
                );

                // better cost found, update and return
                if connection_cost != -1.0 && connection_cost < best_cost {
                    best_portal_pair = Point2::pack(dir, j as i32);
                    best_cost = connection_cost;
                }
            }
        }

        if best_portal_pair != i32::MAX {
            return self.make_node_index(cx, cy, Point2::x_of(best_portal_pair) as i32, Point2::y_of(best_portal_pair) as i32);
        }

        i32::MAX
    }

    /// distance heuristic: manhattan
    fn cluster_node_heuristic(&self, team: i32, path_cost: i32, node_a: i32, node_b: i32) -> f32 {
        let (cluster_a, dir_a, portal_a) = (node_cluster(node_a), node_dir(node_a), node_portal(node_a));
        let (cluster_b, dir_b, portal_b) = (node_cluster(node_b), node_dir(node_b), node_portal(node_b));

        let range_a = self.get_create_cluster(team, path_cost, cluster_a).borrow().portals[dir_a as usize].as_ref().unwrap().borrow()[portal_a as usize];
        let range_b = self.get_create_cluster(team, path_cost, cluster_b).borrow().portals[dir_b as usize].as_ref().unwrap().borrow()[portal_b as usize];

        let average_a = (Point2::x_of(range_a) as i32 + Point2::y_of(range_a) as i32) as f32 / 2.0;
        let x1 = MOVE_DIRS[(dir_a * 2) as usize] as f32 * average_a + ((cluster_a % self.cwidth) * clusterSize) as f32 + (OFFSETS[(dir_a * 2) as usize] * (clusterSize - 1)) as f32 + NEXT_OFFSETS[(dir_a * 2) as usize] as f32 / 2.0;
        let y1 = MOVE_DIRS[(dir_a * 2 + 1) as usize] as f32 * average_a + ((cluster_a / self.cwidth) * clusterSize) as f32 + (OFFSETS[(dir_a * 2 + 1) as usize] * (clusterSize - 1)) as f32 + NEXT_OFFSETS[(dir_a * 2 + 1) as usize] as f32 / 2.0;

        let average_b = (Point2::x_of(range_b) as i32 + Point2::y_of(range_b) as i32) as f32 / 2.0;
        let x2 = MOVE_DIRS[(dir_b * 2) as usize] as f32 * average_b + ((cluster_b % self.cwidth) * clusterSize) as f32 + (OFFSETS[(dir_b * 2) as usize] * (clusterSize - 1)) as f32 + NEXT_OFFSETS[(dir_b * 2) as usize] as f32 / 2.0;
        let y2 = MOVE_DIRS[(dir_b * 2 + 1) as usize] as f32 * average_b + ((cluster_b / self.cwidth) * clusterSize) as f32 + (OFFSETS[(dir_b * 2 + 1) as usize] * (clusterSize - 1)) as f32 + NEXT_OFFSETS[(dir_b * 2 + 1) as usize] as f32 / 2.0;

        (x1 - x2).abs() + (y1 - y2).abs()
    }

    fn cluster_astar(&self, request: &Rc<PathRequest>, path_cost: i32, start_node_index: i32, end_node_index: i32) -> Option<Vec<i32>> {
        if start_node_index == end_node_index {
            let mut r = request.result_path.borrow_mut();
            r.clear();
            r.push(start_node_index);
            return Some(r.clone());
        }

        let team = request.team;

        // note: these are NOT cleared, it is assumed that this function cleans up after itself at the end
        let mut costs = request.costs.borrow_mut().take().unwrap_or_default();
        let mut came_from = request.came_from.borrow_mut().take().unwrap_or_default();
        let mut frontier = request.frontier.borrow_mut().take().unwrap_or_default();

        came_from.put(start_node_index, start_node_index);
        costs.put(start_node_index, 0.0);
        frontier.add(start_node_index, 0.0);

        let mut found_end = false;

        while frontier.size > 0 {
            let current = frontier.poll();

            if current == end_node_index {
                found_end = true;
                break;
            }

            let (cluster, dir, portal) = (node_cluster(current), node_dir(current), node_portal(current));
            let (cx, cy) = (cluster % self.cwidth, cluster / self.cwidth);

            // invalid cluster index (TODO: how?)
            if cx >= self.cwidth || cy >= self.cheight || cx < 0 || cy < 0 {
                continue;
            }

            let clust = self.get_create_cluster(team, path_cost, cluster);

            let inner_cons: Option<Vec<i64>> = {
                let c = clust.borrow();
                match &c.portal_connections[dir as usize] {
                    Some(v) if (portal as usize) < v.len() => v[portal as usize].clone(),
                    _ => None,
                }
            };

            // edges for the cluster the node is 'in'
            if let Some(inner) = inner_cons {
                self.check_edges(&mut costs, &mut came_from, &mut frontier, team, path_cost, current, end_node_index, cx, cy, &inner);
            }

            // edges that this node 'faces' from the other side
            let next_cx = cx + geometry::d4[dir as usize].x;
            let next_cy = cy + geometry::d4[dir as usize].y;

            if next_cx >= 0 && next_cy >= 0 && next_cx < self.cwidth && next_cy < self.cheight {
                let next_cluster = self.get_create_cluster(team, path_cost, next_cx + next_cy * self.cwidth);
                let relative_dir = (dir + 2) % 4;

                let outer_cons: Option<Vec<i64>> = {
                    let c = next_cluster.borrow();
                    match &c.portal_connections[relative_dir as usize] {
                        Some(v) if v.len() > portal as usize => v[portal as usize].clone(),
                        _ => None,
                    }
                };

                if let Some(outer) = outer_cons {
                    self.check_edges(&mut costs, &mut came_from, &mut frontier, team, path_cost, current, end_node_index, next_cx, next_cy, &outer);
                }
            }
        }

        // there's no reason to keep them around and waste memory, since this path may never be recalculated
        // (the maps were taken out of the request above and are dropped here)

        if found_end {
            let mut result = request.result_path.borrow_mut();
            result.clear();

            let mut cur = end_node_index;
            while cur != start_node_index {
                result.push(cur);
                cur = came_from.get_or(cur, start_node_index);
            }

            result.reverse();
            return Some(result.clone());
        }

        None
    }

    #[allow(clippy::too_many_arguments)]
    fn check_edges(&self, costs: &mut IntFloatMap, came_from: &mut IntIntMap, frontier: &mut PathfindQueue, team: i32, path_cost: i32, current: i32, goal: i32, cx: i32, cy: i32, connections: &[i64]) {
        for &con in connections {
            let cost = intra_edge_cost(con);
            let (other_dir, other_portal) = (intra_edge_dir(con), intra_edge_portal(con));

            let next = self.make_node_index(cx, cy, other_dir, other_portal);
            let new_cost = costs.get_or(current, 0.0) + cost;

            if new_cost < costs.get_or(next, f32::INFINITY) {
                costs.put(next, new_cost);

                frontier.add(next, new_cost + self.cluster_node_heuristic(team, path_cost, next, goal));
                came_from.put(next, current);
            }
        }
    }

    fn update_fields(&self, cache: &Rc<FieldCache>, ns_to_run: i64) {
        let goal_pos = cache.goal_pos;
        let pcost = &cache.cost;
        let team = cache.team;
        let (w, h) = (ww(), wh());

        let start = Time::nanos();
        let mut counter = 0;

        // actually do the flow field part
        while cache.frontier.borrow().size() > 0 {
            let tile = cache.frontier.borrow_mut().remove_last();
            let (base_x, base_y) = (tile % w, tile / w);

            let cur_weight_index = (base_x / clusterSize) + (base_y / clusterSize) * self.cwidth;

            // TODO: how can this be null??? serious problem!
            let cost = {
                let fields = cache.fields.borrow();
                let Some(cur_weights) = fields.get(cur_weight_index) else { continue };
                cur_weights[(base_x % clusterSize + ((base_y % clusterSize) * clusterSize)) as usize]
            };

            if cost != impassable {
                for point in geometry::d4.iter() {
                    let (dx, dy) = (base_x + point.x, base_y + point.y);
                    let (clx, cly) = (dx / clusterSize, dy / clusterSize);

                    if clx < 0 || cly < 0 || dx >= w || dy >= h {
                        continue;
                    }

                    let next_weight_index = clx + cly * self.cwidth;

                    let mut fields = cache.fields.borrow_mut();
                    let Some(weights) = fields.get_mut(next_weight_index) else {
                        // out of bounds; not allowed to move this way because no weights were registered here
                        continue;
                    };

                    let new_pos = tile + point.x + point.y * w;

                    // can't move back to the goal
                    if new_pos == goal_pos {
                        continue;
                    }

                    if dx - clx * clusterSize < 0 || dy - cly * clusterSize < 0 {
                        continue;
                    }

                    let new_pos_array = ((dx - clx * clusterSize) + (dy - cly * clusterSize) * clusterSize) as usize;

                    let other_cost = pcost(team, Vars::pathfinder().tiles.borrow()[new_pos as usize]);
                    let old_cost = weights[new_pos_array];

                    // a cost of 0 means uninitialized, OR it means we're at the goal position, but that's handled above
                    if (old_cost == 0 || old_cost > cost + other_cost) && other_cost != impassable {
                        cache.frontier.borrow_mut().add_first(new_pos);
                        weights[new_pos_array] = cost + other_cost;
                    }
                }
            }

            // every N iterations, check the time spent - this prevents extra calls to nano time, which itself is slow
            if ns_to_run >= 0 {
                counter += 1;
                if counter - 1 >= UPDATE_STEP_INTERVAL {
                    counter = 0;
                    if Time::time_since_nanos(start) >= ns_to_run {
                        return;
                    }
                }
            }
        }
    }

    fn add_flow_cluster(&self, cache: &Rc<FieldCache>, cx: i32, cy: i32, adding_frontier: bool) {
        // out of bounds
        if cx < 0 || cy < 0 || cx >= self.cwidth || cy >= self.cheight {
            return;
        }

        let key = cx + cy * self.cwidth;

        if !cache.fields.borrow().contains_key(key) {
            cache.fields.borrow_mut().put(key, vec![0; (clusterSize * clusterSize) as usize]);

            if adding_frontier {
                for dir in 0..4i32 {
                    let ox = cx + NEXT_OFFSETS[(dir * 2) as usize];
                    let oy = cy + NEXT_OFFSETS[(dir * 2 + 1) as usize];

                    if ox < 0 || oy < 0 || ox >= self.cwidth || oy >= self.cheight {
                        continue;
                    }

                    let fields = cache.fields.borrow();
                    let Some(other_field) = fields.get(ox + oy * self.cwidth) else { continue };

                    let rel_offset = (dir + 2) % 4;
                    let movex = MOVE_DIRS[(rel_offset * 2) as usize];
                    let movey = MOVE_DIRS[(rel_offset * 2 + 1) as usize];
                    let otherx1 = OFFSETS[(rel_offset * 2) as usize] * (clusterSize - 1);
                    let othery1 = OFFSETS[(rel_offset * 2 + 1) as usize] * (clusterSize - 1);

                    // scan the edge of the cluster
                    for i in 0..clusterSize {
                        let x = otherx1 + movex * i;
                        let y = othery1 + movey * i;

                        // check to make sure it's not 0 (uninitialized flowfield data)
                        if other_field[(x + y * clusterSize) as usize] > 0 {
                            let world_x = x + ox * clusterSize;
                            let world_y = y + oy * clusterSize;

                            // add the world-relative position to the frontier, so it recalculates
                            cache.frontier.borrow_mut().add_first(world_x + world_y * ww());

                            if Self::show_debug() {
                                Fx::place_block().at_rot((world_x * Vars::tilesize) as f32, (world_y * Vars::tilesize) as f32, 1.0);
                            }
                        }
                    }
                }
            }
        }
    }

    fn initialize_path_request(&self, request: &Rc<PathRequest>, team: i32, cost_id: i32, unit_x: i32, unit_y: i32, goal_x: i32, goal_y: i32) {
        let pcost = cost_type(cost_id);
        let goal_pos = goal_x + goal_y * ww();

        let node = self.find_closest_node(team, cost_id, unit_x, unit_y);
        let dest = self.find_closest_node(team, cost_id, goal_x, goal_y);

        if dest == i32::MAX {
            request.not_found.set(true);
            *request.old_cache.borrow_mut() = None;
            // no node found (TODO: invalid state??)
            return;
        }

        let Some(node_path) = self.cluster_astar(request, cost_id, node, dest) else {
            // no result found, bail out.
            request.not_found.set(true);
            // stop following the old path, it's not relevant now, it's just not possible to reach the destination anymore
            *request.old_cache.borrow_mut() = None;
            return;
        };

        let existing = self.fields.borrow().get(field_index(goal_pos, cost_id, team)).cloned();

        // if true, extra values are added on the sides of existing field cells that face new cells.
        let mut adding_frontier = true;

        // create the cache if it doesn't exist, and initialize it
        let cache = match existing {
            Some(c) => c,
            None => {
                let c = Rc::new(FieldCache::new(pcost, cost_id, team, goal_pos));
                self.fields.borrow_mut().put(c.map_key, c.clone());

                // register field in main thread for iteration
                self.field_list.borrow_mut().push(c.clone());

                c.frontier.borrow_mut().add_first(goal_pos);
                adding_frontier = false; // when it's a new field, there is no need to add to the frontier to merge the flowfield
                c
            }
        };

        let cx = unit_x / clusterSize;
        let cy = unit_y / clusterSize;

        self.add_flow_cluster(&cache, cx, cy, adding_frontier);

        for i in -1..node_path.len() as i32 {
            let current = if i == -1 { node } else { node_path[i as usize] };
            let cluster = node_cluster(current);
            let dir = node_dir(current);
            let dx = geometry::d4[dir as usize].x;
            let dy = geometry::d4[dir as usize].y;
            let ox = cluster % self.cwidth + dx;
            let oy = cluster / self.cwidth + dy;

            self.add_flow_cluster(&cache, cluster % self.cwidth, cluster / self.cwidth, adding_frontier);

            // store directional/flipped version of cluster
            if ox >= 0 && oy >= 0 && ox < self.cwidth && oy < self.cheight {
                let other = ox + oy * self.cwidth;
                self.add_flow_cluster(&cache, other % self.cwidth, other / self.cwidth, adding_frontier);
            }
        }
    }

    /// `isNearObstacle(Unit unit, int x1, int y1, int x2, int y2)`
    pub fn is_near_obstacle(unit: &dyn Unitc, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        let cost = unit.type_().path_cost.borrow().clone().expect("pathCost");
        Self::raycast(unit.team().id, &cost, x1, y1, x2, y2)
    }

    /// `getPathPosition(Unit unit, Vec2 destination)`
    pub fn get_path_position(&self, unit: &Rc<dyn Unitc>, destination: &Vec2) -> PathfindResult {
        self.get_path_position_main(unit, destination, destination)
    }

    /// `getPathPosition(Unit unit, Vec2 destination, Vec2 mainDestination)`
    pub fn get_path_position_main(&self, unit: &Rc<dyn Unitc>, destination: &Vec2, main_destination: &Vec2) -> PathfindResult {
        let mut path_result = PathfindResult::new();

        let cost_id = unit.type_().path_cost_id.get();
        let cost = cost_type(cost_id);

        let mut tile_on = unit.tile_on();
        let team = unit.team().id;
        let (tile_x, tile_y) = (unit.tile_x(), unit.tile_y());
        let world = Vars::world();
        let w = ww();
        let packed_pos = world.pack_array(tile_x, tile_y);
        let (dest_x, dest_y) = (World::to_tile(main_destination.x), World::to_tile(main_destination.y));
        let (actual_dest_x, actual_dest_y) = (World::to_tile(destination.x), World::to_tile(destination.y));
        let actual_dest_pos = actual_dest_x + actual_dest_y * w;
        let initial_cost = match &tile_on {
            None => 0,
            Some(t) => cost(team, Vars::pathfinder().tiles.borrow()[t.array() as usize]),
        };
        let dest_pos = dest_x + dest_y * w;

        // do not allow commanding into areas outside the map bounds
        if !world.is_in_map_area(World::to_tile(destination.x), World::to_tile(destination.y)) {
            path_result.move_ = false;
            path_result.unreachable = true;
            return path_result;
        }

        let mut request = self.unit_requests.borrow().get(unit.id()).cloned();

        let mut r3 = Rect::default();
        unit.hitbox_tile(&mut r3);

        // tile rect size has tile size factored in, since the ray cannot have thickness
        let tilesize = Vars::tilesize as f32;
        let tile_rect_size = tilesize + r3.height;

        let last_raycast_tile = match &request {
            Some(r) if world.tile_changes.get() == r.last_world_update.get() => r.last_raycast_tile.get(),
            _ => -1,
        };
        let mut raycast_result = request.as_ref().is_some_and(|r| r.last_raycast_result.get());

        // cache raycast results to run every time the world updates, and every tile the unit crosses
        if last_raycast_tile != packed_pos {
            // near the destination, standard raycasting tends to break down, so use the more permissive 'near' variant that doesn't take into account edges of walls
            raycast_result = if unit.within_pos(destination, tilesize * 2.5) {
                !Self::raycast_rect(initial_cost, unit.x(), unit.y(), destination.x, destination.y, team, &cost, tile_x, tile_y, actual_dest_x, actual_dest_y, tile_rect_size)
            } else {
                !Self::raycast(team, &cost, tile_x, tile_y, actual_dest_x, actual_dest_y)
            };

            if let Some(r) = &request {
                r.last_raycast_tile.set(packed_pos);
                r.last_raycast_result.set(raycast_result);
                r.last_world_update.set(world.tile_changes.get());
            }
        }

        // if the destination can be trivially reached in a straight line, do that.
        if raycast_result {
            path_result.dest = *destination;
            path_result.move_ = true;
            return path_result;
        }

        let mut any = false;

        let field_key = field_index(request.as_ref().map_or(dest_pos, |r| r.destination), cost_id, team);

        // use existing request if it exists.
        let reuse = request.as_ref().is_some_and(|r| {
            r.destination == dest_pos
                // can only recompute path only twice a second, unless it's far away
                || (Time::time_since_millis(r.last_recompute_time.get()) < 1000 && Mathf::dst(dest_x as f32, dest_y as f32, (r.destination % w) as f32, (r.destination / w) as f32) <= 4.0)
        });

        if reuse {
            let request = request.take().unwrap();
            request.last_update_id.set(Vars::state().update_id);

            let initial_tile_on = tile_on.clone();

            let mut field_cache = self.fields.borrow().get(field_key).cloned();
            if field_cache.is_none() {
                field_cache = request.old_cache.borrow().clone();
            }

            if let (Some(field_cache), Some(initial_tile_on)) = (field_cache, initial_tile_on) {
                let old = request.old_cache.borrow().clone();
                let target_cache = old.clone().unwrap_or_else(|| field_cache.clone());
                let requeue = old.is_none();

                // nullify the old field to be GCed, as it cannot be relevant anymore (this path is complete)
                let same_as_old = old.as_ref().is_some_and(|o| Rc::ptr_eq(&field_cache, o));
                if !same_as_old && field_cache.frontier.borrow().is_empty() && old.is_some() {
                    *request.old_cache.borrow_mut() = None;
                }

                field_cache.last_update_id.set(Vars::state().update_id);

                let max_iterations = 30; // TODO higher/lower number? is this still too slow?
                let mut i = 0;
                let mut recalc = false;

                if packed_pos == actual_dest_pos {
                    *request.last_target_tile.borrow_mut() = tile_on.clone();
                // TODO last pos can change if the flowfield changes.
                } else if initial_tile_on.pos() != request.last_tile.get() || request.last_target_tile.borrow().is_none() {
                    let mut any_near_solid = false;

                    // find the next tile until one near a solid block is discovered
                    loop {
                        let cond = i < max_iterations;
                        i += 1;
                        if !cond {
                            break;
                        }

                        let cur_tile = tile_on.clone().unwrap();
                        let value = self.get_cost(&target_cache, cur_tile.x.get() as i32, cur_tile.y.get() as i32, requeue);

                        let mut current: Option<Rc<Tile>> = None;
                        let mut min_cost = 0;

                        for dir in 0..4usize {
                            let point = geometry::d4[dir];
                            let (dx, dy) = (cur_tile.x.get() as i32 + point.x, cur_tile.y.get() as i32 + point.y);

                            let Some(other) = world.tile(dx, dy) else { continue };

                            let packed = world.pack_array(dx, dy);

                            let other_cost = self.get_cost(&target_cache, dx, dy, requeue);
                            let rel_cost = other_cost - value;

                            if rel_cost > 2 || other_cost <= 0 {
                                any_near_solid = true;
                            }

                            if (value == 0 || other_cost < value)
                                && other_cost != impassable
                                && ((other_cost != 0 && (current.is_none() || other_cost < min_cost)) || packed == actual_dest_pos || packed == dest_pos)
                                && Self::passable(team, &cost, packed)
                            {
                                current = Some(other);
                                min_cost = other_cost;

                                // no need to keep searching.
                                if packed == dest_pos || packed == actual_dest_pos {
                                    break;
                                }
                            }
                        }

                        // TODO raycast spam = extremely slow
                        // ...flowfield integration spam is also really slow.
                        let stop = match &current {
                            None => true,
                            Some(c) => unit.type_().can_drown.get() && c.dangerous() && !cur_tile.dangerous(),
                        };
                        if !stop {
                            let current = current.unwrap();
                            // when anyNearSolid is false, no solid tiles have been encountered anywhere so far, so raycasting is a waste of time
                            if any_near_solid
                                && !(cur_tile.dangerous() && cost_id == costIdGround)
                                && Self::raycast_rect(
                                    initial_cost,
                                    unit.x(),
                                    unit.y(),
                                    current.x.get() as f32 * tilesize,
                                    current.y.get() as f32 * tilesize,
                                    team,
                                    &cost,
                                    initial_tile_on.x.get() as i32,
                                    initial_tile_on.y.get() as i32,
                                    current.x.get() as i32,
                                    current.y.get() as i32,
                                    tile_rect_size,
                                )
                            {
                                // TODO this may be a mistake
                                if Rc::ptr_eq(tile_on.as_ref().unwrap(), &initial_tile_on) {
                                    recalc = true;
                                    any = true;
                                }

                                path_result.next = Some(current);
                                break;
                            } else {
                                tile_on = Some(current.clone());
                                any = true;

                                let a = current.array();
                                if a == dest_pos || a == actual_dest_pos {
                                    break;
                                }
                            }
                        } else {
                            break;
                        }
                    }

                    *request.last_target_tile.borrow_mut() = if any { tile_on.clone() } else { None };
                    if Self::show_debug() && Core::graphics().get_frame_id() % 30 == 0 {
                        if let Some(t) = &tile_on {
                            Fx::place_block().at_rot(t.worldx(), t.worldy(), 1.0);
                        }
                    }
                }

                if let Some(t) = request.last_target_tile.borrow().as_ref() {
                    if Self::show_debug() && Core::graphics().get_frame_id() % 30 == 0 {
                        Fx::break_block().at_rot(t.worldx(), t.worldy(), 1.0);
                    }
                    path_result.dest = Vec2::new(t.worldx(), t.worldy());
                    path_result.move_ = true;
                    request.last_tile.set(if recalc { -1 } else { initial_tile_on.pos() });
                    return path_result;
                }
            }

            path_result.move_ = false;
            path_result.unreachable = request.not_found.get();
            return path_result;
        }

        // destroy the old one immediately, it's invalid now
        let mut previous_field: Option<Rc<FieldCache>> = None;

        if let Some(request) = &request {
            request.last_update_id.set(-1000);
            // it's replaced in unitRequests below, so the update check would never invalidate or remove it
            request.invalidated.set(true);

            let old = request.clone();
            remove_unordered(&mut self.thread_path_requests.borrow_mut(), &old);

            let current = self.fields.borrow().get(field_index(request.destination, cost_id, team)).cloned();

            if current.as_ref().is_some_and(|c| c.frontier.borrow().is_empty()) {
                previous_field = current;
            } else if request.old_cache.borrow().is_some() {
                previous_field = request.old_cache.borrow().clone();
            } else {
                previous_field = current;
            }
        }

        // queue new request.
        let new_request = Rc::new(PathRequest::new(unit.clone(), team, cost_id, dest_pos));
        self.unit_requests.borrow_mut().put(unit.id(), new_request.clone());
        *new_request.old_cache.borrow_mut() = previous_field;

        new_request.last_recompute_time.set(Time::millis());

        // on the pathfinding thread: initialize the request
        let f = new_request.clone();
        self.post(move |me| {
            me.thread_path_requests.borrow_mut().push(f.clone());
            me.recalculate_path(&f);
        });

        path_result.move_ = false;
        path_result
    }

    fn recalculate_path(&self, request: &Rc<PathRequest>) {
        // the unit stopped using this request after it was queued
        if request.invalidated.get() {
            return;
        }

        let w = ww();
        self.initialize_path_request(request, request.team, request.cost_id, request.unit.tile_x(), request.unit.tile_y(), request.destination % w, request.destination / w);
    }

    fn get_cost(&self, cache: &Rc<FieldCache>, x: i32, y: i32, requeue: bool) -> i32 {
        let key = x / clusterSize + (y / clusterSize) * self.cwidth;
        let fields = cache.fields.borrow();
        match fields.get(key) {
            None => {
                if !requeue {
                    return 0;
                }

                // request a new flow cluster if one wasn't found; this may be a spammed a bit, but the function will return early once it's created the first time
                let c = cache.clone();
                self.post(move |me| me.add_flow_cluster(&c, x / clusterSize, y / clusterSize, true));
                0
            }
            Some(field) => field.get(((x % clusterSize) + (y % clusterSize) * clusterSize) as usize).copied().unwrap_or(0),
        }
    }

    fn raycast(team: i32, ty: &PathCost, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        let (ww_, wh_) = (ww(), wh());
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };

        let mut err = dx - dy;

        while x >= 0 && y >= 0 && x < ww_ && y < wh_ {
            if Self::avoid(team, ty, x + y * ww_) {
                return true;
            }
            if x == x2 && y == y2 {
                return false;
            }

            // diagonal ver
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }

            if e2 < dx {
                err += dx;
                y += sy;
            }
        }

        true
    }

    /// @return 0 if nothing was hit, otherwise the packed coordinates. This is an internal function and will likely be moved - do not use!
    pub fn raycast_fast_avoid(team: i32, ty: &PathCost, x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
        let (ww_, wh_) = (Vars::world().width(), Vars::world().height());
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };

        let mut err = dx - dy;

        while x >= 0 && y >= 0 && x < ww_ && y < wh_ {
            if Self::avoid(team, ty, x + y * ww()) {
                return Point2::pack(x, y);
            }
            if x == x2 && y == y2 {
                return 0;
            }

            // no diagonals
            if 2 * err + dy > dx - 2 * err {
                err -= dy;
                x += sx;
            } else {
                err += dx;
                y += sy;
            }
        }

        0
    }

    #[allow(clippy::too_many_arguments)]
    fn overlap(initial_cost: i32, team: i32, ty: &PathCost, x: i32, y: i32, start_x: f32, start_y: f32, end_x: f32, end_y: f32, rect_size: f32) -> bool {
        if x < 0 || y < 0 || x >= ww() || y >= wh() {
            return false;
        }

        if !Self::near_passable(initial_cost, team, ty, x + y * ww()) {
            let ts = Vars::tilesize as f32;
            return Intersector::intersect_segment_rectangle_fast(start_x, start_y, end_x, end_y, x as f32 * ts - rect_size / 2.0, y as f32 * ts - rect_size / 2.0, rect_size, rect_size);
        }

        false
    }

    #[allow(clippy::too_many_arguments)]
    fn raycast_rect(initial_cost: i32, start_x: f32, start_y: f32, end_x: f32, end_y: f32, team: i32, ty: &PathCost, x1: i32, y1: i32, x2: i32, y2: i32, rect_size: f32) -> bool {
        let (ww_, wh_) = (ww(), wh());
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };

        let mut err = dx - dy;

        while x >= 0 && y >= 0 && x < ww_ && y < wh_ {
            if !Self::near_passable(initial_cost, team, ty, x + y * ww_)
                || Self::overlap(initial_cost, team, ty, x + 1, y, start_x, start_y, end_x, end_y, rect_size)
                || Self::overlap(initial_cost, team, ty, x - 1, y, start_x, start_y, end_x, end_y, rect_size)
                || Self::overlap(initial_cost, team, ty, x, y + 1, start_x, start_y, end_x, end_y, rect_size)
                || Self::overlap(initial_cost, team, ty, x, y - 1, start_x, start_y, end_x, end_y, rect_size)
            {
                return true;
            }

            if x == x2 && y == y2 {
                return false;
            }

            // diagonal ver
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }

            if e2 < dx {
                err += dx;
                y += sy;
            }
        }

        true
    }

    fn avoid(team: i32, ty: &PathCost, tile_pos: i32) -> bool {
        let cost = Self::cost(team, ty, tile_pos);
        cost == impassable || cost >= 2
    }

    fn passable(team: i32, cost: &PathCost, pos: i32) -> bool {
        let amount = cost(team, Vars::pathfinder().tiles.borrow()[pos as usize]);
        amount != impassable && amount < SOLID_CAP
    }

    fn near_passable(initial_cost: i32, team: i32, cost: &PathCost, pos: i32) -> bool {
        let amount = cost(team, Vars::pathfinder().tiles.borrow()[pos as usize]);
        amount != impassable && amount < std::cmp::min(std::cmp::max(50, initial_cost + 1), SOLID_CAP)
    }

    fn solid_xy(team: i32, ty: &PathCost, x: i32, y: i32) -> bool {
        x < 0 || y < 0 || x >= ww() || y >= wh() || Self::solid(team, ty, x + y * ww())
    }

    fn solid(team: i32, ty: &PathCost, tile_pos: i32) -> bool {
        let cost = Self::cost(team, ty, tile_pos);
        cost == impassable || cost >= SOLID_CAP
    }

    fn cost(team: i32, cost: &PathCost, tile_pos: i32) -> i32 {
        let state = Vars::state();
        if state.rules.limit_map_area && !Team::get(team).is_ai() {
            let w = ww();
            let (x, y) = (tile_pos % w, tile_pos / w);

            if x < state.rules.limit_x || y < state.rules.limit_y || x > state.rules.limit_x + state.rules.limit_width || y > state.rules.limit_y + state.rules.limit_height {
                return impassable;
            }
        }

        cost(team, Vars::pathfinder().tiles.borrow()[tile_pos as usize])
    }

    fn cluster_changed(&self, team: i32, path_cost: i32, cx: i32, cy: i32) {
        let index = cx + cy * self.cwidth;

        let reqs: Vec<Rc<PathRequest>> = self.thread_path_requests.borrow().clone();
        for req in reqs {
            let map_key = field_index(req.destination, path_cost, team);
            let field = self.fields.borrow().get(map_key).cloned();

            if field.is_some_and(|f| f.fields.borrow().contains_key(index)) || req.not_found.get() {
                push_unique(&mut self.invalid_requests.borrow_mut(), &req);
            }
        }
    }

    fn existing_clusters(&self, cluster_index: i32) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        let clusters = self.clusters.borrow();
        for (team, dim1) in clusters.iter().enumerate() {
            if let Some(dim1) = dim1 {
                for (path_cost, dim2) in dim1.iter().enumerate() {
                    if let Some(dim2) = dim2 {
                        if dim2.get(cluster_index as usize).is_some_and(|c| c.is_some()) {
                            out.push((team as i32, path_cost as i32));
                        }
                    }
                }
            }
        }
        out
    }

    fn update_clusters_complete(&self, cluster_index: i32) {
        for (team, path_cost) in self.existing_clusters(cluster_index) {
            self.update_cluster(team, path_cost, cluster_index % self.cwidth, cluster_index / self.cwidth);
            self.cluster_changed(team, path_cost, cluster_index % self.cwidth, cluster_index / self.cwidth);
        }
    }

    fn update_clusters_inner(&self, cluster_index: i32) {
        for (team, path_cost) in self.existing_clusters(cluster_index) {
            let cluster = self.get_cluster(team, path_cost, cluster_index).unwrap();
            self.update_inner_edges(team, &cost_type(path_cost), cluster_index % self.cwidth, cluster_index / self.cwidth, &cluster);
            self.cluster_changed(team, path_cost, cluster_index % self.cwidth, cluster_index / self.cwidth);
        }
    }

    fn run_queue(&self) {
        loop {
            let task = self.queue.borrow_mut().pop_front();
            match task {
                Some(t) => t(self),
                None => break,
            }
        }
    }

    /// One iteration of `run()` (the pathfinding thread loop), called every frame and throttled to 30 updates per second.
    pub fn update(&self) {
        if Vars::net().client() || self.invalidated.get() || !self.started.get() {
            return;
        }
        let now = Time::millis();
        // (a scripted run with a fixed clock updates at each frame, like the original with a pause between the frames: see `ui_tour`)
        if now - self.last_run.get() < UPDATE_INTERVAL && Time::fixed_millis().is_none() {
            return;
        }
        self.last_run.set(now);

        if !Vars::state().is_playing() {
            return;
        }

        self.run_queue();

        let to_update: Vec<i32> = self.clusters_to_update.borrow().iter().collect();
        for cluster in to_update {
            self.update_clusters_complete(cluster);
            // just in case: don't redundantly update inner clusters after you've recalculated it entirely
            self.clusters_to_inner_update.borrow_mut().remove(cluster);
        }

        let to_inner: Vec<i32> = self.clusters_to_inner_update.borrow().iter().collect();
        for cluster in to_inner {
            // only recompute the inner links
            self.update_clusters_inner(cluster);
        }

        self.clusters_to_inner_update.borrow_mut().clear();
        self.clusters_to_update.borrow_mut().clear();

        // periodically check for invalidated paths
        let now = crate::ui_tour::pathfinding_millis();
        if now - self.last_invalid_check.get() > INVALIDATE_CHECK_INTERVAL {
            self.last_invalid_check.set(now);

            let pending: Vec<Rc<PathRequest>> = std::mem::take(&mut *self.invalid_requests.borrow_mut());
            let mut keep: Vec<Rc<PathRequest>> = Vec::new();
            for request in pending {
                // invalid request, ignore it
                if request.invalidated.get() {
                    continue;
                }

                let map_key = field_index(request.destination, request.cost_id, request.team);
                let field = self.fields.borrow().get(map_key).cloned();

                if let Some(field) = field {
                    // it's only worth recalculating a path when the current frontier has finished; otherwise the unit will be following something incomplete.
                    if field.frontier.borrow().is_empty() {
                        // remove the field, to be recalculated next update once recalculatePath is processed
                        self.fields.borrow_mut().remove(field.map_key);
                        remove_unordered(&mut self.field_list.borrow_mut(), &field);

                        // once the field is invalidated, make sure that all the requests that have it stored in their 'old' field, so units don't stutter during recalculations
                        let others: Vec<Rc<PathRequest>> = self.thread_path_requests.borrow().clone();
                        for other in others {
                            if other.destination == request.destination {
                                *other.old_cache.borrow_mut() = Some(field.clone());
                                push_unique(&mut self.requests_to_recalculate.borrow_mut(), &other);
                            }
                        }

                        push_unique(&mut self.requests_to_recalculate.borrow_mut(), &request);
                        // it has been processed.
                    } else {
                        keep.push(request);
                    }
                } else {
                    // there's no field, presumably because a previous request already invalidated it.
                    push_unique(&mut self.requests_to_recalculate.borrow_mut(), &request);
                }
            }
            self.invalid_requests.borrow_mut().extend(keep);

            // the recalculation is done next update, so multiple path requests in the same batch don't end up removing and recalculating the field multiple times.
            let recalc: Vec<Rc<PathRequest>> = std::mem::take(&mut *self.requests_to_recalculate.borrow_mut());
            for request in recalc {
                self.post(move |me| me.recalculate_path(&request));
            }
        }

        // each update time (not total!) no longer than maxUpdate
        // (a scripted run with a fixed clock finishes the work at each frame, whatever the speed of the computer)
        let budget = if Time::fixed_millis().is_some() { -1 } else { MAX_UPDATE };
        let caches: Vec<Rc<FieldCache>> = self.fields.borrow().values().cloned().collect();
        for cache in caches {
            self.update_fields(&cache, budget);
        }
        if budget < 0 && !self.queue.borrow().is_empty() {
            self.update();
        }
    }
}

impl Default for ControlPathfinder {
    fn default() -> Self {
        Self::new()
    }
}
