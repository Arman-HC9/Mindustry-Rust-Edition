// port of: Mindustry-160.8/core/src/mindustry/entities/comp/ShieldComp.java

use arc_core::math::mathf::{java_fmax, java_fmin};
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::fx::Fx;
use crate::entities::damage::Damage;
use crate::gen_::*;
use crate::vars::Vars;

#[implements(Healthc, Posc)]
#[component]
pub struct ShieldComp {
    /// Absorbs health damage.
    shield: f32,
    /// Subtracts an amount from damage. No need to save.
    #[transient]
    armor: f32,
    /// Shield opacity.
    #[transient]
    shield_alpha: f32,
}

impl ShieldComp {
    /// `damage(float amount)`
    #[replace]
    pub fn damage<E: Unitc + ?Sized>(this: &E, amount: f32) {
        // apply armor and scaling effects
        let armor = if this.armor_override() >= 0.0 { this.armor_override() } else { this.armor() };
        this.raw_damage(Damage::apply_armor(amount, armor) / this.health_multiplier() / Vars::state().rules.unit_health(this.team()));
    }

    /// `damagePierce(float amount, boolean withEffect)`
    #[replace]
    pub fn damage_pierce_effect<E: Unitc + ?Sized>(this: &E, amount: f32, with_effect: bool) {
        let pre = this.hit_time();

        this.raw_damage(amount / this.health_multiplier() / Vars::state().rules.unit_health(this.team()));

        if !with_effect {
            this.set_hit_time(pre);
        }
    }

    /// `damageArmorMult(float amount, float armorMult, boolean withEffect)`
    #[replace]
    pub fn damage_armor_mult_effect<E: Unitc + ?Sized>(this: &E, amount: f32, armor_mult: f32, with_effect: bool) {
        let pre = this.hit_time();

        let armor = if this.armor_override() >= 0.0 { this.armor_override() * armor_mult } else { this.armor() * armor_mult };
        this.raw_damage(Damage::apply_armor(amount, armor) / this.health_multiplier() / Vars::state().rules.unit_health(this.team()));

        if !with_effect {
            this.set_hit_time(pre);
        }
    }

    /// `rawDamage(float amount)` (protected)
    pub fn raw_damage<E: Unitc + ?Sized>(this: &E, mut amount: f32) {
        let had_shields = this.shield() > 0.0001;

        if this.health().is_nan() {
            this.set_health(0.0);
        }

        if had_shields {
            this.set_shield_alpha(1.0);
        }

        let shield_damage = java_fmin(java_fmax(this.shield(), 0.0), amount);
        this.set_shield(this.shield() - shield_damage);
        this.set_hit_time(1.0);
        amount -= shield_damage;

        if amount > 0.0 && this.type_().killable.get() {
            this.set_health(this.health() - amount);
            if this.health() <= 0.0 && !this.dead() {
                this.kill();
            }

            if had_shields && this.shield() <= 0.0001 {
                let data = this.rc_entityc().map(crate::entities::effect_class::entity_data);
                Fx::unit_shield_break().at_full(this.x(), this.y(), 0.0, this.type_().shield_color(this.as_unitc().unwrap()), data);
            }
        }
    }

    /// `update()`
    pub fn update<E: Shieldc + ?Sized>(this: &E) {
        this.set_shield_alpha(this.shield_alpha() - Time::get().delta / 15.0);
        if this.shield_alpha() < 0.0 {
            this.set_shield_alpha(0.0);
        }
    }
}
