// port of: Mindustry-160.8/core/src/mindustry/ai/types/SuicideAI.java

use std::rc::Rc;

use arc_core::math::geom::geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;

use crate::ai::types::ground_ai::GroundAI;
use crate::core::world::World;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::gen_::Teamc;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::meta::block_group::BlockGroup;

/// `SuicideAI`
pub struct SuicideAI {
    pub base: GroundAI,
}

crate::impl_ai_controller!(SuicideAI, base, SuicideAI::VT);

impl Default for SuicideAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl SuicideAI {
    pub const VT: AIControllerVt = AIControllerVt {
        update_unit: Self::update_unit,
        target: Self::target,
        ..GroundAI::VT
    };

    pub fn new_part() -> Self {
        Self { base: GroundAI::new_part() }
    }

    /// `new SuicideAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `updateUnit()`
    pub fn update_unit(this: &dyn AIControllerT) {
        let ai = this.ai();
        let unit = ai.unit();
        let ty = unit.type_();

        let cur = ai.target.borrow().clone();
        if Units::invalidate_target_no_range(cur.as_deref().and_then(|t| t.as_posc()), unit.team(), unit.x(), unit.y()) {
            *ai.target.borrow_mut() = None;
        }

        if (this.vt().retarget)(this) {
            let t = (this.vt().target)(this, unit.x(), unit.y(), unit.range(), ty.target_air.get(), ty.target_ground.get());
            *ai.target.borrow_mut() = t;
        }

        let core = unit.closest_enemy_core();

        let mut rotate = false;
        let mut shoot = false;
        let mut move_to_target = false;

        if ai.target.borrow().is_none() {
            *ai.target.borrow_mut() = core.clone().map(|c| c as Rc<dyn Teamc>);
        }

        let target = ai.target.borrow().clone();
        if !Units::invalidate_target_unit(target.as_deref(), &*unit, unit.range()) && unit.has_weapons() {
            let t = target.unwrap();
            rotate = true;
            let first_bullet = ty.weapons.borrow()[0].bullet.get().expect("NullPointerException: weapon.bullet");
            let extra = if let Some(b) = t.as_buildingc() {
                (b.block().size.get() * Vars::tilesize) as f32 / 2.0
            } else {
                t.as_hitboxc().map_or(0.0, |h| h.hit_size() / 2.0)
            };
            shoot = unit.within_pos(t.as_posc().unwrap(), first_bullet.range.get() + extra);

            let skip_move = t.as_buildingc().is_some_and(|b| {
                let blk = b.block();
                let is_core = (blk as &dyn crate::ctype::content::ContentT).find_class::<CoreBlock>().is_some();
                !is_core
                    && matches!(
                        blk.group.get(),
                        BlockGroup::walls | BlockGroup::liquids | BlockGroup::transportation
                    )
            });

            if !skip_move {
                let mut blocked_by_block = false;
                let blocked = World::raycast(unit.tile_x(), unit.tile_y(), t.tile_x(), t.tile_y(), |x, y| {
                    for p in geometry::d4c {
                        let tile = Vars::world().tile(x + p.x, y + p.y);
                        if let Some(tile) = tile {
                            if let Some(b) = tile.build() {
                                if t.as_buildingc().is_some_and(|tb| std::ptr::addr_eq(Rc::as_ptr(&b) as *const (), tb as *const _ as *const ())) {
                                    return false;
                                }
                                if !std::ptr::eq(b.team(), unit.team()) {
                                    blocked_by_block = true;
                                    return true;
                                }
                            }
                            if tile.solid() {
                                return true;
                            }
                        } else {
                            return true;
                        }
                    }
                    false
                });

                if blocked_by_block {
                    shoot = true;
                }
                if !blocked {
                    move_to_target = true;
                    let mut vec = Vec2::new(t.get_x() - unit.x(), t.get_y() - unit.y());
                    vec.limit(unit.speed());
                    unit.move_pref(vec);
                }
            }
        }

        if !move_to_target {
            let mut move_ = true;
            let state = Vars::state();
            if core.is_none() && state.rules.waves && std::ptr::eq(unit.team(), state.rules.default_team) {
                if let Some(sp) = AIController::get_closest_spawner(this) {
                    if unit.within_pos(&*sp, state.rules.drop_zone_radius + 120.0) {
                        move_ = false;
                    }
                }
            }
            if move_ {
                AIController::pathfind(this, 0);
            }
        }

        unit.control_weapons_shoot(rotate, shoot);
        AIController::face_target(this);
    }

    /// `target(float x, float y, float range, boolean air, boolean ground)`
    pub fn target(this: &dyn AIControllerT, x: f32, y: f32, range: f32, air: bool, ground: bool) -> Option<Rc<dyn Teamc>> {
        let unit = this.ai().unit();
        Units::closest_target(
            unit.team(),
            x,
            y,
            range,
            |u| u.check_target(air, ground),
            |t| {
                ground
                    && t.block().group.get() != BlockGroup::walls
                    && t.block().group.get() != BlockGroup::transportation
                    && t.block().group.get() != BlockGroup::liquids
            },
        )
    }
}
