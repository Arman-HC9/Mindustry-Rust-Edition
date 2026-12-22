// port of: Mindustry-160.8/core/src/mindustry/ai/RtsAI.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::seq::Seq;
use arc_core::util::align::Align;
use arc_core::util::interval::Interval;
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;

use crate::content::fx::Fx;
use crate::core::world::World;
use crate::ctype::content::ContentT;
use crate::entities::comp::world_label_comp::WorldLabelComp;
use crate::entities::units_class::Units;
use crate::game::event_type::{BuildDamageEvent, Trigger};
use crate::game::team::Team;
use crate::gen_::{Buildingc, Teamc, Unitc};
use crate::graphics::layer::Layer;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;
use crate::world::blocks::defense::turrets::base_turret::BaseTurretBuild;
use crate::world::blocks::defense::turrets::turret::Turret;
use crate::world::blocks::storage::core_block::{CoreBlock, CoreBuild};
use crate::world::meta::block_flag::BlockFlag;

const SQUAD_RADIUS: f32 = 60.0;
const TIME_UPDATE: i32 = 0;
const TIMER_SPAWN: i32 = 1;
const MAX_TARGETS_CHECKED: i32 = 15;

/// in order of priority??
const FLAGS: [BlockFlag; 5] = [BlockFlag::generator, BlockFlag::factory, BlockFlag::core, BlockFlag::battery, BlockFlag::drill];

thread_local! {
    static ASSIGNED_TARGETS: RefCell<IntSet> = RefCell::new(IntSet::new());
    static INVALID_TARGET: RefCell<IntSet> = RefCell::new(IntSet::new());
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
    /// `weights`, for the debug view: position and weight
    static WEIGHTS: RefCell<Vec<(f32, f32, f32)>> = const { RefCell::new(Vec::new()) };
}

/// `debug`
fn debug() -> bool {
    OS::has_prop("mindustry.debug")
}

/// `ui.showLabel(...)` of the debug mode
fn debug_label(text: &str, duration: f32, x: f32, y: f32) {
    if !Vars::headless() {
        Vars::ui().show_label(Some(text), -1, duration, x, y, (WorldLabelComp::flagBackground | WorldLabelComp::flagAutoscale) as i32);
    }
}

fn same_build(a: &Rc<dyn Buildingc>, b: &Rc<dyn Buildingc>) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}

/// `RtsAI`
pub struct RtsAI {
    timer: RefCell<Interval>,
    team: &'static Team,
    damaged_set: RefCell<Vec<Rc<dyn Buildingc>>>,
    damaged: RefCell<Vec<Rc<dyn Buildingc>>>,
}

impl RtsAI {
    /// `RtsAI(TeamData data)`
    pub fn new(team: &'static Team) -> RtsAI {
        // must be static, as this class can get instantiated many times; event listeners are hard to clean up
        if !REGISTERED.with(|r| r.replace(true)) {
            Events::on(|e: &BuildDamageEvent| {
                if e.build.team().rules().rts_ai {
                    let data = e.build.team().data();
                    let ai = data.rts_ai.borrow().clone();
                    if let Some(ai) = ai {
                        let mut set = ai.damaged_set.borrow_mut();
                        if !set.iter().any(|b| same_build(b, &e.build)) {
                            set.push(e.build.clone());
                        }
                    }
                }
            });
        }

        let mut timer = Interval::with_capacity(10);
        timer.reset(0, Mathf::random_f(60.0 * 2.0));

        // TODO remove: debugging!

        if debug() {
            Events::run(Trigger::draw, || {
                Draw::draw(
                    Layer::overlayUI,
                    Rc::new(|| {
                        let font = Fonts::outline();
                        let s = font.get_scale_x();
                        font.get_data().set_scale(0.5);
                        WEIGHTS.with(|w| {
                            for (x, y, value) in w.borrow().iter() {
                                font.draw_align(&format!("[sky]{}", Strings::fixed(*value, 2)), *x, *y, Align::center);
                            }
                        });
                        font.get_data().set_scale(s);
                    }),
                );
            });
        }

        RtsAI { timer: RefCell::new(timer), team, damaged_set: RefCell::new(Vec::new()), damaged: RefCell::new(Vec::new()) }
    }

    /// `update()`
    pub fn update(&self) {
        if self.timer.borrow_mut().get_id(TIME_UPDATE, 60.0 * 2.0) {
            self.assign_squads();
            self.check_building();
        }
    }

    // TODO atrocious implementation
    fn check_building(&self) {
        let data = self.team.data();
        if self.team.rules().ai_core_spawn && self.timer.borrow_mut().get_id(TIMER_SPAWN, 60.0 * 7.0) && data.has_core() {
            let core = data.core().unwrap();
            let block = (core.block() as &dyn ContentT).find_class::<CoreBlock>().expect("CoreBlock");
            let unit_type = block.unit_type.get().expect("unitType");
            let core_units = data.count_type(unit_type);

            // create AI core unit(s) at random cores
            if core_units < data.cores.borrow().len() as i32 {
                let unit = unit_type.create(self.team);
                let cores = data.cores.borrow();
                let c = &cores[Mathf::random_int(cores.len() as i32 - 1) as usize];
                unit.set(c.x(), c.y());
                unit.add();
                Fx::spawn().at(unit.x(), unit.y());
            }
        }
    }

    fn assign_squads(&self) {
        let data = self.team.data();
        ASSIGNED_TARGETS.with(|a| a.borrow_mut().clear());
        let mut used = IntSet::new();
        {
            let mut damaged = self.damaged.borrow_mut();
            damaged.extend(self.damaged_set.borrow_mut().drain(..));
        }

        let mut did_defend = false;

        let units: Vec<Rc<dyn Unitc>> = data.units.borrow().clone();
        for unit in units {
            let commandable = {
                let c = unit.controller();
                (*c).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>().is_some_and(|cai| !cai.has_command() && !cai.is_attacking())
            };
            if used.add(unit.id()) && commandable {
                let mut squad: Vec<Rc<dyn Unitc>> = vec![unit.clone()];
                let mut stack: Vec<Rc<dyn Unitc>> = vec![unit.clone()];

                let rad = SQUAD_RADIUS + unit.hit_size() * 1.5;

                while let Some(next) = stack.pop() {
                    let mut found: Seq<Rc<dyn Unitc>> = Seq::new();
                    data.tree().intersect(next.x() - rad / 2.0, next.y() - rad / 2.0, rad, rad, &mut found);
                    for u in found.iter() {
                        let ok = {
                            let c = u.controller();
                            (*c).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>().is_some_and(|ai| !ai.has_command())
                        };
                        if ok && ((u.flag() == 0.0) == (unit.flag() == 0.0)) && used.add(u.id()) {
                            squad.push(u.clone());
                            stack.push(u.clone());
                        }
                    }
                }

                if self.handle_squad(&squad, !did_defend) {
                    did_defend = true;
                }
            }
        }

        self.damaged.borrow_mut().clear();
    }

    fn handle_squad(&self, units: &[Rc<dyn Unitc>], _no_defenders: bool) -> bool {
        if units.is_empty() {
            return false;
        }
        let naval = units[0].as_water_movec().is_some();

        let mut health = 0.0f32;
        let mut dps = 0.0f32;
        let mut ax = 0.0f32;
        let mut ay = 0.0f32;
        let mut target_air = true;
        let mut target_ground = true;

        for unit in units {
            if !unit.type_().target_air.get() {
                target_air = false;
            }
            if !unit.type_().target_ground.get() {
                target_ground = false;
            }

            ax += unit.x();
            ay += unit.y();
            health += unit.health();
            dps += unit.type_().dps_estimate.get();
        }
        ax /= units.len() as f32;
        ay /= units.len() as f32;

        if debug() {
            debug_label(&format!("Squad: {}", units.len()), 2.0, ax, ay);
        }

        let mut defend: Option<Rc<dyn Buildingc>> = None;
        let mut defending_core = false;

        // there is something to defend, see if it's worth the time
        let damaged = self.damaged.borrow().clone();
        if !damaged.is_empty() && !naval {
            let (aax, aay) = (ax, ay);

            let dist = |b: &Rc<dyn Buildingc>| -> f32 {
                // rush to core IMMEDIATELY
                if b.find_class::<CoreBuild>().is_some() {
                    return -999999.0;
                }
                b.dst_xy(aax, aay)
            };
            let mut best: Option<&Rc<dyn Buildingc>> = None;
            // (`Seq.min(Floatf)`: the last of the smallest ones)
            let mut best_v = f32::MAX;
            for b in damaged.iter() {
                let v = dist(b);
                if v <= best_v {
                    best_v = v;
                    best = Some(b);
                }
            }

            // defend when close, or this is the only squad defending
            // TODO will always rush to defense no matter what
            if let Some(best) = best {
                let is_core = best.find_class::<CoreBuild>().is_some();
                if is_core || (units.len() as i32 >= self.team.rules().rts_min_squad || (!units.is_empty() && units[0].flag() != 0.0)) || best.within_xy(ax, ay, 1000.0) {
                    defend = Some(best.clone());

                    if debug() {
                        debug_label(&format!("Defend, dst = {}", best.dst_xy(ax, ay) as i32), 8.0, best.x(), best.y());
                    }

                    if is_core {
                        defending_core = true;
                    }
                }
            }
        }

        let (tair, tground) = (target_air, target_ground);

        // find aggressor, or else, the thing being attacked
        let mut defend_pos: Option<Vec2> = None;
        let mut defend_target: Option<Rc<dyn Teamc>> = None;
        if let Some(defend) = &defend {
            let check_range = 350.0;

            // TODO could be made faster by storing bullet shooter
            let aggressor = Units::closest_enemy(self.team, defend.x(), defend.y(), check_range, |u| u.check_target(tair, tground));
            if let Some(aggressor) = aggressor {
                // do not target it directly - target the position?
                defend_pos = Some(Vec2::new(aggressor.x(), aggressor.y()));
                defend_target = Some(aggressor as Rc<dyn Teamc>);
            } else {
                let mut mindst = f32::MAX;
                let mut build: Option<Rc<dyn Buildingc>> = None;

                // find closest turret to attack.
                for turret in Vars::indexer().get_enemy(self.team, BlockFlag::turret).iter() {
                    let range = turret.as_ranged().map_or(0.0, |r| r.range());
                    if turret.within_pos(defend.as_posc().unwrap(), range) {
                        let dst = turret.dst2_pos(defend.as_posc().unwrap());
                        if dst < mindst {
                            mindst = dst;
                            build = Some(turret.clone());
                        }
                    }
                }

                if let Some(b) = build {
                    defend_target = Some(b as Rc<dyn Teamc>);
                }
            }
        }

        let any_defend = defend_pos.is_some() || defend_target.is_some();

        INVALID_TARGET.with(|inv| {
            let mut inv = inv.borrow_mut();
            inv.clear();
            for unit in units {
                let c = unit.controller();
                if let Some(ai) = (*c).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
                    let ub = ai.unreachable_buildings.borrow();
                    for i in 0..ub.size {
                        inv.add(ub.items[i as usize]);
                    }
                }
            }
        });

        let build = if any_defend { None } else { self.find_target(ax, ay, units.len() as i32, dps, health, units[0].flag() == 0.0, units[0].is_flying(), naval) };

        if build.is_some() || any_defend {
            for unit in units {
                if unit.is_commandable() && !unit.command().has_command() {
                    match defend_pos {
                        Some(dp) if !unit.is_path_impassable(World::to_tile(dp.x), World::to_tile(dp.y)) => {
                            unit.command().command_position_range(Some(dp), true);
                        }
                        _ => {
                            // TODO stopAtTarget parameter could be false, could be tweaked
                            let t = match &defend_target {
                                Some(t) => Some(t.clone()),
                                None => build.clone().map(|b| b as Rc<dyn Teamc>),
                            };
                            unit.command().command_target_stop(t, defend_target.is_some());
                        }
                    }

                    // assign a flag, so it will be "mobilized" more easily later
                    if !defending_core {
                        unit.set_flag(1.0);
                    }
                }
            }
        }

        any_defend
    }

    #[allow(clippy::too_many_arguments)]
    fn find_target(&self, x: f32, y: f32, total: i32, dps: f32, health: f32, check_weight: bool, air: bool, naval: bool) -> Option<Rc<dyn Buildingc>> {
        if total < self.team.rules().rts_min_squad {
            return None;
        }

        // flag priority?
        // 1. generator
        // 2. factory
        // 3. core
        let mut targets: Seq<Rc<dyn Buildingc>> = Seq::new();
        if naval {
            // naval units can only target enemy cores, because those are assumed to always be reachable. other blocks may not be!
            for b in Vars::indexer().get_enemy(self.team, BlockFlag::core).iter() {
                targets.add(b.clone());
            }
        } else {
            for flag in FLAGS {
                for b in Vars::indexer().get_enemy(self.team, flag).iter() {
                    targets.add(b.clone());
                }
            }
        }
        let assigned = ASSIGNED_TARGETS.with(|a| a.borrow().clone());
        let invalid = INVALID_TARGET.with(|a| a.borrow().clone());
        targets.remove_all_by(|b| assigned.contains(b.id()) || invalid.contains(b.pos()));

        if targets.size() == 0 {
            return None;
        }

        // only check a maximum number of targets to prevent hammering the CPU with estimateStats calls
        targets.shuffle();
        targets.truncate(MAX_TARGETS_CHECKED);

        let mut weights: Vec<(Rc<dyn Buildingc>, f32)> = Vec::new();
        for target in targets.iter() {
            weights.push((target.clone(), self.estimate_stats(x, y, target.x(), target.y(), dps, health, air)));
        }
        if debug() {
            WEIGHTS.with(|w| *w.borrow_mut() = weights.iter().map(|(b, v)| (b.x(), b.y(), *v)).collect());
        }
        let weight_of = |b: &Rc<dyn Buildingc>| weights.iter().find(|(k, _)| same_build(k, b)).map_or(0.0, |(_, w)| *w);

        // weight is most important? then distance TODO why weight above
        let mut result: Option<&Rc<dyn Buildingc>> = None;
        for t in targets.iter() {
            result = match result {
                None => Some(t),
                Some(r) => {
                    let a1 = (1.0 - weight_of(t)) + t.dst_xy(x, y) / 10000.0;
                    let a2 = (1.0 - weight_of(r)) + r.dst_xy(x, y) / 10000.0;
                    let c = arc_core::rt::java::float_compare(a1, a2);
                    let c = if c != 0 { c } else { arc_core::rt::java::float_compare(t.dst2_xy(x, y), r.dst2_xy(x, y)) };
                    if c < 0 { Some(t) } else { Some(r) }
                }
            };
        }
        let result = result?.clone();

        let weight = weight_of(&result);
        if check_weight && (weight < self.team.rules().rts_min_weight && total < self.team.rules().rts_max_squad) && total < Units::get_cap(self.team) {
            return None;
        }

        ASSIGNED_TARGETS.with(|a| a.borrow_mut().add(result.id()));
        Some(result)
    }

    // TODO extremely slow especially with many squads.
    #[allow(clippy::too_many_arguments)]
    fn estimate_stats(&self, from_x: f32, from_y: f32, x: f32, y: f32, self_dps: f32, self_health: f32, air: bool) -> f32 {
        let mut health = 0.0f32;
        let mut dps = 0.0f32;
        let extra_radius = 50.0;

        for turret in Vars::indexer().get_enemy(self.team, BlockFlag::turret).iter() {
            if turret.find_class::<BaseTurretBuild>().is_none() {
                continue;
            }
            let Some(tb) = (turret.block() as &dyn ContentT).find_class::<Turret>() else { continue };
            let range = turret.as_ranged().map_or(0.0, |r| r.range());
            if ((tb.target_air.get() && air) || (tb.target_ground.get() && !air)) && Intersector::distance_segment_point(from_x, from_y, x, y, turret.x(), turret.y()) <= range + extra_radius {
                health += turret.health();
                dps += BaseTurretBuild::estimate_dps(&**turret);
            }
        }

        let mut r1 = Rect::default();
        r1.set(from_x, from_y, x - from_x, y - from_y).normalize().grow(140.0 * 2.0);

        // add on extra radius, assume unit range is below that...?
        let team = self.team;
        Units::nearby_enemies_rect_obj(team, &r1, &mut |other| {
            if Intersector::distance_segment_point(from_x, from_y, x, y, other.x(), other.y()) <= other.range() + extra_radius {
                health += other.health();
                dps += other.type_().dps_estimate.get();
            }
        });

        let (hp, dp) = (health, dps);

        let time_destroy_other = if Mathf::zero_tol(self_dps, 0.001) { f32::INFINITY } else { hp / self_dps };
        let time_destroy_self = if Mathf::zero(dp) { f32::INFINITY } else { self_health / dp };

        // other can never be destroyed | other destroys self instantly
        if time_destroy_other.is_infinite() || Mathf::zero(time_destroy_self) {
            return 0.0;
        }
        // self can never be destroyed | self destroys other instantly
        if time_destroy_self.is_infinite() || Mathf::zero(time_destroy_other) {
            return 100000.0;
        }

        // examples:
        // self 10 sec / other 10 sec -> can destroy target with 100 % losses -> returns 1
        // self 5 sec / other 10 sec -> can destroy about half of other -> returns 0.5 (needs to be 2x stronger to defeat)
        time_destroy_self / time_destroy_other
    }
}
