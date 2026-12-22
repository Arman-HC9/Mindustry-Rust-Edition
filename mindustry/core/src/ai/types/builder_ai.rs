// port of: Mindustry-160.8/core/src/mindustry/ai/types/BuilderAI.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::entities::units::build_plan::BuildPlan;

use arc_core::util::time::{self, Time};

use crate::ai::types::flying_ai::FlyingAI;
use crate::ai::types::ground_ai::GroundAI;
use crate::ai::unit_stance::UnitStance;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::entities::units_class::Units;
use crate::game::teams::BlockPlan;
use crate::gen_::{Groups, Teamc, Unitc};
use crate::vars::Vars;

/// `BuilderAI`
pub struct BuilderAI {
    pub base: AIController,
    pub assist_following: RefCell<Option<Rc<dyn Unitc>>>,
    pub following: RefCell<Option<Rc<dyn Unitc>>>,
    pub enemy: RefCell<Option<Rc<dyn Teamc>>>,
    pub last_plan: RefCell<Option<BlockPlan>>,

    pub flee_range: Cell<f32>,
    pub rebuild_period: Cell<f32>,
    pub always_flee: Cell<bool>,
    pub only_assist: Cell<bool>,

    found: Cell<bool>,
    retreat_timer: Cell<f32>,
}

crate::impl_ai_controller!(BuilderAI, base, BuilderAI::VT);

impl Default for BuilderAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl BuilderAI {
    pub const buildRadius: f32 = 1500.0;
    pub const retreatDst: f32 = 110.0;
    pub const retreatDelay: f32 = time::toSeconds * 2.0;
    pub const defaultRebuildPeriod: f32 = 60.0 * 2.0;

    pub const VT: AIControllerVt = AIControllerVt {
        init: Self::init,
        update_movement: Self::update_movement,
        fallback: Self::fallback,
        use_fallback: Self::use_fallback,
        should_fire: Self::should_fire,
        should_shoot: Self::should_shoot,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self {
            base: AIController::new_part(),
            assist_following: RefCell::new(None),
            following: RefCell::new(None),
            enemy: RefCell::new(None),
            last_plan: RefCell::new(None),
            flee_range: Cell::new(370.0),
            rebuild_period: Cell::new(Self::defaultRebuildPeriod),
            always_flee: Cell::new(false),
            only_assist: Cell::new(false),
            found: Cell::new(false),
            retreat_timer: Cell::new(0.0),
        }
    }

    /// `new BuilderAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `new BuilderAI(boolean alwaysFlee, float fleeRange)`
    pub fn with_flee(always_flee: bool, flee_range: f32) -> Rc<Self> {
        let ai = Self::new_part();
        ai.always_flee.set(always_flee);
        ai.flee_range.set(flee_range);
        Rc::new(ai)
    }

    /// `init()`
    pub fn init(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        if s.rebuild_period.get() == Self::defaultRebuildPeriod && unit.team().rules().build_ai {
            s.rebuild_period.set(10.0);
        }
    }

    /// `shouldFire()`
    pub fn should_fire(this: &dyn AIControllerT) -> bool {
        let unit = this.find_class::<Self>().unwrap().base.unit();
        let controller = unit.controller_opt();
        match controller.as_ref().and_then(|c| c.controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>()) {
            Some(ai) => crate::ai::types::command_ai::CommandAI::should_fire(ai),
            None => true,
        }
    }

    /// `shouldShoot()`
    pub fn should_shoot(this: &dyn AIControllerT) -> bool {
        let unit = this.find_class::<Self>().unwrap().base.unit();
        !unit.is_building() && unit.type_().can_attack.get()
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let ty = unit.type_();

        if s.base.target.borrow().is_some() && (this.vt().should_shoot)(this) {
            let t = s.base.target.borrow().clone().unwrap();
            unit.look_at_pos(t.as_posc().unwrap());
        } else if !ty.flying.get() {
            unit.look_at(unit.pref_rotation());
        }

        unit.set_update_building(true);

        if s.assist_following.borrow().as_ref().is_some_and(|u| !u.is_valid()) {
            *s.assist_following.borrow_mut() = None;
        }
        if s.following.borrow().as_ref().is_some_and(|u| !u.is_valid()) {
            *s.following.borrow_mut() = None;
        }

        let __tmp = s.assist_following.borrow().clone();
        if let Some(af) = __tmp {
            if af.actively_building() {
                *s.following.borrow_mut() = Some(af);
            }
        }

        let mut moving = false;
        let hold = AIController::has_stance(this, Some(UnitStance::hold_position()));

        let __tmp = s.following.borrow().clone();
        if let Some(f) = __tmp {
            s.retreat_timer.set(0.0);
            if !f.is_valid() || !f.actively_building() {
                *s.following.borrow_mut() = None;
                unit.plans().clear();
                return;
            }
            let mut plans = unit.plans();
            plans.clear();
            if let Some(bp) = f.build_plan() {
                plans.push_front(bp);
            }
            *s.last_plan.borrow_mut() = None;
        } else if (unit.build_plan().is_none() || s.always_flee.get()) && !hold {
            if s.base.timer.borrow_mut().get_id(AIController::timerTarget4, 40.0) {
                *s.enemy.borrow_mut() = (this.vt().target)(this, unit.x(), unit.y(), s.flee_range.get(), true, true);
            }
            let next = s.retreat_timer.get() + Time::get().delta;
            s.retreat_timer.set(next);
            if (next >= Self::retreatDelay || s.always_flee.get()) && s.enemy.borrow().is_some() {
                unit.clear_building();
                if let Some(core) = unit.closest_core() {
                    if !unit.within_pos(core.as_posc().unwrap(), Self::retreatDst) {
                        AIController::move_to(this, Some(core.as_posc().unwrap()), Self::retreatDst);
                        moving = true;
                    }
                }
            }
        }

        if let Some(req) = unit.build_plan() {
            if !s.always_flee.get() {
                s.retreat_timer.set(0.0);
            }
            if !req.breaking.get() && s.base.timer.borrow_mut().get_id(AIController::timerTarget2, 40.0) {
                for player in Groups::player().iter() {
                    if player.is_builder() {
                        if let Some(pu) = player.unit() {
                            if pu.actively_building() {
                                if let Some(pplan) = pu.build_plan() {
                                    if pplan.same_pos(&req) && pplan.breaking.get() {
                                        unit.plans().pop_front();
                                        unit.team().data().plans.borrow_mut().retain(|p| p.x != req.x.get() as i16 || p.y != req.y.get() as i16);
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }
            }

            let valid = !s.last_plan.borrow().as_ref().is_some_and(|lp| lp.removed.get())
                && (req.tile().is_some_and(|t| {
                    t.build().is_some_and(|b| {
                        b.find_class::<crate::world::blocks::construct_block::ConstructBuild>().is_some_and(|cons| {
                            req.block.get().is_some_and(|rb| std::ptr::addr_eq(cons.current.get() as *const dyn crate::world::block::BlockT, rb as *const dyn crate::world::block::BlockT))
                        })
                    })
                }) || if req.breaking.get() {
                    crate::world::build_::Build::valid_break(unit.team(), req.x.get(), req.y.get())
                } else {
                    crate::world::build_::Build::valid_place(req.block.get().expect("NullPointerException: BuildPlan.block"), unit.team(), req.x.get(), req.y.get(), req.rotation.get())
                });
            if valid {
                if !hold {
                    let range = (ty.build_range.get() - ty.hit_size.get() * 2.0).min(Self::buildRadius);
                    if let Some(tile) = req.tile() {
                        AIController::move_to_smooth(this, Some(&*tile), range, 20.0);
                        moving = !unit.within_pos(&*tile, range);
                    }
                } else if !unit.within_pos(&*req, ty.build_range.get() - Vars::tilesize as f32) && !Vars::state().rules.infinite_resources {
                    unit.plans().pop_front();
                    *s.last_plan.borrow_mut() = None;
                }
            } else {
                unit.plans().pop_front();
                *s.last_plan.borrow_mut() = None;
            }
        } else {
            let __tmp = s.assist_following.borrow().clone();
            if let Some(af) = __tmp {
                if !hold {
                    let dist = af.type_().hit_size.get() + ty.hit_size.get() / 2.0 + 60.0;
                    AIController::move_to(this, Some(af.as_posc().unwrap()), dist);
                    moving = !unit.within_pos(af.as_posc().unwrap(), af.type_().hit_size.get() + ty.hit_size.get() / 2.0 + 65.0);
                }
            }

            if s.base.timer.borrow_mut().get_id(AIController::timerTarget2, 20.0) {
                s.found.set(false);

                let unit_pos = unit.clone();
                let mut picked: Option<Rc<dyn crate::gen_::Unitc>> = None;
                Units::nearby_team(Some(unit.team()), unit.x(), unit.y(), Self::buildRadius, &mut |u| {
                    if s.found.get() {
                        return;
                    }

                    if u.can_build() && !Rc::ptr_eq(&(u.clone() as Rc<dyn crate::gen_::Unitc>), &unit_pos) && u.actively_building() {
                        if let Some(plan) = u.build_plan() {
                            if let Some(build) = Vars::world().build(plan.x.get(), plan.y.get()) {
                                if let Some(cons) = build.find_class::<crate::world::blocks::construct_block::ConstructBuild>() {
                                    let dist = (build.dst_pos(unit_pos.as_posc().unwrap()) - ty.build_range.get()).min(0.0);

                                    // make sure you can reach the plan in time
                                    if dist / unit_pos.speed() < cons.build_cost.get() * 0.9 {
                                        picked = Some(u.clone());
                                        s.found.set(true);
                                    }
                                }
                            }
                        }
                    }
                });
                if picked.is_some() {
                    *s.following.borrow_mut() = picked;
                }

                if s.only_assist.get() {
                    let mut min_dst = f32::MAX;
                    let mut closest = None;
                    for player in Groups::player().iter() {
                        if !player.dead() && player.is_builder() && std::ptr::eq(player.team(), unit.team()) {
                            let dst = player.dst2_pos(unit.as_posc().unwrap());
                            if dst < min_dst {
                                closest = Some(player);
                                min_dst = dst;
                            }
                        }
                    }
                    *s.assist_following.borrow_mut() = closest.and_then(|p| p.unit());
                }
            }

            // find new plan
            if !s.only_assist.get() && !unit.team().data().plans.borrow().is_empty() && s.following.borrow().is_none() && s.base.timer.borrow_mut().get_id(AIController::timerTarget3, s.rebuild_period.get()) {
                let data = unit.team().data();
                let mut blocks = data.plans.borrow_mut();

                if hold {
                    // essentially build turret behavior (find first plan in range)
                    let ts = Vars::tilesize as f32;
                    let mut found_i = None;
                    for (i, block) in blocks.iter().enumerate() {
                        if Vars::state().rules.infinite_resources || unit.within_xy(block.x as f32 * ts, block.y as f32 * ts, ty.build_range.get()) {
                            if crate::world::build_::Build::valid_place(block.block, unit.team(), block.x as i32, block.y as i32, block.rotation as i32) {
                                unit.add_build(Rc::new(BuildPlan::new_config(block.x as i32, block.y as i32, block.rotation as i32, Some(block.block), block.config.clone())));
                                found_i = Some(i);
                                break;
                            }
                        }
                    }
                    if let Some(i) = found_i {
                        // shift build plan to tail so next unit builds something else
                        let b = blocks.remove(i).unwrap();
                        *s.last_plan.borrow_mut() = Some(b.clone());
                        blocks.push_back(b);
                    }
                } else {
                    let block = blocks.front().cloned().unwrap();

                    // check if it's already been placed
                    if Vars::world().tile(block.x as i32, block.y as i32).is_some_and(|t| std::ptr::addr_eq(t.block() as *const dyn crate::world::block::BlockT, block.block as *const dyn crate::world::block::BlockT)) {
                        blocks.pop_front();
                    } else if crate::world::build_::Build::valid_place(block.block, unit.team(), block.x as i32, block.y as i32, block.rotation as i32)
                        && (!s.always_flee.get() || !s.near_enemy(block.x as i32, block.y as i32))
                    {
                        // check if it's valid
                        *s.last_plan.borrow_mut() = Some(block.clone());
                        // add build plan
                        unit.add_build(Rc::new(BuildPlan::new_config(block.x as i32, block.y as i32, block.rotation as i32, Some(block.block), block.config.clone())));
                        // shift build plan to tail so next unit builds something else
                        let b = blocks.pop_front().unwrap();
                        blocks.push_back(b);
                    } else {
                        // shift head of queue to tail, try something else next time
                        let b = blocks.pop_front().unwrap();
                        blocks.push_back(b);
                    }
                }
            }
        }

        if !ty.flying.get() {
            let floor = unit.floor_on();
            let boost = ty.boost_when_building.get() || moving || floor.is_duct.get() || floor.damage_taken.get() > 0.0 || floor.is_deep();
            unit.update_boosting(boost);
        }
    }

    /// `nearEnemy(int x, int y)`
    pub fn near_enemy(&self, x: i32, y: i32) -> bool {
        let range = self.flee_range.get();
        let unit = self.base.unit();
        Units::near_enemy(
            unit.team(),
            (x * Vars::tilesize) as f32 - range / 2.0,
            (y * Vars::tilesize) as f32 - range / 2.0,
            range,
            range,
        )
    }

    /// `fallback()`
    pub fn fallback(this: &dyn AIControllerT) -> Option<Rc<dyn AIControllerT>> {
        let unit = this.ai().unit();
        if unit.team().is_ai() && unit.team().rules().prebuild_ai {
            return Some(crate::ai::types::prebuild_ai::PrebuildAI::new());
        }
        Some(if unit.type_().flying.get() {
            FlyingAI::new()
        } else {
            GroundAI::new()
        })
    }

    /// `useFallback()`
    pub fn use_fallback(this: &dyn AIControllerT) -> bool {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        if unit.team().is_ai() && unit.team().rules().prebuild_ai {
            return true;
        }
        let rules = &Vars::state().rules;
        rules.waves && std::ptr::eq(unit.team(), rules.wave_team) && !unit.team().rules().rts_ai
    }
}
