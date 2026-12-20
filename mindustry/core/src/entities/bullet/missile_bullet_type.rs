// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/MissileBulletType.java

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `MissileBulletType`
#[derive(Clone)]
pub struct MissileBulletType {
    pub basic_bullet_type: BasicBulletType,

}

impl std::ops::Deref for MissileBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(MissileBulletType, basic_bullet_type, MissileBulletType::VT);
crate::impl_bullet_type!(MissileBulletType);

impl MissileBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.MissileBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { ..BasicBulletType::BVT };

    /// The fields and the constructor body of `MissileBulletType(float speed, float damage, String bulletSprite)`.
    pub fn new_part_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> MissileBulletType {
        let this = MissileBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite),
        };
        this.back_color.set(crate::graphics::pal::Pal::missileYellowBack);
        this.front_color.set(crate::graphics::pal::Pal::missileYellow);
        this.homing_power.set(0.08);
        this.shrink_y.set(0.0);
        this.width.set(8.0);
        this.height.set(8.0);
        *this.hit_sound.borrow_mut() = crate::gen_::Sounds::explosion();
        this.trail_chance.set(0.2);
        this.lifetime.set(52.0);
        this
    }

    /// `MissileBulletType(float speed, float damage, String bulletSprite)`
    pub fn new_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> &'static MissileBulletType {
        let b = leak(Self::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `MissileBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> MissileBulletType {
        Self::new_part_speed_damage_bullet_sprite(speed, damage, "missile")
    }

    /// `MissileBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static MissileBulletType {
        Self::new_speed_damage_bullet_sprite(speed, damage, "missile")
    }

    /// The fields and the constructor body of `MissileBulletType()`.
    pub fn new_part() -> MissileBulletType {
        Self::new_part_speed_damage_bullet_sprite(1.0, 1.0, "missile")
    }

    /// `MissileBulletType()`
    pub fn new() -> &'static MissileBulletType {
        Self::new_speed_damage_bullet_sprite(1.0, 1.0, "missile")
    }
}
