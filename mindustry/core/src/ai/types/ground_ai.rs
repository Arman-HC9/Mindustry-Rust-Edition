// port of: Mindustry-160.8/core/src/mindustry/ai/types/GroundAI.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::util::time::Time;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::Teamc;
use crate::vars::Vars;

/// `GroundAI`
pub struct GroundAI {
    pub base: AIController,
    pub stuck_time: Cell<f32>,
    pub stuck_x: Cell<f32>,
    pub stuck_y: Cell<f32>,
}

crate::impl_ai_controller!(GroundAI, base, GroundAI::VT);

impl Default for GroundAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl GroundAI {
    pub const stuckRange: f32 = Vars::tilesize as f32 * 1.5;

    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self {
            base: AIController::new_part(),
            stuck_time: Cell::new(0.0),
            stuck_x: Cell::new(-999.0),
            stuck_y: Cell::new(-999.0),
        }
    }

    /// `new GroundAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let ty = unit.type_();

        // if it hasn't moved the stuck range in twice the time it should have taken, it's stuck
        let stuck_threshold = java_fmax(1.0, Self::stuckRange * 2.0 / ty.speed.get());

        let core = unit.closest_enemy_core();
        let mut moved = false;

        if let Some(core_b) = &core {
            if unit.within_pos(core_b.as_posc().unwrap(), unit.range() / 1.3 + (core_b.block().size.get() * Vars::tilesize) as f32 / 2.0) {
                let core_tc: Rc<dyn Teamc> = core_b.clone();
                *s.base.target.borrow_mut() = Some(core_tc.clone());
                for mount in unit.mounts().iter() {
                    let mut m = mount.borrow_mut();
                    if m.weapon.controllable.get() && m.weapon.bullet.get().is_some_and(|b| b.collides_ground.get()) {
                        m.target = Some(core_tc.clone());
                    }
                }
            }
        }

        if core.as_ref().is_none_or(|c| !unit.within_pos(c.as_posc().unwrap(), ty.range.get() * 0.5)) {
            let mut move_ = true;
            let state = Vars::state();

            if state.rules.waves && std::ptr::eq(unit.team(), state.rules.default_team) {
                let spawner = AIController::get_closest_spawner(this);
                if let Some(sp) = &spawner {
                    if unit.within_pos(&**sp, state.rules.drop_zone_radius + 120.0) {
                        move_ = false;
                    }
                }
                if spawner.is_none() && core.is_none() {
                    move_ = false;
                }
            }

            // no reason to move if there's nothing there
            if core.is_none() && (!state.rules.waves || AIController::get_closest_spawner(this).is_none()) {
                move_ = false;
            }

            moved = move_;

            if move_ {
                // Pathfinder.fieldCore == 0
                AIController::pathfind_avoid(this, 0, true, s.stuck_time.get() >= stuck_threshold);
            }
        }

        if ty.can_boost.get() && unit.elevation() > 0.001 && !unit.on_solid() {
            unit.set_elevation(Mathf::approach_delta(unit.elevation(), 0.0, ty.descent_speed.get()));
        }

        AIController::face_target(this);

        if moved {
            let dt = Time::get().delta;
            if unit.within_xy(s.stuck_x.get(), s.stuck_y.get(), Self::stuckRange) {
                let prev = s.stuck_time.get();
                let next = prev + dt;
                s.stuck_time.set(next);
                if prev < stuck_threshold && next >= stuck_threshold {
                    let radius = unit.hit_size() * Vars::unitCollisionRadiusScale * 2.0;
                    let self_ptr = Rc::as_ptr(&unit) as *const ();
                    Units::nearby_team(Some(unit.team()), unit.x(), unit.y(), radius, &mut |other| {
                        if !std::ptr::addr_eq(Rc::as_ptr(other), self_ptr)
                            && other.within_xy(unit.x(), unit.y(), radius + other.hit_size() * Vars::unitCollisionRadiusScale)
                        {
                            if let Some(ctrl) = other.controller_opt() {
                                if let Some(ai) = (*ctrl).controller_any().downcast_ref::<GroundAI>() {
                                    ai.stuck_x.set(other.x());
                                    ai.stuck_y.set(other.y());
                                    ai.stuck_time.set(java_fmax(1.0, Self::stuckRange * 2.0 / other.type_().speed.get()) + 1.0);
                                }
                            }
                        }
                    });
                }
            } else {
                s.stuck_x.set(unit.x());
                s.stuck_y.set(unit.y());
                s.stuck_time.set(0.0);
            }
        } else {
            s.stuck_time.set(0.0);
        }
    }
}
