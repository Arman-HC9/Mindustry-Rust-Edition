// port of: Mindustry-160.8/core/src/mindustry/entities/comp/TankComp.java

use arc_core::math::geom::geometry::d8;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::rt::fdlibm;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;

#[implements(Posc, Hitboxc, Unitc, ElevationMovec)]
#[component]
pub struct TankComp {
    #[transient]
    tread_effect_time: f32,
    #[transient]
    #[init(1.0)]
    last_slowdown: f32,
    #[transient]
    tread_time: f32,
    #[transient]
    walked: bool,
    #[transient]
    last_deep_floor: Option<&'static Floor>,
}

impl TankComp {
    /// `update()`
    pub fn update<E: Unitc + Tankc + ?Sized>(this: &E) {
        // dust
        if (this.walked() || (Vars::net().client() && this.delta_len() >= 0.01)) && !Vars::headless() && !this.in_fog_to(Vars::player().team()) {
            this.set_tread_effect_time(this.tread_effect_time() + Time::get().delta);
            let ty = this.type_();
            let tread_rects = ty.tread_rects.borrow();
            if this.tread_effect_time() >= 6.0 && !tread_rects.is_empty() {
                // first rect should always be at the back
                let tread_rect = tread_rects[0];

                let x_offset = (-(tread_rect.x + tread_rect.width / 2.0)) / 4.0;
                let y_offset = (-(tread_rect.y + tread_rect.height / 2.0)) / 4.0;

                for &i in Mathf::signs.iter() {
                    let mut v = Vec2::new(x_offset * i as f32, y_offset - tread_rect.height / 2.0 / 4.0);
                    v.rotate(this.rotation() - 90.0);

                    // TODO could fin for a while
                    if let Some(effect) = ty.tread_effect.get() {
                        crate::entities::effect_class::Effect::floor_dust_angle(effect, v.x + this.x(), v.y + this.y(), this.rotation() + 180.0);
                    }
                }

                this.set_tread_effect_time(0.0);
            }

            Vars::control().sound.loop_pos(&ty.tank_move_sound.borrow(), this.as_posc().expect("Posc"), ty.tank_move_volume.get());
        }

        this.set_last_deep_floor(None);
        let mut any_non_deep = false;
        let ty = this.type_();
        let team = this.team();
        let ts = Vars::tilesize as f32;

        if ty.crush_fragile.get() && !this.disarmed() {
            for offset in d8.iter() {
                let other = Vars::world().build_world(this.x() + offset.x as f32 * ts, this.y() + offset.y as f32 * ts);
                if let Some(other) = other {
                    if !std::ptr::eq(other.team(), team) && other.block().crush_fragile.get() {
                        other.damage_team(Some(team), 999999999.0);
                    }
                }
            }
        }

        // calculate overlapping tiles so it slows down when going "over" walls
        let r = arc_core::rt::java::f2i(this.hit_size_field() * 0.75 / ts).max(0);
        let mut solids = 0;
        let total = (r * 2 + 1) * (r * 2 + 1);
        for dx in -r..=r {
            for dy in -r..=r {
                let t = Vars::world().tile_world(this.x() + dx as f32 * ts, this.y() + dy as f32 * ts);
                if t.as_ref().is_none_or(|t| t.solid()) {
                    solids += 1;
                }

                match &t {
                    Some(t) if t.floor().is_deep() => this.set_last_deep_floor(Some(t.floor())),
                    _ => any_non_deep = true,
                }

                let crush = ty.crush_damage.get() > 0.0 && !this.disarmed() && (this.walked() || this.delta_len() >= 0.01);
                // damage radius is 1 tile smaller to prevent it from just touching walls as it passes
                if let (true, Some(t)) = (crush, &t)
                    && dx.abs().max(dy.abs()) <= r - 1
                {
                    match t.build() {
                        Some(build) if !std::ptr::eq(build.team(), team) => {
                            build.damage_team(
                                Some(team),
                                ty.crush_damage.get()
                                    * Time::get().delta
                                    * t.block().crush_damage_multiplier.get()
                                    * Vars::state().rules.unit_damage(team)
                                    * ((this.speed_multiplier() - 1.0) / 5.0 + 1.0),
                            );
                        }
                        _ => {
                            if t.block().unit_move_breakable.get() {
                                crate::world::blocks::construct_block::ConstructBlock::deconstruct_finish(Some(t.clone()), Some(t.block()), this.rc_unitc());
                            }
                        }
                    }
                }
            }
        }

        if any_non_deep {
            this.set_last_deep_floor(None);
        }

        this.set_last_slowdown(Mathf::lerp(1.0, ty.crawl_slowdown.get(), Mathf::clamp(solids as f32 / total as f32 / ty.crawl_slowdown_frac.get(), 0.0, 1.0)));

        // trigger animation only when walking manually
        if this.walked() || Vars::net().client() {
            let len = this.delta_len();
            this.set_tread_time(this.tread_time() + len);
            this.set_walked(false);
        }
    }

    /// `floorSpeedMultiplier()`
    #[replace]
    pub fn floor_speed_multiplier<E: Unitc + Tankc + ?Sized>(this: &E) -> f32 {
        let on = if this.is_flying() || this.type_().hovering.get() { Floor::of_block(Blocks::air()) } else { this.floor_on() };
        // TODO take into account extra blocks
        fdlibm::pow(on.speed_multiplier.get() as f64, this.type_().floor_multiplier.get() as f64) as f32 * this.speed_multiplier() * this.last_slowdown()
    }

    /// `drownFloor()`
    #[replace]
    pub fn drown_floor<E: Unitc + Tankc + ?Sized>(this: &E) -> Option<&'static Floor> {
        if this.can_drown() { this.last_deep_floor() } else { None }
    }

    /// mark walking state when moving in a controlled manner
    /// `moveAt(Vec2 vector, float acceleration)`
    pub fn move_at_accel<E: Tankc + ?Sized>(this: &E, vector: Vec2, _acceleration: f32) {
        if !vector.is_zero_margin(0.001) {
            this.set_walked(true);
        }
    }

    /// mark walking state when moving in a controlled manner
    /// `approach(Vec2 vector)`
    pub fn approach<E: Tankc + ?Sized>(this: &E, vector: Vec2) {
        if !vector.is_zero_margin(0.001) {
            this.set_walked(true);
        }
    }
}
