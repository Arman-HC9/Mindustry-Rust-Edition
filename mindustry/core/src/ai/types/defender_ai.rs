// port of: Mindustry-160.8/core/src/mindustry/ai/types/DefenderAI.java

use std::rc::Rc;

use arc_core::math::mathf::{java_fmax, Mathf};

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::Teamc;
use crate::vars::Vars;

/// `DefenderAI`
pub struct DefenderAI {
    pub base: AIController,
}

crate::impl_ai_controller!(DefenderAI, base, DefenderAI::VT);

impl Default for DefenderAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl DefenderAI {
    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        update_targeting: Self::update_targeting,
        find_target: Self::find_target,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self { base: AIController::new_part() }
    }

    /// `new DefenderAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let ai = this.ai();
        let unit = ai.unit();
        AIController::unload_payloads(this);

        let __tmp = ai.target.borrow().clone();
        if let Some(target) = __tmp {
            let t_hit = target
                .as_hitboxc()
                .map(|h| h.hit_size())
                .or_else(|| target.as_buildingc().map(|b| b.hit_size()))
                .unwrap_or(0.0);
            AIController::move_to_smooth(this, Some(target.as_posc().unwrap()), t_hit / 2.0 * 1.1 + unit.hit_size() / 2.0 + 15.0, 50.0);
            unit.look_at_pos(target.as_posc().unwrap());
        }
    }

    /// `updateTargeting()`
    pub fn update_targeting(this: &dyn AIControllerT) {
        if (this.vt().retarget)(this) {
            let unit = this.ai().unit();
            let t = (this.vt().find_target)(this, unit.x(), unit.y(), unit.range(), true, true);
            *this.ai().target.borrow_mut() = t;
        }
    }

    /// `findTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, _air: bool, _ground: bool) -> Option<Rc<dyn Teamc>> {
        let unit = this.ai().unit();
        let ty_ptr = unit.type_() as *const _;
        // Sort by max health and closer target.
        let result = Units::closest_sort(
            unit.team(),
            x,
            y,
            java_fmax(range, 400.0),
            |u| !u.dead() && !std::ptr::addr_eq(u.type_() as *const _, ty_ptr) && u.targetable(unit.team()) && u.player_controllable(),
            &|u, tx, ty| -u.max_health() + Mathf::dst2(u.x(), u.y(), tx, ty) / 6400.0,
        );
        if let Some(u) = result {
            return Some(u as Rc<dyn Teamc>);
        }

        // return core if found
        if let Some(core) = unit.closest_core() {
            return Some(core as Rc<dyn Teamc>);
        }

        // for enemies, target the enemy core.
        let state = Vars::state();
        if state.rules.waves && std::ptr::eq(unit.team(), state.rules.wave_team) {
            return unit.closest_enemy_core().map(|c| c as Rc<dyn Teamc>);
        }

        None
    }
}
