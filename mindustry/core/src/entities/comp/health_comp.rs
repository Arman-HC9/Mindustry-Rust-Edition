// port of: Mindustry-160.8/core/src/mindustry/entities/comp/HealthComp.java

//! Overloads: `damage(float)` = `damage`, `damage(float, boolean)` = `damage_effect`, `damagePierce` =
//! `damage_pierce`/`damage_pierce_effect`, `damageArmorMult` = `damage_armor_mult`/`damage_armor_mult_effect`,
//! `heal()` = `heal`, `heal(float)` = `heal_amount` (components replacing them use the same names).

use arc_core::math::mathf::java_fmin;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Entityc, Posc)]
#[component]
pub struct HealthComp {
    health: f32,
    #[transient]
    hit_time: f32,
    #[transient]
    #[init(1.0)]
    max_health: f32,
    #[transient]
    dead: bool,
}

impl HealthComp {
    pub const hitDuration: f32 = 9.0;

    /// `isValid()`
    pub fn is_valid<E: Healthc + ?Sized>(this: &E) -> bool {
        !this.dead() && this.is_added()
    }

    /// `healthf()`
    pub fn healthf<E: Healthc + ?Sized>(this: &E) -> f32 {
        this.health() / this.max_health()
    }

    /// `update()`
    pub fn update<E: Healthc + ?Sized>(this: &E) {
        this.set_hit_time(this.hit_time() - Time::get().delta / Self::hitDuration);
    }

    /// `killed()`: implement by other components
    pub fn killed<E: Healthc + ?Sized>(_this: &E) {}

    /// `kill()`
    pub fn kill<E: Healthc + ?Sized>(this: &E) {
        if this.dead() {
            return;
        }

        this.set_health(java_fmin(this.health(), 0.0));
        this.set_dead(true);
        this.killed();
        this.remove();
    }

    /// `heal()`
    pub fn heal<E: Healthc + ?Sized>(this: &E) {
        this.set_dead(false);
        this.set_health(this.max_health());
    }

    /// `damaged()`
    pub fn damaged<E: Healthc + ?Sized>(this: &E) -> bool {
        this.health() < this.max_health() - 0.001
    }

    /// Damage and pierce armor.
    /// `damagePierce(float amount, boolean withEffect)`
    pub fn damage_pierce_effect<E: Healthc + ?Sized>(this: &E, amount: f32, with_effect: bool) {
        this.damage_effect(amount, with_effect);
    }

    /// Damage and pierce armor.
    /// `damagePierce(float amount)`
    pub fn damage_pierce<E: Healthc + ?Sized>(this: &E, amount: f32) {
        this.damage_pierce_effect(amount, true);
    }

    /// Damage and multiply armor received.
    /// `damageArmorMult(float amount, float armorMult, boolean withEffect)`
    pub fn damage_armor_mult_effect<E: Healthc + ?Sized>(this: &E, amount: f32, _armor_mult: f32, with_effect: bool) {
        this.damage_effect(amount, with_effect);
    }

    /// Damage and multiply armor received.
    /// `damageArmorMult(float amount, float armorMult)`
    pub fn damage_armor_mult<E: Healthc + ?Sized>(this: &E, amount: f32, armor_mult: f32) {
        this.damage_armor_mult_effect(amount, armor_mult, true);
    }

    /// `damage(float amount)`
    pub fn damage<E: Healthc + ?Sized>(this: &E, amount: f32) {
        if this.health().is_nan() {
            this.set_health(0.0);
        }

        this.set_health(this.health() - amount);
        this.set_hit_time(1.0);
        if this.health() <= 0.0 && !this.dead() {
            this.kill();
        }
    }

    /// `damage(float amount, boolean withEffect)`
    pub fn damage_effect<E: Healthc + ?Sized>(this: &E, amount: f32, with_effect: bool) {
        let pre = this.hit_time();

        this.damage(amount);

        if !with_effect {
            this.set_hit_time(pre);
        }
    }

    /// `damageContinuous(float amount)`
    pub fn damage_continuous<E: Healthc + ?Sized>(this: &E, amount: f32) {
        this.damage_effect(amount * Time::get().delta, this.hit_time() <= -10.0 + Self::hitDuration);
    }

    /// `damageContinuousPierce(float amount)`
    pub fn damage_continuous_pierce<E: Healthc + ?Sized>(this: &E, amount: f32) {
        this.damage_pierce_effect(amount * Time::get().delta, this.hit_time() <= -20.0 + Self::hitDuration);
    }

    /// `damageContinuousArmorMult(float amount, float armorMult)`
    pub fn damage_continuous_armor_mult<E: Healthc + ?Sized>(this: &E, amount: f32, armor_mult: f32) {
        this.damage_armor_mult_effect(amount * Time::get().delta, armor_mult, this.hit_time() <= -20.0 + Self::hitDuration);
    }

    /// `clampHealth()`
    pub fn clamp_health<E: Healthc + ?Sized>(this: &E) {
        this.set_health(java_fmin(this.health(), this.max_health()));
        if this.health().is_nan() {
            this.set_health(0.0);
        }
    }

    /// Heals by a flat amount.
    /// `heal(float amount)`
    pub fn heal_amount<E: Healthc + ?Sized>(this: &E, amount: f32) {
        this.set_health(this.health() + amount);
        this.clamp_health();
    }

    /// Heals by a 0-1 fraction of max health.
    /// `healFract(float amount)`
    pub fn heal_fract<E: Healthc + ?Sized>(this: &E, amount: f32) {
        this.heal_amount(amount * this.max_health());
    }
}
