// port of: Mindustry-160.8/core/src/mindustry/ai/types/LogicAI.java

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::AnyObj;
use arc_core::util::time::Time;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units::build_plan::BuildPlan;
use crate::gen_::{Buildingc, PosTeam, Teamc};
use crate::logic::l_unit_control::LUnitControl;
use crate::vars::Vars;

/// `LogicAI`
pub struct LogicAI {
    pub base: AIController,
    pub control: Cell<LUnitControl>,
    pub move_x: Cell<f32>,
    pub move_y: Cell<f32>,
    pub move_rad: Cell<f32>,
    pub control_timer: Cell<f32>,
    pub target_timer: Cell<f32>,
    pub controller: RefCell<Option<Rc<dyn Buildingc>>>,
    pub plan: Rc<BuildPlan>,

    /// special cache for instruction to store data (keyed by instruction pointer identity)
    pub exec_cache: RefCell<HashMap<usize, AnyObj>>,

    /// type of aiming to use
    pub aim_control: Cell<LUnitControl>,

    /// whether to use the boost (certain units only)
    pub boost: Cell<bool>,
    /// main target set for shootP
    pub main_target: RefCell<Option<Rc<dyn Teamc>>>,
    /// whether to shoot at all
    pub shoot: Cell<bool>,
    /// target shoot positions for manual aiming
    pub pos_target: Rc<PosTeam>,

    radars: RefCell<HashSet<usize>>,
    self_weak: Weak<LogicAI>,
}

crate::impl_ai_controller!(LogicAI, base, LogicAI::VT);

impl LogicAI {
    /// Minimum delay between item transfers.
    pub const transferDelay: f32 = 60.0 * 1.5;
    /// Time after which the unit resets its controlled and reverts to a normal unit.
    pub const logicControlTimeout: f32 = 60.0 * 10.0;

    pub const VT: AIControllerVt = AIControllerVt {
        keep_state: Self::keep_state,
        update_movement: Self::update_movement,
        check_target: Self::check_target,
        retarget: Self::retarget,
        invalid: Self::invalid,
        should_shoot: Self::should_shoot,
        target: Self::target,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self::new_with_weak(Weak::new())
    }

    fn new_with_weak(self_weak: Weak<LogicAI>) -> Self {
        Self {
            base: AIController::new_part(),
            control: Cell::new(LUnitControl::idle),
            move_x: Cell::new(0.0),
            move_y: Cell::new(0.0),
            move_rad: Cell::new(0.0),
            control_timer: Cell::new(Self::logicControlTimeout),
            target_timer: Cell::new(0.0),
            controller: RefCell::new(None),
            plan: Rc::new(BuildPlan::new_empty()),
            exec_cache: RefCell::new(HashMap::new()),
            aim_control: Cell::new(LUnitControl::stop),
            boost: Cell::new(false),
            main_target: RefCell::new(None),
            shoot: Cell::new(false),
            pos_target: PosTeam::create(),
            radars: RefCell::new(HashSet::new()),
            self_weak,
        }
    }

    /// `new LogicAI()`
    pub fn new() -> Rc<Self> {
        Rc::new_cyclic(|w| Self::new_with_weak(w.clone()))
    }

    /// Returns an `Rc<LogicAI>` handle to this instance.
    pub fn rc(&self) -> Rc<Self> {
        self.self_weak.upgrade().expect("LogicAI created outside Rc")
    }

    /// LogicAI state should not be reset after reading.
    /// `keepState()`
    pub fn keep_state(_this: &dyn AIControllerT) -> bool {
        true
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let dt = Time::get().delta;

        if s.target_timer.get() > 0.0 {
            s.target_timer.set(s.target_timer.get() - dt);
        } else {
            s.radars.borrow_mut().clear();
            s.target_timer.set(40.0);
        }

        // timeout when not controlled by logic for a while
        if s.control_timer.get() > 0.0 && s.controller.borrow().as_ref().is_some_and(|c| c.is_valid()) {
            s.control_timer.set(s.control_timer.get() - dt);
        } else {
            unit.reset_controller();
            return;
        }

        match s.control.get() {
            LUnitControl::r#move => {
                let p = Vec2::new(s.move_x.get(), s.move_y.get());
                AIController::move_to_smooth(this, Some(&p), 1.0, 30.0);
            }
            LUnitControl::approach => {
                let p = Vec2::new(s.move_x.get(), s.move_y.get());
                AIController::move_to_offset(this, Some(&p), s.move_rad.get() - 7.0, 7.0, true, None);
            }
            LUnitControl::pathfind => {
                if unit.is_flying() {
                    let p = Vec2::new(s.move_x.get(), s.move_y.get());
                    AIController::move_to_smooth(this, Some(&p), 1.0, 30.0);
                } else {
                    let dest = Vec2::new(s.move_x.get(), s.move_y.get());
                    let result = Vars::control_path().get_path_position(&unit, &dest);
                    if result.move_ {
                        AIController::move_to_smooth(this, Some(&result.dest), 1.0, if dest.epsilon_equals_xy(result.dest.x, result.dest.y, 4.1) { 30.0 } else { 0.0 });
                    }
                }
            }
            LUnitControl::autoPathfind => {
                let core = unit.closest_enemy_core();
                if core.as_ref().is_none_or(|c| !unit.within_pos(c.as_posc().unwrap(), unit.range() * 0.5)) {
                    let mut move_ = true;
                    let mut spawner = None;
                    let state = Vars::state();
                    if state.rules.waves && std::ptr::eq(unit.team(), state.rules.default_team) {
                        spawner = AIController::get_closest_spawner(this);
                        if let Some(sp) = &spawner {
                            if unit.within_pos(&**sp, state.rules.drop_zone_radius + 120.0) {
                                move_ = false;
                            }
                        }
                    }

                    if move_ {
                        if unit.is_flying() {
                            if let Some(c) = &core {
                                AIController::move_to(this, Some(c.as_posc().unwrap()), unit.range() * 0.5);
                            } else if let Some(sp) = &spawner {
                                AIController::move_to(this, Some(&**sp), unit.range() * 0.5);
                            }
                        } else {
                            // Pathfinder.fieldCore == 0
                            AIController::pathfind(this, 0);
                        }
                    }
                }
            }
            LUnitControl::stop => {
                unit.clear_building();
            }
            _ => {}
        }

        if unit.type_().can_boost.get() && !unit.type_().flying.get() {
            let should_boost = s.boost.get() || unit.on_solid() || (unit.is_flying() && !unit.can_land());
            let speed = if should_boost { unit.type_().rise_speed.get() } else { unit.type_().descent_speed.get() };
            unit.set_elevation(Mathf::approach_delta(unit.elevation(), Mathf::num(should_boost) as f32, speed));
        }

        // look where moving if there's nothing to aim at
        if !s.shoot.get() || !unit.type_().omni_movement.get() {
            unit.look_at(unit.pref_rotation());
        } else if unit.has_weapons() && !unit.mounts().is_empty() && !unit.mounts()[0].borrow().weapon.ignore_rotation.get() {
            let (ax, ay) = {
                let mounts = unit.mounts();
                let m = mounts[0].borrow();
                (m.aim_x, m.aim_y)
            };
            unit.look_at_xy(ax, ay);
        }
    }

    /// `checkTargetTimer(Object radar)`
    pub fn check_target_timer(&self, radar_key: usize) -> bool {
        self.radars.borrow_mut().insert(radar_key)
    }

    /// `checkTarget(Teamc target, float x, float y, float range)`
    pub fn check_target(_this: &dyn AIControllerT, _target: Option<&dyn Teamc>, _x: f32, _y: f32, _range: f32) -> bool {
        false
    }

    /// always retarget
    /// `retarget()`
    pub fn retarget(_this: &dyn AIControllerT) -> bool {
        true
    }

    /// `invalid(Teamc target)`
    pub fn invalid(_this: &dyn AIControllerT, _target: Option<&dyn Teamc>) -> bool {
        false
    }

    /// `shouldShoot()`
    pub fn should_shoot(this: &dyn AIControllerT) -> bool {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        s.shoot.get() && !(unit.type_().can_boost.get() && s.boost.get())
    }

    /// always aim for the main target
    /// `target(float x, float y, float range, boolean air, boolean ground)`
    pub fn target(this: &dyn AIControllerT, _x: f32, _y: f32, _range: f32, _air: bool, _ground: bool) -> Option<Rc<dyn Teamc>> {
        let s = this.find_class::<Self>().unwrap();
        match s.aim_control.get() {
            LUnitControl::target => Some(s.pos_target.clone() as Rc<dyn Teamc>),
            LUnitControl::targetp => s.main_target.borrow().clone(),
            _ => None,
        }
    }
}
