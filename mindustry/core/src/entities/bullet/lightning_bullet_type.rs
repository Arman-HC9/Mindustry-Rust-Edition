// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/LightningBulletType.java

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::mathf::{java_fmax, Mathf};
use crate::entities::lightning::Lightning;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `LightningBulletType`
#[derive(Clone)]
pub struct LightningBulletType {
    pub bullet_type: BulletType,

}

impl std::ops::Deref for LightningBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(LightningBulletType, bullet_type, LightningBulletType::VT);
crate::impl_bullet_type!(LightningBulletType);

impl LightningBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.LightningBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { calculate_range: Self::calculate_range, estimate_dps: Self::estimate_dps, init_bullet: Self::init_bullet, ..BulletType::BVT };

    /// The fields and the constructor body of `LightningBulletType()`.
    pub fn new_part() -> LightningBulletType {
        let this = LightningBulletType {
            bullet_type: BulletType::new_part(),
        };
        this.damage.set(1.0);
        this.speed.set(0.0);
        this.lifetime.set(1.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.hit_effect.set(crate::content::fx::Fx::hit_lancer().this());
        this.keep_velocity.set(false);
        this.hittable.set(false);
        this.status.set(crate::content::status_effects::StatusEffects::shocked_opt());
        this.lightning_length.set(25);
        this.lightning_length_rand.set(0);
        this.lightning_color.set(crate::graphics::pal::Pal::lancerLaser);
        this
    }

    /// `LightningBulletType()`
    pub fn new() -> &'static LightningBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl LightningBulletType {
    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        (this.lightning_length.get() as f32 + this.lightning_length_rand.get() as f32 / 2.0) * 6.0
    }

    /// `estimateDPS()`
    pub fn estimate_dps(this: &dyn BulletTypeT) -> f32 {
        BulletType::estimate_dps_base(this) * java_fmax(this.lightning_length.get() as f32 / 10.0, 1.0)
    }

    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        Lightning::create_bullet(b, this.lightning_color.get(), this.damage.get(), b.x(), b.y(), b.rotation(), this.lightning_length.get() + Mathf::random_int(this.lightning_length_rand.get()));
    }
}
