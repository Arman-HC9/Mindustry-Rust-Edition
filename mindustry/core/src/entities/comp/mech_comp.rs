// port of: Mindustry-160.8/core/src/mindustry/entities/comp/MechComp.java

use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::d8;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::gen_::*;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;

#[implements(Posc, Hitboxc, Unitc, Mechc, ElevationMovec)]
#[component]
pub struct MechComp {
    #[sync_field(false)]
    #[sync_local]
    base_rotation: f32,
    #[transient]
    walk_time: f32,
    #[transient]
    walk_extension: f32,
    #[transient]
    walked: bool,
}

impl MechComp {
    /// `update()`
    pub fn update<E: Unitc + Mechc + ?Sized>(this: &E) {
        // trigger animation only when walking manually
        if this.walked() || Vars::net().client() || this.is_remote() {
            let len = this.delta_len();
            let ty = this.type_();
            let d = Time::get().delta;
            this.set_base_rotation(Angles::move_toward(
                this.base_rotation(),
                this.delta_angle(),
                ty.base_rotate_speed.get() * Mathf::clamp(len / ty.speed.get() / d, 0.0, 1.0) * d,
            ));
            this.set_walk_time(this.walk_time() + len);
            this.set_walked(false);
        }

        // update mech effects
        let _extend = this.walk_extend(false);
        let base = this.walk_extend(true);
        let extend_scl = base % 1.0;

        let last_extend = this.walk_extension();
        let ty = this.type_();

        if !Vars::headless() && extend_scl < last_extend && base % 2.0 > 1.0 && !this.is_flying() && !this.in_fog_to(Vars::player().team()) {
            let side = -Mathf::sign(_extend);
            let width = this.hit_size_field() / 2.0 * side as f32;
            let length = ty.mech_stride.get() * 1.35;

            let cx = this.x() + Angles::trnsx_xy(this.base_rotation(), length, width);
            let cy = this.y() + Angles::trnsy_xy(this.base_rotation(), length, width);

            if ty.step_shake.get() > 0.0 {
                crate::entities::effect_class::Effect::shake_xy(ty.step_shake.get(), ty.step_shake.get(), cx, cy);
            }

            if ty.mech_step_particles.get() {
                crate::entities::effect_class::Effect::floor_dust(cx, cy, this.hit_size_field() / 8.0);
            }
            ty.step_sound.borrow().at_volume(cx, cy, ty.step_sound_pitch.get() + Mathf::range(0.1), ty.step_sound_volume.get());
        }

        this.set_walk_extension(extend_scl);
    }

    /// large mechs can only drown when all the nearby floors are deep
    /// `drownFloor()`
    #[replace]
    pub fn drown_floor<E: Unitc + ?Sized>(this: &E) -> Option<&'static Floor> {
        if this.hit_size_field() >= 12.0 && this.can_drown() {
            let ts = Vars::tilesize as f32;
            for p in d8.iter() {
                let f = Vars::world().floor_world(this.x() + p.x as f32 * ts, this.y() + p.y as f32 * ts);
                if !f.is_deep() {
                    return None;
                }
            }
        }
        Some(this.floor_on())
    }

    /// `walkExtend(boolean scaled)`
    pub fn walk_extend<E: Unitc + Mechc + ?Sized>(this: &E, scaled: bool) -> f32 {
        // now ranges from -maxExtension to maxExtension*3
        let stride = this.type_().mech_stride.get();
        let mut raw = this.walk_time() % (stride * 4.0);

        if scaled {
            return raw / stride;
        }

        if raw > stride * 3.0 {
            raw -= stride * 4.0;
        } else if raw > stride * 2.0 || raw > stride {
            raw = stride * 2.0 - raw;
        }

        raw
    }

    /// mechs use baseRotation to rotate, not rotation.
    /// `rotateMove(Vec2 vec)`
    #[replace]
    pub fn rotate_move<E: Unitc + Mechc + ?Sized>(this: &E, vec: Vec2) {
        // `Tmp.v2`
        let mut v = Vec2::new(0.0, 0.0);
        v.trns(this.base_rotation(), vec.len());
        this.move_at(v);

        if !vec.is_zero() {
            this.set_base_rotation(Angles::move_toward(
                this.base_rotation(),
                vec.angle(),
                this.type_().rotate_speed.get() * java_fmax(Time::get().delta, 1.0),
            ));
        }
    }

    /// mark walking state when moving in a controlled manner
    /// `moveAt(Vec2 vector, float acceleration)`
    pub fn move_at_accel<E: Mechc + ?Sized>(this: &E, vector: Vec2, _acceleration: f32) {
        if !vector.is_zero() {
            this.set_walked(true);
        }
    }

    /// mark walking state when moving in a controlled manner
    /// `approach(Vec2 vector)`
    pub fn approach<E: Mechc + ?Sized>(this: &E, vector: Vec2) {
        if !vector.is_zero_margin(0.001) {
            this.set_walked(true);
        }
    }
}
