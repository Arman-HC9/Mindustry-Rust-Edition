// port of: Mindustry-160.8/core/src/mindustry/ai/types/FlyingAI.java

use std::rc::Rc;

use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::rt::global::Global;

use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::gen_::Teamc;
use crate::vars::Vars;
use crate::world::meta::block_flag::BlockFlag;

static RAND: Global<Rand> = Global::lazy(Rand::new);

/// `FlyingAI`
pub struct FlyingAI {
    pub base: AIController,
}

crate::impl_ai_controller!(FlyingAI, base, FlyingAI::VT);

impl Default for FlyingAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl FlyingAI {
    pub const randomTargets: [BlockFlag; 9] = [
        BlockFlag::core,
        BlockFlag::storage,
        BlockFlag::generator,
        BlockFlag::launchPad,
        BlockFlag::factory,
        BlockFlag::repair,
        BlockFlag::battery,
        BlockFlag::reactor,
        BlockFlag::drill,
    ];

    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        find_target: Self::find_target,
        find_main_target: Self::find_main_target,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self { base: AIController::new_part() }
    }

    /// `new FlyingAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let base = this.ai();
        let unit = base.unit();
        AIController::unload_payloads(this);

        let target = base.target.borrow().clone();
        if let Some(t) = &target {
            if unit.has_weapons() {
                if unit.type_().circle_target.get() {
                    AIController::circle_attack(this, unit.type_().circle_target_radius.get());
                } else {
                    AIController::move_to(this, Some(t.as_posc().unwrap()), unit.type_().range.get() * 0.8);
                    unit.look_at_pos(t.as_posc().unwrap());
                }
            }
        }

        let state = Vars::state();
        if target.is_none() && state.rules.waves && std::ptr::eq(unit.team(), state.rules.default_team) {
            if let Some(sp) = AIController::get_closest_spawner(this) {
                AIController::move_to(this, Some(&*sp), state.rules.drop_zone_radius + 130.0);
            }
        }
    }

    /// `findTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let result = (this.vt().find_main_target)(this, x, y, range, air, ground);

        // if the main target is in range, use it, otherwise target whatever is closest
        if (this.vt().check_target)(this, result.as_deref(), x, y, range) {
            (this.vt().target)(this, x, y, range, air, ground)
        } else {
            result
        }
    }

    /// `findMainTarget(float x, float y, float range, boolean air, boolean ground)`
    pub fn find_main_target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let base = this.ai();
        let unit = base.unit();
        let core = AIController::target_flag(this, x, y, BlockFlag::core, true);

        if let Some(c) = &core {
            if Mathf::within(x, y, c.get_x(), c.get_y(), range) {
                return core;
            }
        }

        let state = Vars::state();
        if state.rules.random_wave_ai {
            let rand = RAND.get();
            let seed = unit.type_().id.get() as i64 + if state.rules.waves { state.wave } else { unit.id() } as i64;
            rand.set_seed(seed);
            for _ in 0..5 {
                let flag = Self::randomTargets[rand.random_int((Self::randomTargets.len() - 1) as i32) as usize];
                if let Some(res) = AIController::target_flag_active(this, x, y, flag, true) {
                    return Some(res);
                }
            }
            if let Some(res) = (this.vt().target)(this, x, y, range, air, ground) {
                return Some(res);
            }
        } else {
            let flags = unit.type_().target_flags.borrow().clone();
            for flag in flags {
                match flag {
                    None => {
                        if let Some(res) = (this.vt().target)(this, x, y, range, air, ground) {
                            return Some(res);
                        }
                    }
                    Some(f) if ground => {
                        if let Some(res) = AIController::target_flag_active(this, x, y, f, true) {
                            return Some(res);
                        }
                    }
                    _ => {}
                }
            }
        }

        core
    }
}
