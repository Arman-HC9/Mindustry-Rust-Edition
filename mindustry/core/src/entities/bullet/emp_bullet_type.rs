// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/EmpBulletType.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;
use crate::content::fx::Fx;
use crate::entities::damage::Damage;
use crate::entities::units_class::Units;
use crate::gen_::*;
use crate::vars::Vars;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `EmpBulletType`
#[derive(Clone)]
pub struct EmpBulletType {
    pub basic_bullet_type: BasicBulletType,
    pub radius: Cell<f32>,
    pub time_increase: Cell<f32>,
    pub time_duration: Cell<f32>,
    pub power_damage_scl: Cell<f32>,
    pub power_scl_decrease: Cell<f32>,
    pub hit_power_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub chain_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub apply_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub hit_units: Cell<bool>,
    pub unit_damage_scl: Cell<f32>,
}

impl std::ops::Deref for EmpBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(EmpBulletType, basic_bullet_type, EmpBulletType::VT);
crate::impl_bullet_type!(EmpBulletType);

impl EmpBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.EmpBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { hit: Self::hit, ..BasicBulletType::BVT };

    /// The fields and the constructor body of `EmpBulletType()`.
    pub fn new_part() -> EmpBulletType {
        EmpBulletType {
            basic_bullet_type: BasicBulletType::new_part(),
            radius: Cell::new(100.0),
            time_increase: Cell::new(2.5),
            time_duration: Cell::new(60.0 * 10.0),
            power_damage_scl: Cell::new(2.0),
            power_scl_decrease: Cell::new(0.2),
            hit_power_effect: Cell::new(crate::content::fx::Fx::hit_emp_spark().this()),
            chain_effect: Cell::new(crate::content::fx::Fx::chain_emp().this()),
            apply_effect: Cell::new(crate::content::fx::Fx::heal().this()),
            hit_units: Cell::new(true),
            unit_damage_scl: Cell::new(0.7),
        }
    }

    /// `EmpBulletType()`
    pub fn new() -> &'static EmpBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl EmpBulletType {
    /// `hit(Bullet b, float x, float y, boolean createFrags)`
    pub fn hit(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, x: f32, y: f32, create_frags: bool) {
        BulletType::hit_base(this, b, x, y, create_frags);
        let me = this.part::<EmpBulletType>();
        if !b.absorbed() {
            let team = b.team();
            Vars::indexer().all_buildings(x, y, me.radius.get(), |other| {
                let mut other = other.clone();
                if std::ptr::eq(other.team(), team) {
                    if other.block().has_power.get() && other.block().can_overdrive.get() && other.time_scale() < me.time_increase.get() {
                        other.apply_boost(me.time_increase.get(), me.time_duration.get());
                        me.chain_effect.get().at_full(x, y, 0.0, me.hit_color.get(), Some(Rc::new(other.clone())));
                        me.apply_effect.get().at_pos_rot(&*other, other.block().size.get() as f32 * 7.0);
                    }

                    if other.block().has_power.get() && other.damaged() {
                        other.heal_amount(me.heal_percent.get() / 100.0 * other.max_health() + me.heal_amount.get());
                        Fx::heal_block_full().at_full(other.x(), other.y(), other.block().size.get() as f32, me.hit_color.get(), Some(Rc::new(other.block())));
                        me.apply_effect.get().at_pos_rot(&*other, other.block().size.get() as f32 * 7.0);
                    }
                } else if other.power().is_some() {
                    if let Some(absorber) = Damage::find_absorber(team, x, y, other.x(), other.y()) {
                        other = absorber;
                    }

                    let produced = other.power().as_ref().map_or(0.0, |p| p.graph().get_last_power_produced());
                    if other.power().is_some() && produced > 0.0 {
                        other.apply_slowdown(me.power_scl_decrease.get(), me.time_duration.get());
                        other.damage(me.damage.get() * me.power_damage_scl.get());
                        me.hit_power_effect.get().at_rot_color(other.x(), other.y(), Angles::angle(b.x(), b.y(), other.x(), other.y()), me.hit_color.get());
                        me.chain_effect.get().at_full(x, y, 0.0, me.hit_color.get(), Some(Rc::new(other.clone())));
                    }
                }
            });

            if me.hit_units.get() {
                Units::nearby_enemies(team, x, y, me.radius.get(), &mut |other| {
                    if !std::ptr::eq(other.team(), team) && other.hittable() {
                        if Damage::find_absorber(team, x, y, other.x(), other.y()).is_some() {
                            return;
                        }

                        me.hit_power_effect.get().at_rot_color(other.x(), other.y(), Angles::angle(b.x(), b.y(), other.x(), other.y()), me.hit_color.get());
                        me.chain_effect.get().at_full(x, y, 0.0, me.hit_color.get(), Some(Rc::new(other.clone())));
                        other.damage(me.damage.get() * me.unit_damage_scl.get());
                        if Mathf::chance(me.status_chance.get() as f64) {
                            if let Some(status) = me.status.get() {
                                other.apply_duration(status, me.status_duration.get());
                            }
                        }
                    }
                });
            }
        }
    }
}
