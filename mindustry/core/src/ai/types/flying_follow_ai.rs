// port of: Mindustry-160.8/core/src/mindustry/ai/types/FlyingFollowAI.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::mathf::{java_fmax, Mathf};

use crate::ai::types::flying_ai::FlyingAI;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::Teamc;
use crate::vars::Vars;

/// AI/wave team only! This is used for wave support flyers.
pub struct FlyingFollowAI {
    pub base: FlyingAI,
    pub following: RefCell<Option<Rc<dyn Teamc>>>,
}

crate::impl_ai_controller!(FlyingFollowAI, base, FlyingFollowAI::VT);

impl Default for FlyingFollowAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl FlyingFollowAI {
    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        update_visuals: Self::update_visuals,
        fallback: Self::fallback,
        use_fallback: Self::use_fallback,
        ..FlyingAI::VT
    };

    pub fn new_part() -> Self {
        Self {
            base: FlyingAI::new_part(),
            following: RefCell::new(None),
        }
    }

    /// `new FlyingFollowAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let ai = this.ai();
        let unit = ai.unit();
        AIController::unload_payloads(this);

        let following = s.following.borrow().clone();
        let target = ai.target.borrow().clone();
        if let Some(f) = &following {
            let f_hit = f
                .as_hitboxc()
                .map(|h| h.hit_size())
                .or_else(|| f.as_buildingc().map(|b| b.hit_size()))
                .unwrap_or(0.0);
            AIController::move_to_smooth(this, Some(f.as_posc().unwrap()), f_hit / 2.0 * 1.1 + unit.hit_size() / 2.0 + 15.0, 50.0);
        } else if let Some(t) = &target {
            if unit.has_weapons() {
                AIController::move_to(this, Some(t.as_posc().unwrap()), 80.0);
            }
        }

        if s.should_face_target() {
            if let Some(t) = &target {
                unit.look_at_pos(t.as_posc().unwrap());
            }
        } else if let Some(f) = &following {
            unit.look_at_pos(f.as_posc().unwrap());
        }

        if ai.timer.borrow_mut().get_id(AIController::timerTarget3, 30.0) {
            let ty_ptr = unit.type_() as *const _;
            let range = java_fmax(unit.type_().range.get(), 400.0);
            let found = Units::closest_sort(
                unit.team(),
                unit.x(),
                unit.y(),
                range,
                |u| {
                    !u.dead()
                        && !u.controller_opt().is_some_and(|c| (*c).controller_any().is::<FlyingFollowAI>())
                        && !std::ptr::addr_eq(u.type_() as *const _, ty_ptr)
                },
                &|u, tx, ty| -u.max_health() + Mathf::dst2(u.x(), u.y(), tx, ty) / 6400.0,
            );
            *s.following.borrow_mut() = found.map(|u| u as Rc<dyn Teamc>);
        }
    }

    /// `shouldFaceTarget()`
    pub fn should_face_target(&self) -> bool {
        let target = self.base.base.target.borrow();
        let Some(t) = &*target else { return false };
        let unit = self.base.base.unit();
        self.following.borrow().is_none() || unit.within_pos(t.as_posc().unwrap(), unit.range())
    }

    /// `updateVisuals()`
    pub fn update_visuals(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.base.unit();
        if unit.is_flying() {
            if unit.type_().wobble.get() {
                unit.wobble();
            }
            if !s.should_face_target() {
                unit.look_at(unit.pref_rotation());
            }
        }
    }

    /// `fallback()`
    pub fn fallback(_this: &dyn AIControllerT) -> Option<Rc<dyn AIControllerT>> {
        Some(FlyingAI::new())
    }

    /// `useFallback()`
    pub fn use_fallback(this: &dyn AIControllerT) -> bool {
        // only AI teams use this controller
        let state = Vars::state();
        let unit = this.ai().unit();
        state.rules.pvp || !std::ptr::eq(state.rules.wave_team, unit.team())
    }
}
