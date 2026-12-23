// port of: Mindustry-160.8/core/src/mindustry/game/Teams.java


//! Port notes: the team data are shared objects (`Rc<TeamData>`, fields `Cell`/`RefCell`) reached through
//! `team.data()` (`state.teams.get(team)`). Cores are the buildings of `CoreBlock` (`Rc<dyn Buildingc>`; the Java type
//! `CoreBuild`). `buildingTypes` (an `ObjectMap` keyed by blocks, hashed by identity in Java) is keyed by block id.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::quad_tree::QuadTree;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_int_map::IntIntMap;
use arc_core::struct_::int_map::IntMap;
use arc_core::struct_::seq::Seq;
use arc_core::util::time::Time;

use crate::core::world::World;
use crate::game::team::Team;
use crate::gen_::{Buildingc, Groups, Playerc, Unitc};
use crate::io::type_io::JObj;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use crate::world::block::BlockT;

fn same_data(a: &Rc<TeamData>, b: &Rc<TeamData>) -> bool {
    Rc::ptr_eq(a, b)
}

/// Class for various team-based utilities.
pub struct Teams {
    /// Maps team IDs to team data.
    pub(crate) map: RefCell<Vec<Option<Rc<TeamData>>>>,
    /// Active teams.
    pub active: RefCell<Vec<Rc<TeamData>>>,
    /// Teams with block or unit presence.
    pub present: RefCell<Vec<Rc<TeamData>>>,
    /// Current boss units.
    pub bosses: RefCell<Vec<Rc<dyn Unitc>>>,
}

impl Default for Teams {
    fn default() -> Self {
        Self::new()
    }
}

impl Teams {
    /// `Teams()`
    pub fn new() -> Teams {
        let t = Teams { map: RefCell::new(vec![None; 256]), active: RefCell::new(Vec::new()), present: RefCell::new(Vec::new()), bosses: RefCell::new(Vec::new()) };
        let crux = t.get(Team::crux());
        t.active.borrow_mut().push(crux);
        t
    }

    /// `closestEnemyCore(float x, float y, Team team)`
    pub fn closest_enemy_core(&self, x: f32, y: f32, team: &'static Team) -> Option<Rc<dyn Buildingc>> {
        let mut closest = None;
        let mut closest_dst = f32::MAX;
        let enemies = self.get(team).core_enemies.borrow().clone();
        for enemy in enemies {
            for core in self.get(enemy).cores.borrow().iter() {
                let dst = Mathf::dst2(x, y, core.get_x(), core.get_y());
                if closest_dst > dst {
                    closest = Some(core.clone());
                    closest_dst = dst;
                }
            }
        }
        closest
    }

    /// `closestCore(float x, float y, Team team)`
    pub fn closest_core(&self, x: f32, y: f32, team: &'static Team) -> Option<Rc<dyn Buildingc>> {
        // `Geometry.findClosest`: the first of the closest
        let data = self.get(team);
        let cores = data.cores.borrow();
        let mut closest: Option<&Rc<dyn Buildingc>> = None;
        let mut cdist = 0.0;
        for c in cores.iter() {
            let dist = c.dst2_xy(x, y);
            if closest.is_none() || dist < cdist {
                closest = Some(c);
                cdist = dist;
            }
        }
        closest.cloned()
    }

    /// `anyEnemyCoresWithinBuildRadius(Team team, float x, float y)`
    pub fn any_enemy_cores_within_build_radius(&self, team: &'static Team, x: f32, y: f32) -> bool {
        let active = self.active.borrow().clone();
        for data in active {
            if !std::ptr::eq(team, data.team) && data.team.rules().protect_cores {
                for tile in data.cores.borrow().iter() {
                    if tile.within_xy(x, y, Vars::state().rules.build_radius(tile.team()) + Vars::tilesize as f32) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// `anyEnemyCoresWithin(Team team, float x, float y, float radius)`
    pub fn any_enemy_cores_within(&self, team: &'static Team, x: f32, y: f32, radius: f32) -> bool {
        let active = self.active.borrow().clone();
        for data in active {
            if !std::ptr::eq(team, data.team) && data.team.rules().protect_cores {
                for tile in data.cores.borrow().iter() {
                    if tile.within_xy(x, y, radius) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// `eachEnemyCore(Team team, Cons<Building> ret)`
    pub fn each_enemy_core(&self, team: &'static Team, mut ret: impl FnMut(&Rc<dyn Buildingc>)) {
        let active = self.active.borrow().clone();
        for data in active {
            if !std::ptr::eq(team, data.team) {
                let cores = data.cores.borrow().clone();
                for tile in &cores {
                    ret(tile);
                }
            }
        }
    }

    /// Returns team data by type.
    /// `get(Team team)`
    pub fn get(&self, team: &'static Team) -> Rc<TeamData> {
        let id = team.id as usize;
        if let Some(data) = &self.map.borrow()[id] {
            return data.clone();
        }
        let data = Rc::new(TeamData::new(team));
        self.map.borrow_mut()[id] = Some(data.clone());
        data
    }

    /// `getOrNull(Team team)`
    pub fn get_or_null(&self, team: &'static Team) -> Option<Rc<TeamData>> {
        self.map.borrow()[team.id as usize].clone()
    }

    /// `playerCores()`
    pub fn player_cores(&self) -> Vec<Rc<dyn Buildingc>> {
        self.get(Vars::state().rules.default_team).cores.borrow().clone()
    }

    /// Do not modify!
    /// `cores(Team team)`
    pub fn cores(&self, team: &'static Team) -> Vec<Rc<dyn Buildingc>> {
        self.get(team).cores.borrow().clone()
    }

    /// Returns whether a team is active, e.g. whether it has any cores remaining.
    /// `isActive(Team team)`
    pub fn is_active(&self, team: &'static Team) -> bool {
        // the enemy wave team is always active
        self.get(team).active()
    }

    /// `canInteract(Team team, Team other)`
    pub fn can_interact(&self, team: &'static Team, other: &'static Team) -> bool {
        std::ptr::eq(team, other) || std::ptr::eq(other, Team::derelict())
    }

    /// Do not modify.
    /// `getActive()`
    pub fn get_active(&self) -> Vec<Rc<TeamData>> {
        self.active.borrow_mut().retain(|t| t.active());
        self.active.borrow().clone()
    }

    /// `updateActive(Team team)`
    pub fn update_active(&self, team: &'static Team) {
        let data = self.get(team);
        // register in active list if needed
        if data.active() && !self.active.borrow().iter().any(|d| same_data(d, &data)) {
            self.active.borrow_mut().push(data);
            self.update_enemies();
        }
    }

    /// `registerCore(CoreBuild core)`
    pub fn register_core(&self, core: Rc<dyn Buildingc>) {
        let data = self.get(core.team());
        // add core if not present
        if !data.cores.borrow().iter().any(|c| Rc::ptr_eq(c, &core)) {
            data.cores.borrow_mut().push(core);
        }

        // register in active list if needed
        if data.active() && !self.active.borrow().iter().any(|d| same_data(d, &data)) {
            self.active.borrow_mut().push(data);
            self.update_enemies();
        }
    }

    /// `unregisterCore(CoreBuild entity)`
    pub fn unregister_core(&self, entity: &Rc<dyn Buildingc>) {
        let data = self.get(entity.team());
        {
            let mut cores = data.cores.borrow_mut();
            if let Some(i) = cores.iter().position(|c| Rc::ptr_eq(c, entity)) {
                cores.remove(i);
            }
        }
        // unregister in active list
        if !data.active() {
            {
                let mut active = self.active.borrow_mut();
                if let Some(i) = active.iter().position(|d| same_data(d, &data)) {
                    active.remove(i);
                }
            }
            self.update_enemies();
        }
    }

    /// `count(Unit unit)` (private)
    fn count(&self, unit: &Rc<dyn Unitc>) {
        unit.team().data().update_count(Some(unit.type_()), 1);

        if let Some(pay) = unit.as_payloadc() {
            let units: Vec<Rc<dyn Unitc>> = pay
                .payloads()
                .iter()
                .filter_map(|p| p.as_any().downcast_ref::<crate::world::blocks::payloads::unit_payload::UnitPayload>().map(|u| u.unit.clone()))
                .collect();
            for u in units {
                self.count(&u);
            }
        }
    }

    /// `updateTeamStats()`
    pub fn update_team_stats(&self) {
        self.present.borrow_mut().clear();
        self.bosses.borrow_mut().clear();

        for team in Team::all().iter().flatten() {
            let data = team.data();
            data.present_flag.set(!data.buildings.borrow().is_empty());
            data.unit_count.set(0);
            data.units.borrow_mut().clear();
            data.players.borrow_mut().clear();
            if let Some(first) = data.cores.borrow().first() {
                *data.last_core.borrow_mut() = Some(first.clone());
            }

            if let Some(tree) = &mut *data.unit_tree.borrow_mut() {
                tree.clear();
            }

            if let Some(counts) = &mut *data.type_counts.borrow_mut() {
                counts.fill(0);
            }

            // clear old unit records
            if let Some(by_type) = &mut *data.units_by_type.borrow_mut() {
                for s in by_type.iter_mut().flatten() {
                    s.clear();
                }
            }
        }

        // TODO this is slow and dumb
        for unit in Groups::unit().iter() {
            let ty = unit.type_();
            let data = unit.team().data();
            data.tree().insert(unit.clone());
            data.units.borrow_mut().push(unit.clone());
            data.present_flag.set(true);

            if std::ptr::eq(unit.team(), Vars::state().rules.wave_team) && unit.is_boss() {
                self.bosses.borrow_mut().push(unit.clone());
            }

            let id = ty.id.get() as usize;
            {
                let mut by_type = data.units_by_type.borrow_mut();
                if by_type.as_ref().is_none_or(|b| b.len() <= id) {
                    *by_type = Some(vec![None; Vars::content().units().len()]);
                }
                let by_type = by_type.as_mut().unwrap();
                by_type[id].get_or_insert_with(Vec::new).push(unit.clone());
            }

            self.count(&unit);
        }

        for player in Groups::player().iter() {
            player.team().data().players.borrow_mut().push(player.clone());
        }

        // update presence of each team.
        for team in Team::all().iter().flatten() {
            let data = team.data();
            if data.present_flag.get() || data.active() {
                self.present.borrow_mut().push(data);
            }
        }
    }

    /// `updateEnemies()` (private)
    fn update_enemies(&self) {
        let state = Vars::state();
        if state.rules.waves {
            let wave = self.get(state.rules.wave_team);
            if !self.active.borrow().iter().any(|d| same_data(d, &wave)) {
                self.active.borrow_mut().push(wave);
            }
        }

        let active = self.active.borrow().clone();
        for data in &active {
            let mut enemies = Vec::new();

            for other in &active {
                if !std::ptr::eq(data.team, other.team) {
                    enemies.push(other.team);
                }
            }

            *data.core_enemies.borrow_mut() = enemies;
        }
    }
}

/// `Teams.TeamData`
pub struct TeamData {
    pub team: &'static Team,
    present_flag: Cell<bool>,
    clustered_counts: RefCell<IntIntMap>,
    last_cluster_update_timer: Cell<f32>,
    /// Enemies with cores or spawn points.
    pub core_enemies: RefCell<Vec<&'static Team>>,
    /// Planned blocks for drones. This is usually only blocks that have been broken.
    pub plans: RefCell<VecDeque<BlockPlan>>,
    /// Handles building "bases".
    pub build_ai: RefCell<Option<Rc<crate::ai::base_builder_ai::BaseBuilderAI>>>,
    /// `rtsAi`
    pub rts_ai: RefCell<Option<Rc<crate::ai::rts_ai::RtsAI>>>,
    /// List of live cores of this team.
    pub cores: RefCell<Vec<Rc<dyn Buildingc>>>,
    /// Last known live core of this team.
    pub last_core: RefCell<Option<Rc<dyn Buildingc>>>,
    /// Quadtree for all buildings of this team. Null if not active.
    pub building_tree: RefCell<Option<QuadTree<Rc<dyn Buildingc>>>>,
    /// Turrets by range. Null if not active.
    pub turret_tree: RefCell<Option<QuadTree<Rc<dyn Buildingc>>>>,
    /// Quadtree for units of this team. Do not access directly.
    pub unit_tree: RefCell<Option<QuadTree<Rc<dyn Unitc>>>>,
    /// Current unit cap. Do not modify externally.
    pub unit_cap: Cell<i32>,
    /// Total unit count.
    pub unit_count: Cell<i32>,
    /// Counts for each type of unit. Do not access directly.
    pub type_counts: RefCell<Option<Vec<i32>>>,
    /// Cached buildings by type (keyed by block id).
    pub building_types: RefCell<IntMap<Vec<Rc<dyn Buildingc>>>>,
    /// Units of this team. Updated each frame.
    pub units: RefCell<Vec<Rc<dyn Unitc>>>,
    /// Same as units, but players.
    pub players: RefCell<Vec<Rc<dyn Playerc>>>,
    /// All buildings. Updated on team change / building addition or removal. Includes even buildings that do not update().
    pub buildings: RefCell<Vec<Rc<dyn Buildingc>>>,
    /// Units of this team by type. Updated each frame.
    pub units_by_type: RefCell<Option<Vec<Option<Vec<Rc<dyn Unitc>>>>>>,
}

impl TeamData {
    /// Destroys this team's presence on the map, killing part of its buildings and converting everything to 'derelict'.
    /// `destroyToDerelict()`
    pub fn destroy_to_derelict(&self) {
        // grab all buildings from quadtree.
        let mut builds: Seq<Rc<dyn Buildingc>> = Seq::new();
        if let Some(tree) = self.building_tree.borrow().as_ref() {
            tree.get_objects(&mut builds);
        }

        // no remaining blocks, cease building if applicable
        self.plans.borrow_mut().clear();

        // convert all team tiles to neutral, randomly killing them
        for b in builds.iter() {
            if b.block().privileged.get() {
                continue;
            }

            if b.find_class::<crate::world::blocks::storage::core_block::CoreBuild>().is_some() {
                b.kill();
            } else {
                self.schedule_derelict(b);
            }
        }

        self.finish_schedule_derelict();

        // kill all units randomly
        let units: Vec<Rc<dyn Unitc>> = self.units.borrow().clone();
        let team = self.team;
        for u in units {
            Time::run(Mathf::random_range(0.0, 60.0 * 5.0), move || {
                // ensure unit hasn't switched teams for whatever reason
                if std::ptr::eq(u.team(), team) {
                    u.kill();
                }
            });
        }
    }

    /// Make all buildings within this range derelict/explode.
    /// `timeDestroy(float x, float y, float range)`
    pub fn time_destroy(&self, x: f32, y: f32, range: f32) {
        let mut builds: Seq<Rc<dyn Buildingc>> = Seq::new();
        if let Some(tree) = self.building_tree.borrow().as_ref() {
            tree.intersect(x - range, y - range, range * 2.0, range * 2.0, &mut builds);
        }

        for build in builds.iter() {
            if !build.block().privileged.get() && build.within_xy(x, y, range) && !self.cores.borrow().iter().any(|c| c.within_pos(build.as_posc().unwrap(), range)) {
                self.schedule_derelict(build);
            }
        }
        self.finish_schedule_derelict();

        // do block replacements in a radius
        if let Some(sector) = Vars::state().get_sector() {
            let replacements = sector.planet.sector_capture_replacements.borrow().clone();
            let any = replacements.iter().any(|(k, _)| Vars::indexer().is_block_present(*k));
            if any {
                let world = Vars::world();
                Geometry::circle_bounded(World::to_tile(x), World::to_tile(y), world.width(), world.height(), Mathf::round(range / Vars::tilesize as f32), |tx, ty| {
                    let t = world.raw_tile(tx, ty);
                    let floor: &'static dyn BlockT = t.floor();
                    let result = replacements.iter().find(|(k, _)| std::ptr::addr_eq(*k as *const dyn BlockT, floor as *const dyn BlockT)).map(|(_, v)| *v);
                    if let Some(result) = result {
                        if !self.cores.borrow().iter().any(|c| c.within_pos(&*t, range)) {
                            t.set_floor(result);
                        }
                    }
                });
            }
        }
    }

    fn schedule_derelict(&self, build: &Rc<dyn Buildingc>) {
        // queue block to be handled later, avoid packet spam
        DERELICT_BUFFER.with(|b| b.borrow_mut().push(build.pos()));

        if build.get_payload().is_some_and(|p| p.as_any().downcast_ref::<UnitPayload>().is_some()) {
            crate::gen_::Call::destroy_payload(Some(build.clone()));
        }

        if Mathf::chance(0.2) {
            let b = build.clone();
            Time::run(Mathf::random_range(0.0, 60.0 * 6.0), move || b.kill());
        }
        // don't bother checking previous for performance reasons
        build.add_plan_ignore(false, true);
    }

    fn finish_schedule_derelict(&self) {
        let all: Vec<i32> = DERELICT_BUFFER.with(|b| std::mem::take(&mut *b.borrow_mut()));
        for chunk in all.chunks(1000) {
            crate::gen_::call::Call::set_teams(chunk.to_vec(), Some(Team::derelict()));
        }
    }

    const CLUSTER_CHUNK_SIZE: f32 = 70.0;

    /// `TeamData(Team team)`
    pub fn new(team: &'static Team) -> TeamData {
        TeamData {
            team,
            present_flag: Cell::new(false),
            clustered_counts: RefCell::new(IntIntMap::new()),
            last_cluster_update_timer: Cell::new(-100.0),
            core_enemies: RefCell::new(Vec::new()),
            plans: RefCell::new(VecDeque::with_capacity(16)),
            build_ai: RefCell::new(None),
            rts_ai: RefCell::new(None),
            cores: RefCell::new(Vec::new()),
            last_core: RefCell::new(None),
            building_tree: RefCell::new(None),
            turret_tree: RefCell::new(None),
            unit_tree: RefCell::new(None),
            unit_cap: Cell::new(0),
            unit_count: Cell::new(0),
            type_counts: RefCell::new(None),
            building_types: RefCell::new(IntMap::new()),
            units: RefCell::new(Vec::new()),
            players: RefCell::new(Vec::new()),
            buildings: RefCell::new(Vec::new()),
            units_by_type: RefCell::new(None),
        }
    }

    /// `getBuildings(Block block)`
    pub fn get_buildings(&self, block: &'static dyn BlockT) -> Vec<Rc<dyn Buildingc>> {
        self.building_types.borrow_mut().get_or_insert_with(block.id.get() as i32, Vec::new).clone()
    }

    /// `getCount(Block block)`
    pub fn get_count(&self, block: &'static dyn BlockT) -> i32 {
        self.building_types.borrow().get(block.id.get() as i32).map_or(0, |r| r.len() as i32)
    }

    /// this is just an alias for consistency
    /// `getUnits(UnitType type)`
    pub fn get_units(&self, ty: &'static dyn UnitTypeT) -> Option<Vec<Rc<dyn Unitc>>> {
        self.unit_cache(ty)
    }

    /// `unitCache(UnitType type)`
    pub fn unit_cache(&self, ty: &'static dyn UnitTypeT) -> Option<Vec<Rc<dyn Unitc>>> {
        let by_type = self.units_by_type.borrow();
        by_type.as_ref()?.get(ty.id.get() as usize)?.clone()
    }

    /// `updateCount(UnitType type, int amount)`
    pub fn update_count(&self, ty: Option<&'static dyn UnitTypeT>, amount: i32) {
        let Some(ty) = ty else { return };
        self.unit_count.set((amount + self.unit_count.get()).max(0));
        let id = ty.id.get() as usize;
        let mut counts = self.type_counts.borrow_mut();
        let size = Vars::content().units().len();
        if counts.as_ref().is_none_or(|c| c.len() <= id) {
            let mut v = counts.take().unwrap_or_default();
            v.resize(size, 0);
            *counts = Some(v);
        }
        let counts = counts.as_mut().unwrap();
        counts[id] = (amount + counts[id]).max(0);
    }

    /// `tree()`
    pub fn tree(&self) -> std::cell::RefMut<'_, QuadTree<Rc<dyn Unitc>>> {
        let mut t = self.unit_tree.borrow_mut();
        if t.is_none() {
            let mut r = Rect::default();
            Vars::world().get_quad_bounds(&mut r);
            *t = Some(QuadTree::with_hitbox(r, Rc::new(|u: &Rc<dyn Unitc>, out: &mut Rect| u.hitbox(out))));
        }
        std::cell::RefMut::map(t, |t| t.as_mut().unwrap())
    }

    /// `countType(UnitType type)`
    pub fn count_type(&self, ty: &'static dyn UnitTypeT) -> i32 {
        let counts = self.type_counts.borrow();
        match &*counts {
            Some(c) if c.len() > ty.id.get() as usize => c[ty.id.get() as usize],
            _ => 0,
        }
    }

    /// `active()`
    pub fn active(&self) -> bool {
        let state = Vars::state();
        (std::ptr::eq(self.team, state.rules.wave_team) && state.rules.waves)
            || !self.cores.borrow().is_empty()
            || !self.buildings.borrow().is_empty()
            || (std::ptr::eq(self.team, Team::neoplastic()) && !self.units.borrow().is_empty())
    }

    /// `hasCore()`
    pub fn has_core(&self) -> bool {
        !self.cores.borrow().is_empty()
    }

    /// @return whether this team has any cores (standard team), or any hearts (neoplasm).
    /// `isAlive()`
    pub fn is_alive(&self) -> bool {
        self.has_core()
    }

    /// `noCores()`
    pub fn no_cores(&self) -> bool {
        self.cores.borrow().is_empty()
    }

    /// `core()`
    pub fn core(&self) -> Option<Rc<dyn Buildingc>> {
        self.cores.borrow().first().cloned()
    }

    /// @return whether this team is controlled by the AI and builds bases.
    /// `hasAI()`
    pub fn has_ai(&self) -> bool {
        self.team.rules().rts_ai || self.team.rules().build_ai
    }

    /// @return approximate number of clustered ground units at a specific position
    /// `getClustered(float x, float y)`
    pub fn get_clustered(&self, x: f32, y: f32) -> i32 {
        // update based on ticks passed (no increment)
        if Time::get().time > self.last_cluster_update_timer.get() + 10.0 {
            self.last_cluster_update_timer.set(Time::get().time);
            let units = self.units.borrow().clone();
            let mut counts = self.clustered_counts.borrow_mut();
            counts.clear();
            for u in units {
                // clusters are for artillery, which can't hit flying units
                if !u.is_flying() {
                    counts.increment(Self::cluster_key(u.x(), u.y()));
                }
            }
        }
        self.clustered_counts.borrow().get(Self::cluster_key(x, y))
    }

    /// `clusterKey(float x, float y)` (private)
    fn cluster_key(x: f32, y: f32) -> i32 {
        ((Mathf::floor(x / Self::CLUSTER_CHUNK_SIZE) & 0xFFF) << 12) | (Mathf::floor(y / Self::CLUSTER_CHUNK_SIZE) & 0xFFF)
    }
}

thread_local! {
    /// `derelictBuffer`
    static DERELICT_BUFFER: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
}

impl Teams {
    /// `@Remote destroyPayload(Building build)`
    #[mindustry_attrs::remote(called = server, unreliable, packet = "DestroyPayloadCallPacket")]
    pub fn destroy_payload(build: Option<Rc<dyn Buildingc>>) {
        if let Some(build) = build {
            if build.get_payload().is_some_and(|p| p.as_any().downcast_ref::<UnitPayload>().is_some()) {
                if let Some(p) = build.take_payload() {
                    if let Some(unit) = p.as_any().downcast_ref::<UnitPayload>() {
                        unit.dump();
                        unit.unit.killed();
                    }
                }
            }
        }
    }
}

/// Represents a block made by this team that was destroyed somewhere on the map.
/// This does not include deconstructed blocks.
/// `Teams.BlockPlan`
#[derive(Clone)]
pub struct BlockPlan {
    pub x: i16,
    pub y: i16,
    pub rotation: i16,
    pub block: &'static dyn BlockT,
    pub config: Option<JObj>,
    /// (shared by the copies: the builder that works on this plan sees that it was removed)
    pub removed: Rc<Cell<bool>>,
}

impl BlockPlan {
    /// `BlockPlan(int x, int y, short rotation, Block block, Object config)`
    pub fn new(x: i32, y: i32, rotation: i16, block: &'static dyn BlockT, config: Option<JObj>) -> BlockPlan {
        BlockPlan { x: x as i16, y: y as i16, rotation, block, config, removed: Rc::new(Cell::new(false)) }
    }
}
