// port of: Mindustry-160.8/core/src/mindustry/ai/types/HugAI.java

use std::rc::Rc;

use arc_core::math::geom::geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;

use crate::core::world::World;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::gen_::Teamc;
use crate::vars::Vars;

/// `HugAI`
pub struct HugAI {
    pub base: AIController,
}

crate::impl_ai_controller!(HugAI, base, HugAI::VT);

impl Default for HugAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl HugAI {
    pub const VT: AIControllerVt = AIControllerVt {
        update_movement: Self::update_movement,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self { base: AIController::new_part() }
    }

    /// `new HugAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let base = this.ai();
        let unit = base.unit();
        let ty = unit.type_();

        if let Some(core) = unit.closest_enemy_core() {
            if unit.within_pos(core.as_posc().unwrap(), unit.range() / 1.1 + (core.block().size.get() * Vars::tilesize) as f32 / 2.0) {
                let core_tc: Rc<dyn Teamc> = core.clone();
                *base.target.borrow_mut() = Some(core_tc.clone());
                for mount in unit.mounts().iter() {
                    let mut m = mount.borrow_mut();
                    if m.weapon.controllable.get() && m.weapon.bullet.get().is_some_and(|b| b.collides_ground.get()) {
                        m.target = Some(core_tc.clone());
                    }
                }
            }
        }

        let mut move_ = true;
        let state = Vars::state();
        if state.rules.waves && std::ptr::eq(unit.team(), state.rules.default_team) {
            if let Some(spawner) = AIController::get_closest_spawner(this) {
                if unit.within_pos(&*spawner, state.rules.drop_zone_radius + 120.0) {
                    move_ = false;
                }
            }
        }

        let target = base.target.borrow().clone();
        if let Some(t) = &target {
            if unit.within_pos(t.as_posc().unwrap(), ty.range.get())
                && !World::raycast(unit.tile_x(), unit.tile_y(), t.tile_x(), t.tile_y(), |x, y| {
                    for p in geometry::d4c {
                        if !unit.can_pass(x + p.x, y + p.y) {
                            return true;
                        }
                    }
                    false
                })
            {
                let t_hit = t
                    .as_hitboxc()
                    .map(|h| h.hit_size())
                    .or_else(|| t.as_buildingc().map(|b| b.hit_size()))
                    .unwrap_or(1.0);
                let mut vec = Vec2::new(t.get_x() - unit.x(), t.get_y() - unit.y());
                if unit.within_pos(t.as_posc().unwrap(), (unit.hit_size() + t_hit) * 0.5) {
                    vec.rotate(90.0).set_length(unit.speed());
                    unit.move_pref(vec);
                } else {
                    vec.limit(unit.speed());
                    unit.move_pref(vec);
                }
            } else if move_ {
                AIController::pathfind(this, 0);
            }
        } else if move_ {
            AIController::pathfind(this, 0);
        }

        if ty.can_boost.get() && unit.elevation() > 0.001 && !unit.on_solid() {
            unit.set_elevation(Mathf::approach_delta(unit.elevation(), 0.0, ty.descent_speed.get()));
        }

        AIController::face_target(this);
    }
}
