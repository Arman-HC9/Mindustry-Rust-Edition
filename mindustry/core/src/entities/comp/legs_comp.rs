// port of: Mindustry-160.8/core/src/mindustry/entities/comp/LegsComp.java

//! Port notes: `Tmp` vectors and the static `straightVec` are locals.

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::angles::Angles;
use crate::content::fx::Fx;
use crate::entities::damage::Damage;
use crate::entities::effect_class::Effect;
use crate::entities::leg_destroy_data::LegDestroyData;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::entities::entity_collisions::{EntityCollisions, SolidPred};
use crate::entities::leg::Leg;
use crate::gen_::*;
use crate::graphics::inverse_kinematics::InverseKinematics;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;

#[implements(Posc, Rotc, Hitboxc, Unitc)]
#[component]
pub struct LegsComp {
    #[transient]
    #[init(Vec::new())]
    legs: Vec<Leg>,
    #[transient]
    total_length: f32,
    #[transient]
    move_space: f32,
    #[transient]
    base_rotation: f32,
    #[transient]
    last_deep_floor: Option<&'static Floor>,
    #[transient]
    #[init(arc_core::math::geom::vec2::Vec2::new(0.0, 0.0))]
    cur_move_offset: Vec2,
}

impl LegsComp {
    /// `solidity()`
    #[replace]
    pub fn solidity<E: Unitc + ?Sized>(this: &E) -> Option<SolidPred> {
        if this.ignore_solids() {
            None
        } else if this.type_().allow_leg_step.get() {
            Some(Rc::new(EntityCollisions::legs_solid))
        } else {
            Some(Rc::new(EntityCollisions::solid))
        }
    }

    /// `drownFloor()`
    #[replace]
    pub fn drown_floor<E: Legsc + ?Sized>(this: &E) -> Option<&'static Floor> {
        this.last_deep_floor()
    }

    /// `add()`
    pub fn add<E: Unitc + Legsc + ?Sized>(this: &E) {
        this.reset_legs();
    }

    /// `unloaded()`
    pub fn unloaded<E: Unitc + Legsc + ?Sized>(this: &E) {
        this.reset_legs_length(1.0);
    }

    /// `destroy()`
    #[method_priority(-1)]
    pub fn destroy<E: Unitc + Legsc + ?Sized>(this: &E) {
        if !this.is_added() || Vars::headless() {
            return;
        }

        let ty = this.type_();
        let leg_explode_rad = ty.leg_region.borrow().height as f32 / 4.0 / 1.45;

        // create effects for legs being destroyed
        let legs = this.legs().clone();
        for (i, l) in legs.iter().enumerate() {
            let mut base = this.leg_offset(i as i32);
            base.add_xy(this.x(), this.y());

            let mut v2 = l.base;
            v2.sub(&l.joint).inv().set_length(ty.leg_extension.get());

            for vec in [base, l.joint, l.base] {
                Damage::dynamic_explosion_base_shake(vec.x, vec.y, 0.0, 0.0, 0.0, leg_explode_rad, Vars::state().rules.damage_explosions, false, Some(this.team()), ty.death_explosion_effect.get(), 3.0);
            }

            Fx::leg_destroy().at_full(base.x, base.y, 0.0, Color::white, Some(Rc::new(LegDestroyData::new(base, l.joint, ty.leg_region.borrow().clone()))));
            let mut jp = l.joint;
            jp.add(&v2);
            Fx::leg_destroy().at_full(l.joint.x, l.joint.y, 0.0, Color::white, Some(Rc::new(LegDestroyData::new(jp, l.base, ty.leg_base_region.borrow().clone()))));
        }
    }

    /// `resetLegs()`
    pub fn reset_legs<E: Unitc + Legsc + ?Sized>(this: &E) {
        this.reset_legs_length(this.type_().leg_length.get());
    }

    /// `resetLegs(float legLength)`
    pub fn reset_legs_length<E: Unitc + Legsc + ?Sized>(this: &E, leg_length: f32) {
        let ty = this.type_();
        let count = ty.leg_count.get();
        *this.legs() = vec![Leg::default(); count.max(0) as usize];

        if ty.lock_leg_base.get() {
            this.set_base_rotation(this.rotation());
        }

        for i in 0..count {
            let mut l = Leg::default();
            let dst_rot = this.leg_angle(i);
            let mut base_offset = this.leg_offset(i);
            base_offset.add_xy(this.x(), this.y());
            l.joint.trns(dst_rot, leg_length / 2.0).add(&base_offset);
            l.base.trns(dst_rot, leg_length).add(&base_offset);
            this.legs()[i as usize] = l;
        }

        this.set_total_length(Mathf::random_f(100.0));
    }

    /// `update()`
    pub fn update<E: Unitc + Legsc + ?Sized>(this: &E) {
        let ty = this.type_();
        let d = Time::get().delta;
        if Mathf::dst_origin(this.delta_x(), this.delta_y()) > 0.001 {
            this.set_base_rotation(Angles::move_toward(this.base_rotation(), Mathf::angle(this.delta_x(), this.delta_y()), ty.rotate_speed.get()));
        }

        if ty.lock_leg_base.get() {
            this.set_base_rotation(this.rotation());
        }

        let leg_length = ty.leg_length.get();

        // set up initial leg positions
        if this.legs().len() as i32 != ty.leg_count.get() {
            this.reset_legs();
        }

        let move_speed = ty.leg_speed.get();
        let n = this.legs().len() as i32;
        let div = (n / ty.leg_group_size.get()).max(2);
        this.set_move_space(leg_length / 1.6 / (div as f32 / 2.0) * ty.leg_move_space.get());
        // TODO should move legs even when still, based on speed. also, to prevent "slipping", make sure legs move when
        // they are too far from their destination
        this.set_total_length(
            this.total_length()
                + if ty.leg_continuous_move.get() { ty.speed.get() * this.speed_multiplier() * d } else { Mathf::dst_origin(this.delta_x(), this.delta_y()) },
        );

        let trns = this.move_space() * 0.85 * ty.leg_forward_scl.get();

        // rotation + offset vector (`Tmp.v4`)
        let moving = this.moving();
        let mut move_target = Vec2::new(0.0, 0.0);
        if moving {
            move_target.trns(Angles::angle(0.0, 0.0, this.delta_x(), this.delta_y()), trns);
        }
        // make it smooth, not jumpy
        let move_offset = {
            let mut c = this.cur_move_offset();
            c.lerp_delta(&move_target, 0.1);
            *c
        };

        this.set_last_deep_floor(None);
        let mut deeps = 0;

        let move_space = this.move_space();
        for i in 0..n {
            let dst_rot = this.leg_angle(i);
            let mut base_offset = this.leg_offset(i);
            base_offset.add_xy(this.x(), this.y());
            let mut l = this.legs()[i as usize].clone();

            // TODO is limiting twice necessary?
            l.joint.sub(&base_offset).clamp_length(ty.leg_min_length.get() * leg_length / 2.0, ty.leg_max_length.get() * leg_length / 2.0).add(&base_offset);
            l.base.sub(&base_offset).clamp_length(ty.leg_min_length.get() * leg_length, ty.leg_max_length.get() * leg_length).add(&base_offset);

            let stage_f = (this.total_length() + i as f32 * ty.leg_pair_offset.get()) / move_space;
            let stage = arc_core::rt::java::f2i(stage_f);
            let group = stage % div;
            let mv = i % div == group;
            let mut side = i < n / 2;
            // back legs have reversed directions
            let back_leg = ((i as f32 + 0.5) - n as f32 / 2.0).abs() <= 0.501;
            if back_leg && ty.flip_back_legs.get() {
                side = !side;
            }
            if ty.flip_leg_side.get() {
                side = !side;
            }

            l.moving = mv;
            l.stage = if moving { stage_f % 1.0 } else { Mathf::lerp_delta(l.stage, 0.0, 0.1) };

            let tile = Vars::world().tile_world(l.base.x, l.base.y);
            let floor = match &tile {
                None => Floor::of_block(crate::content::blocks::Blocks::air()),
                Some(t) => t.floor(),
            };

            if tile.as_ref().is_some_and(|t| t.is_deep()) {
                deeps += 1;
                this.set_last_deep_floor(Some(floor));
            }

            if l.group != group {
                // create effect when transitioning to a group it can't move in
                if !mv && (moving || !ty.leg_continuous_move.get()) && i % div == l.group {
                    if !Vars::headless() && !this.in_fog_to(Vars::player().team()) {
                        let floor_color = match &tile {
                            None => Color::clear,
                            Some(t) => t.get_floor_color(),
                        };
                        if floor.is_liquid.get() && tile.as_ref().is_some_and(|t| std::ptr::addr_eq(t.block() as *const dyn crate::world::block::BlockT, crate::content::blocks::Blocks::air() as *const dyn crate::world::block::BlockT)) {
                            floor.walk_effect.get().at_rot_color(l.base.x, l.base.y, ty.ripple_scale.get(), floor_color);
                            floor.walk_sound.borrow().at_volume(this.x(), this.y(), 1.0, floor.walk_sound_volume.get());
                        } else {
                            Fx::unit_land_small().at_full(l.base.x, l.base.y, ty.ripple_scale.get(), floor_color, None);
                            ty.step_sound.borrow().at_volume(l.base.x, l.base.y, ty.step_sound_pitch.get() + Mathf::range(ty.step_sound_pitch_range.get()), ty.step_sound_volume.get());
                        }

                        // shake when legs contact ground
                        if ty.step_shake.get() > 0.0 {
                            Effect::shake_xy(ty.step_shake.get(), ty.step_shake.get(), l.base.x, l.base.y);
                        }
                    }

                    if ty.leg_splash_damage.get() > 0.0 && !this.disarmed() {
                        Damage::damage_full(Some(this.team()), l.base.x, l.base.y, ty.leg_splash_range.get(), ty.leg_splash_damage.get() * Vars::state().rules.unit_damage(this.team()), false, true, true);

                        if let Some(t) = &tile {
                            if t.block().unit_move_breakable.get() {
                                crate::world::blocks::construct_block::ConstructBlock::deconstruct_finish(Some(t.clone()), Some(t.block()), this.rc_unitc());
                            }
                        }
                    }
                }
                l.group = group;
            }

            // leg destination (`Tmp.v1`)
            let mut leg_dest = Vec2::new(0.0, 0.0);
            leg_dest.trns(dst_rot, leg_length * ty.leg_length_scl.get()).add(&base_offset).add(&move_offset);
            // join destination (`Tmp.v2`)
            let mut joint_dest = Vec2::new(0.0, 0.0);
            let mut rel = l.base;
            rel.sub(&base_offset);
            InverseKinematics::solve_side(leg_length / 2.0, leg_length / 2.0, &rel, side, &mut joint_dest);
            joint_dest.add(&base_offset);

            if mv {
                let move_fract = stage_f % 1.0;
                l.base.lerp_delta(&leg_dest, move_fract);
                l.joint.lerp_delta(&joint_dest, move_fract / 2.0);
            }

            l.joint.lerp_delta(&joint_dest, move_speed / 4.0);

            // limit again after updating
            l.joint.sub(&base_offset).clamp_length(ty.leg_min_length.get() * leg_length / 2.0, ty.leg_max_length.get() * leg_length / 2.0).add(&base_offset);
            l.base.sub(&base_offset).clamp_length(ty.leg_min_length.get() * leg_length, ty.leg_max_length.get() * leg_length).add(&base_offset);

            this.legs()[i as usize] = l;
        }

        // when at least 1 leg is touching land, it can't drown
        if deeps != n || !this.floor_on().is_deep() {
            this.set_last_deep_floor(None);
        }
    }

    /// `legOffset(Vec2 out, int index)`: returns the vector (the Java `out` argument)
    pub fn leg_offset<E: Unitc + Legsc + ?Sized>(this: &E, index: i32) -> Vec2 {
        let ty = this.type_();
        let mut out = Vec2::new(0.0, 0.0);
        out.trns(this.default_leg_angle(index), ty.leg_base_offset.get());

        if ty.leg_straightness.get() > 0.0 {
            // `straightVec`
            let mut straight = Vec2::new(0.0, 0.0);
            straight.trns(this.default_leg_angle(index) - this.base_rotation(), ty.leg_base_offset.get());
            straight.y = Mathf::sign(straight.y) as f32 * ty.leg_base_offset.get() * ty.leg_straight_length.get();
            straight.rotate(this.base_rotation());
            out.lerp(&straight, ty.base_leg_straightness.get());
        }

        out
    }

    /// @return outwards facing angle of leg at the specified index.
    /// `legAngle(int index)`
    pub fn leg_angle<E: Unitc + Legsc + ?Sized>(this: &E, index: i32) -> f32 {
        let ty = this.type_();
        if ty.leg_straightness.get() > 0.0 {
            let n = this.legs().len() as i32;
            return Mathf::slerp(this.default_leg_angle(index), (if index >= n / 2 { -90.0 } else { 90.0 }) + this.base_rotation(), ty.leg_straightness.get());
        }
        this.default_leg_angle(index)
    }

    /// `defaultLegAngle(int index)`
    pub fn default_leg_angle<E: Legsc + ?Sized>(this: &E, index: i32) -> f32 {
        let n = this.legs().len() as f32;
        this.base_rotation() + 360.0 / n * index as f32 + (360.0 / n / 2.0)
    }
}
