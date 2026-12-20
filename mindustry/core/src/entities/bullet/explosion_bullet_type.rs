// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/ExplosionBulletType.java

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};

/// `ExplosionBulletType`
#[derive(Clone)]
pub struct ExplosionBulletType {
    pub bullet_type: BulletType,

}

impl std::ops::Deref for ExplosionBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(ExplosionBulletType, bullet_type, ExplosionBulletType::VT);
crate::impl_bullet_type!(ExplosionBulletType);

impl ExplosionBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.ExplosionBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { ..BulletType::BVT };

    /// The fields and the constructor body of `ExplosionBulletType(float splashDamage, float splashDamageRadius)`.
    pub fn new_part_splash_damage_splash_damage_radius(splash_damage: f32, splash_damage_radius: f32) -> ExplosionBulletType {
        let this = ExplosionBulletType {
            bullet_type: BulletType::new_part(),
        };
        this.hittable.set(false);
        this.lifetime.set(1.0);
        this.speed.set(0.0);
        this.range_override.set(20.0);
        this.shoot_effect.set(crate::content::fx::Fx::massive_explosion().this());
        this.instant_disappear.set(true);
        this.scaled_splash_damage.set(true);
        this.kill_shooter.set(true);
        this.collides.set(false);
        this.keep_velocity.set(false);
        this.splash_damage.set(splash_damage);
        this.splash_damage_radius.set(splash_damage_radius);
        this.range_override.set(arc_core::math::mathf::java_fmax(this.range_override.get(), this.splash_damage_radius.get() * 2.0 / 3.0));
        this
    }

    /// `ExplosionBulletType(float splashDamage, float splashDamageRadius)`
    pub fn new_splash_damage_splash_damage_radius(splash_damage: f32, splash_damage_radius: f32) -> &'static ExplosionBulletType {
        let b = leak(Self::new_part_splash_damage_splash_damage_radius(splash_damage, splash_damage_radius));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `ExplosionBulletType()`.
    pub fn new_part() -> ExplosionBulletType {
        let this = ExplosionBulletType {
            bullet_type: BulletType::new_part(),
        };
        this.hittable.set(false);
        this.lifetime.set(1.0);
        this.speed.set(0.0);
        this.range_override.set(20.0);
        this.shoot_effect.set(crate::content::fx::Fx::massive_explosion().this());
        this.instant_disappear.set(true);
        this.scaled_splash_damage.set(true);
        this.kill_shooter.set(true);
        this.collides.set(false);
        this.keep_velocity.set(false);
        this
    }

    /// `ExplosionBulletType()`
    pub fn new() -> &'static ExplosionBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}
