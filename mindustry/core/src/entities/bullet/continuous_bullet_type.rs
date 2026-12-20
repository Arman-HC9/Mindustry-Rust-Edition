// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/ContinuousBulletType.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::mathf::java_fmax;
use crate::entities::damage::Damage;
use crate::entities::effect_class::Effect;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `ContinuousBulletType`
#[derive(Clone)]
pub struct ContinuousBulletType {
    pub bullet_type: BulletType,
    pub length: Cell<f32>,
    pub shake: Cell<f32>,
    pub damage_interval: Cell<f32>,
    pub large_hit: Cell<bool>,
    pub continuous: Cell<bool>,
    /// If a building fired this, whether to multiply damage by its timescale.
    pub timescale_damage: Cell<bool>,
}

impl std::ops::Deref for ContinuousBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(ContinuousBulletType, bullet_type, ContinuousBulletType::VT);
crate::impl_bullet_type!(ContinuousBulletType);

impl ContinuousBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.ContinuousBulletType", init: Self::init_content, ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { continuous_damage: Self::continuous_damage, estimate_dps: Self::estimate_dps, calculate_range: Self::calculate_range, init_bullet: Self::init_bullet, update: Self::update, current_length: Self::current_length, ..BulletType::BVT };

    /// The fields and the constructor body of `ContinuousBulletType()`.
    pub fn new_part() -> ContinuousBulletType {
        let this = ContinuousBulletType {
            bullet_type: BulletType::new_part(),
            length: Cell::new(220.0),
            shake: Cell::new(0.0),
            damage_interval: Cell::new(5.0),
            large_hit: Cell::new(false),
            continuous: Cell::new(true),
            timescale_damage: Cell::new(false),
        };
        this.remove_after_pierce.set(false);
        this.pierce_cap.set(-1);
        this.speed.set(0.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.shoot_effect.set(crate::content::fx::Fx::none().this());
        this.lifetime.set(16.0);
        this.impact.set(true);
        this.keep_velocity.set(false);
        this.collides.set(false);
        this.pierce.set(true);
        this.hittable.set(false);
        this.absorbable.set(false);
        this
    }

    /// `ContinuousBulletType()`
    pub fn new() -> &'static ContinuousBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl ContinuousBulletType {
    /// `init()`
    pub fn init_content(c: &dyn crate::ctype::content::ContentT) {
        let this = BulletType::of(c).this();
        BulletType::init_type(this);
        this.draw_size.set(java_fmax(this.draw_size.get(), this.part::<ContinuousBulletType>().length.get() * 2.0));
    }

    /// `continuousDamage()`
    pub fn continuous_damage(this: &dyn BulletTypeT) -> f32 {
        let me = this.part::<ContinuousBulletType>();
        if !me.continuous.get() {
            return -1.0;
        }
        me.damage.get() / me.damage_interval.get() * 60.0
    }

    /// `estimateDPS()`
    pub fn estimate_dps(this: &dyn BulletTypeT) -> f32 {
        let me = this.part::<ContinuousBulletType>();
        if !me.continuous.get() {
            return BulletType::estimate_dps_base(this);
        }
        // assume firing duration is about 100 by default, may not be accurate there's no way of knowing in this method
        // assume it pierces 3 blocks/units
        me.damage.get() * 100.0 / me.damage_interval.get() * 3.0
    }

    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        java_fmax(this.part::<ContinuousBulletType>().length.get(), this.max_range.get())
    }

    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        if !this.part::<ContinuousBulletType>().continuous.get() {
            Self::apply_damage(this, b);
        }
    }

    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let me = this.part::<ContinuousBulletType>();
        if !me.continuous.get() {
            return;
        }

        // damage every 5 ticks
        if b.timer_index(1, me.damage_interval.get()) {
            Self::apply_damage(this, b);
        }

        if me.shake.get() > 0.0 {
            Effect::shake(me.shake.get(), me.shake.get(), &**b);
        }

        this.update_bullet_interval(b);
    }

    /// `applyDamage(Bullet b)`
    pub fn apply_damage(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let me = this.part::<ContinuousBulletType>();
        let damage = b.damage();
        if me.timescale_damage.get() {
            if let Some(build) = b.owner().and_then(|o| o.rc_buildingc()) {
                b.set_damage(b.damage() * build.time_scale());
            }
        }

        Damage::collide_line_cap(b, b.team(), b.x(), b.y(), b.rotation(), this.current_length(b), me.large_hit.get(), me.laser_absorb.get(), me.pierce_cap.get());
        b.set_damage(damage);
    }

    /// `currentLength(Bullet b)`
    pub fn current_length(this: &dyn BulletTypeT, _b: &Rc<dyn Bulletc>) -> f32 {
        this.part::<ContinuousBulletType>().length.get()
    }
}
