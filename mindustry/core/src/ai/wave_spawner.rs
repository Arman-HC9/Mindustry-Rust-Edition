// port of: Mindustry-160.8/core/src/mindustry/ai/WaveSpawner.java

// PORT-INCOMPLETE: the network broadcast of `Call.spawnEffect` (the effect is run locally).

//! Port notes: `spawnEffect` (a `@Remote` static) is `WaveSpawner::spawn_effect_remote`; `Tmp.v1` is a local vector.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{self, Mathf};
use arc_core::struct_::seq::Seq;
use arc_core::util::time::Time;

use crate::content::blocks::Blocks;
use crate::content::fx::Fx;
use crate::content::status_effects::StatusEffects;
use crate::core::world::World;
use crate::entities::damage::Damage;
use crate::game::event_type::{TileOverlayChangeEvent, UnitSpawnEvent, WorldLoadEvent};
use crate::game::spawn_group::SpawnGroup;
use crate::gen_::Unitc;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::tile::Tile;

const MARGIN: f32 = 0.0;
const CORE_MARGIN: f32 = Vars::tilesize as f32 * 2.0;
const MAX_STEPS: i32 = 30;

fn same_block(a: &dyn crate::world::block::BlockT, b: &dyn crate::world::block::BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn crate::world::block::BlockT, b as *const dyn crate::world::block::BlockT)
}

/// `WaveSpawner`
pub struct WaveSpawner {
    tmp_count: Cell<i32>,
    spawns: RefCell<Seq<Rc<Tile>>>,
    spawning: Cell<bool>,
    any: Cell<bool>,
    first_spawn: RefCell<Option<Rc<Tile>>>,
}

impl Default for WaveSpawner {
    fn default() -> Self {
        Self::new()
    }
}

impl WaveSpawner {
    /// `WaveSpawner()`: the listeners reach the spawner through `Vars.spawner`.
    pub fn new() -> WaveSpawner {
        Events::on(|_: &WorldLoadEvent| Vars::spawner().reset());

        Events::on(|e: &TileOverlayChangeEvent| {
            let spawner = Vars::spawner();
            if same_block(e.previous, Blocks::spawn()) {
                let mut spawns = spawner.spawns.borrow_mut();
                // `spawns.remove(e.tile)`: the first equal element (unordered seq: swap with the last)
                let i = spawns.index_of_by(|t| Rc::ptr_eq(t, &e.tile));
                if i != -1 {
                    spawns.remove(i);
                }
            }
            if same_block(e.overlay, Blocks::spawn()) {
                spawner.spawns.borrow_mut().add(e.tile.clone());
            }
        });

        WaveSpawner {
            tmp_count: Cell::new(0),
            spawns: RefCell::new(Seq::with_ordered(false)),
            spawning: Cell::new(false),
            any: Cell::new(false),
            first_spawn: RefCell::new(None),
        }
    }

    /// `getFirstSpawn()`
    pub fn get_first_spawn(&self) -> Option<Rc<Tile>> {
        *self.first_spawn.borrow_mut() = None;
        self.each_ground_spawn(|cx, cy| {
            *self.first_spawn.borrow_mut() = Vars::world().tile(cx, cy);
        });
        self.first_spawn.borrow().clone()
    }

    /// `countSpawns()`
    pub fn count_spawns(&self) -> i32 {
        self.spawns.borrow().size()
    }

    /// `getSpawns()`
    pub fn get_spawns(&self) -> Seq<Rc<Tile>> {
        self.spawns.borrow().clone()
    }

    /// `getSpawns().add(tile)` (the Java list is live; `getSpawns` here is a copy)
    pub fn add_spawn(&self, tile: Rc<Tile>) {
        self.spawns.borrow_mut().add(tile);
    }

    /// `getSpawns().contains(tile)` (by identity)
    pub fn has_spawn(&self, tile: &Rc<Tile>) -> bool {
        self.spawns.borrow().iter().any(|t| Rc::ptr_eq(t, tile))
    }

    /// @return true if the player is near a ground spawn point.
    /// `playerNear()`
    pub fn player_near(&self) -> bool {
        let state = Vars::state();
        if !state.has_spawns() {
            return false;
        }
        let player = Vars::player();
        if player.dead() {
            return false;
        }
        let ts = Vars::tilesize as f32;
        let radius = state.rules.drop_zone_radius;
        let wave_team = state.rules.wave_team;
        self.spawns.borrow().contains_by(|g| {
            Mathf::dst(g.x.get() as f32 * ts, g.y.get() as f32 * ts, player.x(), player.y()) < radius && !std::ptr::eq(player.team(), wave_team)
        })
    }

    /// `spawnUnit(SpawnGroup group, float x, float y)`
    pub fn spawn_unit(&self, group: &SpawnGroup, x: f32, y: f32) {
        let state = Vars::state();
        let world = Vars::world();
        group.create_unit_at(
            group.team.unwrap_or(state.rules.wave_team),
            x,
            y,
            Angles::angle(x, y, world.width() as f32 / 2.0 * Vars::tilesize as f32, world.height() as f32 / 2.0 * Vars::tilesize as f32),
            state.wave - 1,
            Some(&|u| Self::spawn_effect(u)),
        );
    }

    /// `spawnEnemies()`
    pub fn spawn_enemies(&self) {
        self.spawning.set(true);

        self.each_ground_spawn_filter(-1, &mut |spawn_x, spawn_y, do_shockwave| {
            if do_shockwave {
                self.do_shockwave(spawn_x, spawn_y);
            }
        });

        let state = Vars::state();
        let wave = state.wave;
        for i in 0..state.rules.spawns.size() {
            let group = state.rules.spawns.get(i).clone();
            if group.type_.is_none() {
                continue;
            }
            // `getSpawned` mutates the group (`spacing = 1`): on the shared one
            let mut spawned = state.rules.spawns.items[i as usize].get_spawned(wave - 1);
            if spawned == 0 {
                continue;
            }

            if state.is_campaign() {
                // when spawning a boss, round down, so 1.5x (hard) * 1 boss does not result in 2 bosses
                let mult = state.get_planet().expect("planet").campaign_rules.borrow().difficulty.enemy_spawn_multiplier();
                let is_boss = group.effect.is_some_and(|e| std::ptr::eq(e, crate::content::status_effects::StatusEffects::boss()));
                spawned = 1.max(if is_boss { (spawned as f32 * mult) as i32 } else { arc_core::math::mathf::Mathf::round(spawned as f32 * mult) });
            }
            let spawnedf = spawned;

            if group.unit_type().unit_type().flying.get() {
                let spread = MARGIN / 1.5;

                self.each_flyer_spawn(group.spawn, &mut |spawn_x, spawn_y| {
                    for _ in 0..spawnedf {
                        self.spawn_unit(&group, spawn_x + Mathf::range(spread), spawn_y + Mathf::range(spread));
                    }
                });
            } else {
                let spread = Vars::tilesize as f32 * 2.0;

                self.each_ground_spawn_filter(group.spawn, &mut |spawn_x, spawn_y, _do_shockwave| {
                    for _ in 0..spawnedf {
                        let mut v1 = Vec2::new(0.0, 0.0);
                        v1.rnd(spread);

                        self.spawn_unit(&group, spawn_x + v1.x, spawn_y + v1.y);
                    }
                });
            }
        }

        Time::run(121.0, || Vars::spawner().spawning.set(false));
    }

    /// `doShockwave(float x, float y)`
    pub fn do_shockwave(&self, x: f32, y: f32) {
        Fx::spawn_shockwave().at_rot(x, y, Vars::state().rules.drop_zone_radius);
        Damage::damage_complete(Some(Vars::state().rules.wave_team), x, y, Vars::state().rules.drop_zone_radius, 99999999.0, true);
    }

    /// `eachGroundSpawn(Intc2 cons)`
    pub fn each_ground_spawn(&self, mut cons: impl FnMut(i32, i32)) {
        self.each_ground_spawn_filter(-1, &mut |x, y, _shock| cons(World::to_tile(x), World::to_tile(y)));
    }

    /// `eachGroundSpawn(int filterPos, SpawnConsumer cons)` (private)
    fn each_ground_spawn_filter(&self, filter_pos: i32, cons: &mut dyn FnMut(f32, f32, bool)) {
        let state = Vars::state();
        if state.has_spawns() {
            let spawns = self.spawns.borrow().clone();
            for spawn in spawns.iter() {
                if filter_pos != -1 && filter_pos != spawn.pos() {
                    continue;
                }

                cons(spawn.worldx(), spawn.worldy(), true);
            }
        }

        if state.rules.waves_spawn_at_cores
            && state.rules.attack_mode
            && state.teams.is_active(state.rules.wave_team)
            && !state.teams.player_cores().is_empty()
        {
            let first_core = state.teams.player_cores()[0].clone();
            for core in state.rules.wave_team.cores() {
                if filter_pos != -1 && filter_pos != core.pos() {
                    continue;
                }

                let command_pos = crate::world::blocks::storage::core_block::CoreBuild::of(&*core).command_pos.get();
                if let Some(cp) = command_pos {
                    cons(cp.x, cp.y, false);
                } else {
                    let mut valid = false;

                    let mut v1 = Vec2::new(first_core.x() - core.x(), first_core.y() - core.y());
                    let ts = Vars::tilesize as f32;
                    v1.limit(CORE_MARGIN + core.block().size.get() as f32 * ts / 2.0 * mathf::sqrt2);

                    let mut steps = 0;

                    // keep moving forward until the max step amount is reached
                    while {
                        let cont = steps < MAX_STEPS;
                        steps += 1;
                        cont
                    } {
                        let tx = World::to_tile(core.x() + v1.x);
                        let ty = World::to_tile(core.y() + v1.y);
                        self.any.set(false);
                        Geometry::circle_bounded(tx, ty, Vars::world().width(), Vars::world().height(), 3, |x, y| {
                            if Vars::world().solid(x, y) {
                                self.any.set(true);
                            }
                        });

                        // nothing is in the way, spawn it
                        if !self.any.get() {
                            valid = true;
                            break;
                        } else {
                            // make the vector longer
                            let len = v1.len();
                            v1.set_length(len + ts * 1.1);
                        }
                    }

                    if valid {
                        cons(core.x() + v1.x, core.y() + v1.y, false);
                    }
                }
            }
        }
    }

    /// `eachFlyerSpawn(int filterPos, Floatc2 cons)` (private)
    fn each_flyer_spawn(&self, filter_pos: i32, cons: &mut dyn FnMut(f32, f32)) {
        let state = Vars::state();
        let world = Vars::world();
        let ts = Vars::tilesize as f32;
        let (w, h) = (world.width() as f32, world.height() as f32);

        let spawns = self.spawns.borrow().clone();
        for tile in spawns.iter() {
            if filter_pos != -1 && filter_pos != tile.pos() {
                continue;
            }

            if !state.rules.air_use_spawns {
                let angle = Angles::angle(w / 2.0, h / 2.0, tile.x.get() as f32, tile.y.get() as f32);
                let trns = arc_core::math::mathf::java_fmax(w, h) * mathf::sqrt2 * ts;
                let spawn_x = Mathf::clamp(w * ts / 2.0 + Angles::trnsx(angle, trns), -MARGIN, w * ts + MARGIN);
                let spawn_y = Mathf::clamp(h * ts / 2.0 + Angles::trnsy(angle, trns), -MARGIN, h * ts + MARGIN);
                cons(spawn_x, spawn_y);
            } else {
                cons(tile.worldx(), tile.worldy());
            }
        }

        if state.rules.waves_spawn_at_cores && state.rules.attack_mode && state.teams.is_active(state.rules.wave_team) {
            let cores = state.rules.wave_team.data().cores.borrow().clone();
            for core in cores {
                if filter_pos != -1 && filter_pos != core.pos() {
                    continue;
                }

                cons(core.x(), core.y());
            }
        }
    }

    /// `countGroundSpawns()`
    pub fn count_ground_spawns(&self) -> i32 {
        self.tmp_count.set(0);
        self.each_ground_spawn(|_, _| self.tmp_count.set(self.tmp_count.get() + 1));
        self.tmp_count.get()
    }

    /// `countFlyerSpawns()`
    pub fn count_flyer_spawns(&self) -> i32 {
        self.tmp_count.set(0);
        self.each_flyer_spawn(-1, &mut |_, _| self.tmp_count.set(self.tmp_count.get() + 1));
        self.tmp_count.get()
    }

    /// `isSpawning()`
    pub fn is_spawning(&self) -> bool {
        self.spawning.get() && !Vars::net().client()
    }

    /// `reset()`
    pub fn reset(&self) {
        self.spawning.set(false);
        self.spawns.borrow_mut().clear();

        for tile in Vars::world().tiles().iter() {
            if same_block(tile.overlay(), Blocks::spawn()) {
                self.spawns.borrow_mut().add(tile);
            }
        }
    }

    /// Applies the standard wave spawn effects to a unit - invincibility, unmoving.
    /// `spawnEffect(Unit unit)`
    pub fn spawn_effect(unit: &Rc<dyn Unitc>) {
        unit.apply_duration(StatusEffects::unmoving(), 30.0);
        unit.apply_duration(StatusEffects::invincible(), 60.0);
        unit.unloaded();

        Events::fire(&UnitSpawnEvent { unit: unit.clone() });
        crate::gen_::call::Call::spawn_effect_remote(unit.x(), unit.y(), unit.rotation(), Some(unit.type_()));
    }

    /// `spawnEffect(float x, float y, float rotation, UnitType u)` (`@Remote(called = Loc.server, unreliable = true)`)
    #[mindustry_attrs::remote(called = server, unreliable, packet = "SpawnEffectCallPacket")]
    pub fn spawn_effect_remote(x: f32, y: f32, rotation: f32, u: Option<&'static dyn UnitTypeT>) {
        let Some(u) = u else { return };
        Fx::unit_spawn().at_rot_data(x, y, rotation, Some(Rc::new(u)));

        Time::run(30.0, move || Fx::spawn().at(x, y));
    }
}
