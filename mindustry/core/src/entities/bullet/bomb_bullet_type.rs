// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/BombBulletType.java

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `BombBulletType`
#[derive(Clone)]
pub struct BombBulletType {
    pub basic_bullet_type: BasicBulletType,

}

impl std::ops::Deref for BombBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(BombBulletType, basic_bullet_type, BombBulletType::VT);
crate::impl_bullet_type!(BombBulletType);

impl BombBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.BombBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { ..BasicBulletType::BVT };

    /// The fields and the constructor body of `BombBulletType(float damage, float radius, String sprite)`.
    pub fn new_part_damage_radius_sprite(damage: f32, radius: f32, sprite: &str) -> BombBulletType {
        let this = BombBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage_bullet_sprite(0.7, 0.0, sprite),
        };
        this.splash_damage_radius.set(radius);
        this.splash_damage.set(damage);
        this.collides_tiles.set(false);
        this.collides.set(false);
        this.shrink_y.set(0.7);
        this.lifetime.set(30.0);
        this.drag.set(0.05);
        this.keep_velocity.set(false);
        this.collides_air.set(false);
        *this.hit_sound.borrow_mut() = crate::gen_::Sounds::explosion();
        this
    }

    /// `BombBulletType(float damage, float radius, String sprite)`
    pub fn new_damage_radius_sprite(damage: f32, radius: f32, sprite: &str) -> &'static BombBulletType {
        let b = leak(Self::new_part_damage_radius_sprite(damage, radius, sprite));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `BombBulletType(float damage, float radius)`.
    pub fn new_part_damage_radius(damage: f32, radius: f32) -> BombBulletType {
        Self::new_part_damage_radius_sprite(damage, radius, "shell")
    }

    /// `BombBulletType(float damage, float radius)`
    pub fn new_damage_radius(damage: f32, radius: f32) -> &'static BombBulletType {
        Self::new_damage_radius_sprite(damage, radius, "shell")
    }

    /// The fields and the constructor body of `BombBulletType()`.
    pub fn new_part() -> BombBulletType {
        Self::new_part_damage_radius_sprite(1.0, 1.0, "shell")
    }

    /// `BombBulletType()`
    pub fn new() -> &'static BombBulletType {
        Self::new_damage_radius_sprite(1.0, 1.0, "shell")
    }
}
