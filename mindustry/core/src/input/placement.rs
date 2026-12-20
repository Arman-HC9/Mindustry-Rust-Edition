// port of: Mindustry-160.8/core/src/mindustry/input/Placement.java

//! Port notes: Java pools the `Point2`s of the shared `points` list; `Point2` is a plain value here, so no pooling.
//! The shared static lists are `thread_local` and the functions return copies of them (Java returns the shared list,
//! which callers read before the next call). `control.input.block` is `InputHandler::block()`.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::geom::bresenham2::Bresenham2;
use arc_core::math::geom::geometry::d4;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::float_compare;
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::struct_::int_int_map::IntIntMap;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::p_queue::PQueue;
use arc_core::struct_::seq::Seq;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::entities::units::build_plan::BuildPlan;
use crate::input::input_handler::InputHandler;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::distribution::direction_bridge::DirectionBridge;
use crate::world::blocks::distribution::item_bridge::ItemBridge;
use crate::world::build_::Build;
use crate::world::tile::Tile;

fn same(a: &'static dyn BlockT, b: &'static dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

/// `BridgePlacer`
pub trait BridgePlacer {
    /// `unlockedNow()`
    fn unlocked_now(&self) -> bool;
    /// `positionsValid(int x1, int y1, int x2, int y2)`
    fn positions_valid(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool;
    /// `applyToPlans(BuildPlan cur, BuildPlan other)`
    fn apply_to_plans(&self, cur: &BuildPlan, other: &BuildPlan);
}

/// `ItemBridgePlacer`
pub struct ItemBridgePlacer {
    bridge: &'static ItemBridge,
}

impl ItemBridgePlacer {
    /// `ItemBridgePlacer(ItemBridge bridge)`
    pub fn new(bridge: &'static ItemBridge) -> Self {
        ItemBridgePlacer { bridge }
    }
}

impl BridgePlacer for ItemBridgePlacer {
    fn unlocked_now(&self) -> bool {
        self.bridge.block.this().unlocked_now()
    }

    fn positions_valid(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        self.bridge.positions_valid(x1, y1, x2, y2)
    }

    fn apply_to_plans(&self, cur: &BuildPlan, other: &BuildPlan) {
        cur.block.set(Some(self.bridge.block.this()));
        other.block.set(Some(self.bridge.block.this()));
        *other.config.borrow_mut() = Some(JObj::Point2(Point2::new(cur.x.get() - other.x.get(), cur.y.get() - other.y.get())));
    }
}

/// `DirectionBridgePlacer`
pub struct DirectionBridgePlacer {
    bridge: &'static DirectionBridge,
}

impl DirectionBridgePlacer {
    /// `DirectionBridgePlacer(DirectionBridge bridge)`
    pub fn new(bridge: &'static DirectionBridge) -> Self {
        DirectionBridgePlacer { bridge }
    }
}

impl BridgePlacer for DirectionBridgePlacer {
    fn unlocked_now(&self) -> bool {
        self.bridge.block.this().unlocked_now()
    }

    fn positions_valid(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        self.bridge.positions_valid(x1, y1, x2, y2)
    }

    fn apply_to_plans(&self, cur: &BuildPlan, other: &BuildPlan) {
        cur.block.set(Some(self.bridge.block.this()));
        other.block.set(Some(self.bridge.block.this()));
    }
}

/// `Placement.NormalizeDrawResult`
#[derive(Clone, Copy, Default, Debug)]
pub struct NormalizeDrawResult {
    pub x: f32,
    pub y: f32,
    pub x2: f32,
    pub y2: f32,
}

/// `Placement.NormalizeResult`
#[derive(Clone, Copy, Default, Debug)]
pub struct NormalizeResult {
    pub x: i32,
    pub y: i32,
    pub x2: i32,
    pub y2: i32,
    pub rotation: i32,
}

#[derive(Default)]
struct Statics {
    // for pathfinding
    costs: IntFloatMap,
    parents: IntIntMap,
    closed: IntSet,
}

thread_local! {
    static STATICS: RefCell<Statics> = RefCell::new(Statics::default());
}

/// `Placement`
pub struct Placement;

impl Placement {
    /// Normalize a diagonal line into points.
    /// `pathfindLine(boolean conveyors, int startX, int startY, int endX, int endY)`
    pub fn pathfind_line(conveyors: bool, start_x: i32, start_y: i32, end_x: i32, end_y: i32) -> Seq<Point2> {
        if conveyors && Core::settings().get_bool("conveyorpathfinding") {
            let mut points = Seq::new();
            if Self::astar(start_x, start_y, end_x, end_y, &mut points) {
                points
            } else {
                Self::normalize_line(start_x, start_y, end_x, end_y)
            }
        } else {
            let mut points = Seq::new();
            Bresenham2::line_no_diagonal(start_x, start_y, end_x, end_y, &mut points);
            points
        }
    }

    /// Normalize two points into one straight line, no diagonals.
    /// `normalizeLine(int startX, int startY, int endX, int endY)`
    pub fn normalize_line(start_x: i32, start_y: i32, end_x: i32, end_y: i32) -> Seq<Point2> {
        let mut points = Seq::new();
        if (start_x - end_x).abs() > (start_y - end_y).abs() {
            // go width
            for i in 0..=(start_x - end_x).abs() {
                points.add(Point2::new(start_x + i * Mathf::sign((end_x - start_x) as f32), start_y));
            }
        } else {
            // go height
            for i in 0..=(start_y - end_y).abs() {
                points.add(Point2::new(start_x, start_y + i * Mathf::sign((end_y - start_y) as f32)));
            }
        }
        points
    }

    /// Normalize two points into a rectangle.
    /// `normalizeRectangle(int startX, int startY, int endX, int endY, int blockSize)`
    pub fn normalize_rectangle(start_x: i32, start_y: i32, end_x: i32, end_y: i32, block_size: i32) -> Seq<Point2> {
        let mut points = Seq::new();

        let (min_x, min_y, max_x, max_y) = (start_x.min(end_x), start_y.min(end_y), start_x.max(end_x), start_y.max(end_y));

        let mut y = 0;
        while y <= max_y - min_y {
            let mut x = 0;
            while x <= max_x - min_x {
                points.add(Point2::new(
                    start_x + x * Mathf::sign((end_x - start_x) as f32),
                    start_y + y * Mathf::sign((end_y - start_y) as f32),
                ));
                x += block_size;
            }
            y += block_size;
        }

        points
    }

    /// `upgradeLine(int startX, int startY, int endX, int endY)`
    pub fn upgrade_line(start_x: i32, start_y: i32, end_x: i32, end_y: i32) -> Seq<Point2> {
        let mut closed = IntSet::new();
        let mut points = Seq::new();
        let mut build = Vars::world().build(start_x, start_y);
        points.add(Point2::new(start_x, start_y));
        while let Some(b) = build.clone() {
            let Some(chain) = b.as_chained_building() else { break };
            let tile = b.tile();
            if !((tile.xi() != end_x || tile.yi() != end_y) && closed.add(b.id())) {
                break;
            }
            let Some(next) = chain.next() else {
                return Self::pathfind_line(true, start_x, start_y, end_x, end_y);
            };
            let t = next.tile();
            points.add(Point2::new(t.xi(), t.yi()));
            build = Some(next);
        }
        points
    }

    /// Calculates optimal node placement for nodes with spacing. Used for bridges and power nodes.
    /// `calculateNodes(Seq<Point2> points, Block block, int rotation, Boolf2<Point2, Point2> overlapper)`
    pub fn calculate_nodes(points: &mut Seq<Point2>, block: &'static dyn BlockT, rotation: i32, overlapper: impl Fn(&Point2, &Point2) -> bool) {
        let team = Vars::player().team();
        let mut base: Seq<Point2> = Seq::new();
        for i in 0..points.size() {
            let p = *points.get(i);
            // `p == points.first()` compares identities in Java: with distinct list entries it is the index
            if i == 0 || i == points.size() - 1 || Build::valid_place(block, team, p.x, p.y, rotation) {
                base.add(p);
            }
        }
        let mut result: Seq<Point2> = Seq::new();
        let mut added_last = false;

        let mut i = 0;
        'outer: while i < base.size() {
            let point = *base.get(i);
            result.add(point);
            if i == base.size() - 1 {
                added_last = true;
            }

            // find the furthest node that overlaps this one
            let mut j = base.size() - 1;
            while j > i {
                let other = *base.get(j);
                let over = overlapper(&point, &other);

                if over {
                    // add node to list and start searching for node that overlaps the next one
                    i = j;
                    continue 'outer;
                }
                j -= 1;
            }

            // if it got here, that means nothing was found. try to proceed to the next node anyway
            i += 1;
        }

        if !added_last && !base.is_empty() {
            result.add(*base.peek());
        }

        points.clear();
        points.add_all(&result);
    }

    /// `isSidePlace(Seq<BuildPlan> plans)`
    pub fn is_side_place(plans: &Seq<Rc<BuildPlan>>) -> bool {
        plans.size() > 1 && {
            let (a, b) = (plans.first(), plans.get(1));
            Mathf::mod_int(Tile::relative_to_static(a.x.get(), a.y.get(), b.x.get(), b.y.get()) as i32 - a.rotation.get(), 2) == 1
        }
    }

    /// `calculateBridges(Seq<BuildPlan> plans, ItemBridge bridge)`
    pub fn calculate_bridges(plans: &mut Seq<Rc<BuildPlan>>, bridge: &'static ItemBridge) {
        Self::calculate_bridges_avoid(plans, bridge, false, &|_| false);
    }

    /// `calculateBridges(Seq<BuildPlan> plans, BridgePlacer bridge, boolean hasJunction, Boolf<Block> avoid)`
    fn calculate_bridges_placer(plans: &mut Seq<Rc<BuildPlan>>, bridge: &dyn BridgePlacer, has_junction: bool, avoid: &dyn Fn(&'static dyn BlockT) -> bool) {
        // common checks
        if Self::is_side_place(plans) || plans.size() == 0 {
            return;
        }

        // check for orthogonal placement + unlocked state
        if !(plans.first().x.get() == plans.peek().x.get() || plans.first().y.get() == plans.peek().y.get()) || !bridge.unlocked_now() {
            return;
        }

        Self::smart_calculate_bridges(plans, bridge, has_junction, avoid);
    }

    /// `smartCalculateBridges(Seq<BuildPlan> plans, BridgePlacer bridge, boolean hasJunction, Boolf<Block> avoid)`
    fn smart_calculate_bridges(plans: &mut Seq<Rc<BuildPlan>>, bridge: &dyn BridgePlacer, has_junction: bool, avoid: &dyn Fn(&'static dyn BlockT) -> bool) {
        let team = Vars::player().team();
        let first = plans.first().clone();
        let placeable = |plan: &Rc<BuildPlan>| -> bool {
            (plan.placeable(team) || plan.tile().is_some_and(|t| plan.block.get().is_some_and(|b| same(t.block(), b))))
                && !(!Rc::ptr_eq(plan, &first)
                    && plan.build().is_some_and(|b| b.rotation() != plan.rotation.get())
                    && avoid(plan.tile().expect("tile").block()))
        };

        let mut result: Vec<Rc<BuildPlan>> = Vec::new();

        // Use DP for smarter bridge placement
        const CONVEYOR_COST: i32 = 3;
        const JUNCTION_COST: i32 = 30;
        const BRIDGE_COST: i32 = 200;
        const BRIDGE_OVER_EMPTY_PENALTY: i32 = 5;
        const INF_COST: i32 = i32::MAX / 2; // Avoid overflow when adding

        let n = plans.size();
        let nu = n as usize;
        let mut dp = vec![INF_COST; 2 * nu];
        let mut parent = vec![-1i32; 2 * nu];
        dp[0] = 0;
        dp[nu] = BRIDGE_COST;

        for i in 1..nu {
            let cur = plans.get(i as i32).clone();
            let can_place = placeable(&cur);
            let need_junction = has_junction && cur.tile().is_none_or(|t| avoid(t.block()));

            if !can_place && !need_junction {
                continue;
            }

            if can_place {
                dp[i] = dp[i - 1] + CONVEYOR_COST;
            } else {
                dp[i] = dp[i - 1] + JUNCTION_COST;
            }
            parent[i] = i as i32 - 1;

            if dp[i] < INF_COST && can_place {
                dp[nu + i] = dp[i] + BRIDGE_COST;
                parent[nu + i] = i as i32 - 1;
            }

            // Consider bridges from all previous positions
            if i >= 2 && can_place {
                let mut empty_penalty = 0;
                if placeable(plans.get(i as i32 - 1)) {
                    empty_penalty += BRIDGE_OVER_EMPTY_PENALTY;
                }

                let mut j = i as i32 - 2;
                while j >= 0 {
                    let other = plans.get(j);
                    if !bridge.positions_valid(cur.x.get(), cur.y.get(), other.x.get(), other.y.get()) {
                        break; // No need to check further back if this one is out of range
                    }

                    if placeable(other) {
                        let cost = dp[nu + j as usize] + BRIDGE_COST + empty_penalty;
                        if dp[nu + i] > cost {
                            dp[nu + i] = cost;
                            parent[nu + i] = j;
                        }
                        empty_penalty += BRIDGE_OVER_EMPTY_PENALTY;
                    }
                    j -= 1;
                }
            }

            if dp[nu + i] < dp[i] {
                dp[i] = dp[nu + i];
                parent[i] = parent[nu + i];
            }

            if can_place && dp[i] >= INF_COST {
                // Unable to connect, restart a new segment
                dp[i] = 0;
                dp[nu + i] = BRIDGE_COST;
            }
        }

        // Backtrack to assign bridges
        let mut bridge_mode = 0usize;
        let mut i = n - 1;
        while i >= 0 {
            let cur = plans.get(i).clone();
            let p = parent[bridge_mode + i as usize];

            if p == -1 || p == i - 1 {
                // No connection, connected by conveyor, or junction, no bridge needed
                result.push(cur);
                bridge_mode = 0;
                i -= 1;
            } else {
                // Connected by bridge, assign it
                let other = plans.get(p);
                bridge.apply_to_plans(&cur, other);
                result.push(cur);
                i = p;
                bridge_mode = nu;
            }
        }

        result.reverse();
        plans.clear();
        for r in result {
            plans.add(r);
        }
    }

    /// `calculateBridges(Seq<BuildPlan> plans, ItemBridge bridge, boolean hasJunction, Boolf<Block> avoid)`
    pub fn calculate_bridges_avoid(plans: &mut Seq<Rc<BuildPlan>>, bridge: &'static ItemBridge, has_junction: bool, avoid: &dyn Fn(&'static dyn BlockT) -> bool) {
        Self::calculate_bridges_placer(plans, &ItemBridgePlacer::new(bridge), has_junction, avoid);
    }

    /// `calculateBridges(Seq<BuildPlan> plans, DirectionBridge bridge, boolean hasJunction, Boolf<Block> avoid)`
    pub fn calculate_bridges_direction(plans: &mut Seq<Rc<BuildPlan>>, bridge: &'static DirectionBridge, has_junction: bool, avoid: &dyn Fn(&'static dyn BlockT) -> bool) {
        Self::calculate_bridges_placer(plans, &DirectionBridgePlacer::new(bridge), has_junction, avoid);
    }

    /// `tileHeuristic(Tile tile, Tile other)`
    fn tile_heuristic(parents: &IntIntMap, tile: &Tile, other: &Tile) -> f32 {
        let block = InputHandler::block();

        if (!other.block().always_replace.get() && !block.is_some_and(|b| b.can_replace(other.block()))) || other.floor().is_deep() {
            return 20.0;
        } else if parents.contains_key(tile.pos()) {
            let prev = Vars::world().tile_pos(parents.get_or(tile.pos(), 0));
            if let Some(prev) = prev {
                if tile.relative_to_tile(&prev) != other.relative_to_tile(tile) {
                    return 8.0;
                }
            }
        }
        1.0
    }

    /// `distanceHeuristic(int x1, int y1, int x2, int y2)`
    fn distance_heuristic(x1: i32, y1: i32, x2: i32, y2: i32) -> f32 {
        ((x1 - x2).abs() + (y1 - y2).abs()) as f32
    }

    /// `validNode(Tile tile, Tile other)`
    fn valid_node(_tile: &Tile, other: &Tile) -> bool {
        let block = InputHandler::block();
        if block.is_some_and(|b| b.can_replace(other.block())) {
            true
        } else {
            other.block().always_replace.get()
        }
    }

    /// `astar(int startX, int startY, int endX, int endY)`: the path is appended to `points`.
    fn astar(start_x: i32, start_y: i32, end_x: i32, end_y: i32, points: &mut Seq<Point2>) -> bool {
        let start = Vars::world().tile(start_x, start_y);
        let end = Vars::world().tile(end_x, end_y);
        let (Some(start), Some(end)) = (start, end) else { return false };
        if Rc::ptr_eq(&start, &end) {
            return false;
        }

        STATICS.with(|st| {
            let mut st = st.borrow_mut();
            st.costs.clear();
            st.closed.clear();
            st.parents.clear();
        });

        let node_limit = 1000;
        let mut total_nodes = 0;

        // the comparator reads `costs`, which the loop below mutates between queue operations
        let (ex, ey) = (end.xi(), end.yi());
        let queue_cmp: Rc<dyn Fn(&Rc<Tile>, &Rc<Tile>) -> i32> = Rc::new(move |a, b| {
            STATICS.with(|st| {
                let st = st.borrow();
                float_compare(
                    st.costs.get_or(a.pos(), 0.0) + Self::distance_heuristic(a.xi(), a.yi(), ex, ey),
                    st.costs.get_or(b.pos(), 0.0) + Self::distance_heuristic(b.xi(), b.yi(), ex, ey),
                )
            })
        });
        let mut queue: PQueue<Rc<Tile>> = PQueue::with_comparator(10, queue_cmp);
        queue.add(start.clone());
        let mut found = false;
        while !queue.empty() && {
            let ok = total_nodes < node_limit;
            total_nodes += 1;
            ok
        } {
            let next = queue.poll().expect("tile");
            let base_cost = STATICS.with(|st| st.borrow().costs.get_or(next.pos(), 0.0));
            if Rc::ptr_eq(&next, &end) {
                found = true;
                break;
            }
            STATICS.with(|st| st.borrow_mut().closed.add(Point2::pack(next.xi(), next.yi())));
            for point in d4.iter() {
                let (newx, newy) = (next.xi() + point.x, next.yi() + point.y);
                let child = Vars::world().tile(newx, newy);
                if let Some(child) = child {
                    if Self::valid_node(&next, &child) {
                        let added = STATICS.with(|st| st.borrow_mut().closed.add(child.pos()));
                        if added {
                            let cost = STATICS.with(|st| Self::tile_heuristic(&st.borrow().parents, &next, &child)) + base_cost;
                            STATICS.with(|st| {
                                let mut st = st.borrow_mut();
                                st.parents.put(child.pos(), next.pos());
                                st.costs.put(child.pos(), cost);
                            });
                            queue.add(child);
                        }
                    }
                }
            }
        }

        if !found {
            return false;
        }
        let mut total = 0;

        points.add(Point2::new(end_x, end_y));

        let mut current = Some(end);
        while current.as_ref().is_some_and(|c| !Rc::ptr_eq(c, &start)) && {
            let ok = total < node_limit;
            total += 1;
            ok
        } {
            let Some(cur) = current.take() else { return false };
            let new_pos = STATICS.with(|st| st.borrow().parents.get_or(cur.pos(), -1));

            if new_pos == -1 {
                return false;
            }

            points.add(Point2::unpack(new_pos));
            current = Vars::world().tile_pos(new_pos);
        }

        points.reverse();

        true
    }

    /// Normalizes a placement area and returns the result, ready to be used for drawing a rectangle.
    /// Returned x2 and y2 will *always* be greater than x and y.
    /// `normalizeDrawArea(Block block, int startx, int starty, int endx, int endy, boolean snap, int maxLength, float scaling)`
    pub fn normalize_draw_area(block: &dyn BlockT, startx: i32, starty: i32, endx: i32, endy: i32, snap: bool, max_length: i32, scaling: f32) -> NormalizeDrawResult {
        let result = Self::normalize_area(startx, starty, endx, endy, 0, snap, max_length);
        let tilesize = Vars::tilesize as f32;

        let offset = block.offset.get();
        let size = block.size.get() as f32;

        let mut r = NormalizeDrawResult { x: result.x as f32 * tilesize, y: result.y as f32 * tilesize, x2: result.x2 as f32 * tilesize, y2: result.y2 as f32 * tilesize };

        r.x -= size * scaling * tilesize / 2.0;
        r.x2 += size * scaling * tilesize / 2.0;

        r.y -= size * scaling * tilesize / 2.0;
        r.y2 += size * scaling * tilesize / 2.0;

        r.x += offset;
        r.y += offset;
        r.x2 += offset;
        r.y2 += offset;

        r
    }

    /// Normalizes a placement area and returns the result.
    /// Returned x2 and y2 will *always* be greater than x and y.
    /// `normalizeArea(int tilex, int tiley, int endx, int endy, int rotation, boolean snap, int maxLength)`
    pub fn normalize_area(mut tilex: i32, mut tiley: i32, mut endx: i32, mut endy: i32, mut rotation: i32, snap: bool, max_length: i32) -> NormalizeResult {
        if snap {
            if (tilex - endx).abs() > (tiley - endy).abs() {
                endy = tiley;
            } else {
                endx = tilex;
            }
        }

        if max_length > 0 {
            if (endx - tilex).abs() > max_length {
                endx = Mathf::sign((endx - tilex) as f32) * max_length + tilex;
            }

            if (endy - tiley).abs() > max_length {
                endy = Mathf::sign((endy - tiley) as f32) * max_length + tiley;
            }
        }

        let (dx, dy) = (endx - tilex, endy - tiley);

        if dx.abs() > dy.abs() {
            rotation = if dx >= 0 { 0 } else { 2 };
        } else if dx.abs() < dy.abs() {
            rotation = if dy >= 0 { 1 } else { 3 };
        }

        if endx < tilex {
            std::mem::swap(&mut endx, &mut tilex);
        }
        if endy < tiley {
            std::mem::swap(&mut endy, &mut tiley);
        }

        NormalizeResult { x: tilex, y: tiley, x2: endx, y2: endy, rotation }
    }
}
