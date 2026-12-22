// port of: Mindustry-160.8/core/src/mindustry/ai/types/MissileAI.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::java_fmin;
use arc_core::rt::fdlibm;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::{Teamc, Unitc};
use crate::vars::Vars;

/// `MissileAI`
pub struct MissileAI {
    pub base: AIController,
    pub shooter: RefCell<Option<Rc<dyn Unitc>>>,
}

crate::impl_ai_controller!(MissileAI, base, MissileAI::VT);

impl Default for MissileAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl MissileAI {
    pub const VT: AIControllerVt = AIControllerVt {
        reset_timers: Self::reset_timers,
        update_movement: Self::update_movement,
        target: Self::target,
        retarget: Self::retarget,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        let m = Self {
            base: AIController::new_part_no_timers(),
            shooter: RefCell::new(None),
        };
        Self::reset_timers(&m);
        m
    }

    /// `new MissileAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `resetTimers()`
    pub fn reset_timers(this: &dyn AIControllerT) {
        this.ai().timer.borrow_mut().reset(AIController::timerTarget, 5.0);
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        AIController::unload_payloads(this);

        let time = unit.as_timed_killc().map_or(1_000_000.0, |t| t.time());

        if time >= unit.type_().homing_delay.get() {
            if let Some(shooter) = &*s.shooter.borrow() {
                if !shooter.dead() {
                    unit.look_at_xy(shooter.aim_x(), shooter.aim_y());
                }
            }
        }

        // move forward forever
        let accel_time = unit.type_().missile_accel_time.get();
        let spd = if accel_time <= 0.0 {
            unit.speed()
        } else {
            fdlibm::pow(java_fmin(time / accel_time, 1.0) as f64, 2.0) as f32 * unit.speed()
        };
        let mut vec = Vec2::new(0.0, 0.0);
        vec.trns(unit.rotation(), spd);
        unit.move_at(vec);

        if let Some(build) = unit.build_on() {
            if unit.type_().target_ground.get() && !std::ptr::eq(build.team(), unit.team()) {
                let is_target = s
                    .base
                    .target
                    .borrow()
                    .as_ref()
                    .is_some_and(|t| std::ptr::addr_eq(Rc::as_ptr(t) as *const (), Rc::as_ptr(&build) as *const ()));
                if is_target || !build.block().under_bullets.get() {
                    unit.set_has_target(true);
                    unit.kill();
                }
            }
        }
    }

    /// `target(float x, float y, float range, boolean air, boolean ground)`
    pub fn target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let shooter = s.shooter.borrow().clone();
        let shooter_build = shooter.as_ref().and_then(|sh| Vars::world().build_world(sh.aim_x(), sh.aim_y()));
        Units::closest_target(
            unit.team(),
            x,
            y,
            range,
            |u| u.check_target(air, ground) && !u.is_missile(),
            |t| {
                ground
                    && (!t.block().under_bullets.get()
                        || shooter_build.as_ref().is_some_and(|sb| std::ptr::addr_eq(Rc::as_ptr(sb), Rc::as_ptr(t))))
            },
        )
    }

    /// `retarget()`
    pub fn retarget(this: &dyn AIControllerT) -> bool {
        this.ai().timer.borrow_mut().get_id(AIController::timerTarget, 4.0)
    }
}
