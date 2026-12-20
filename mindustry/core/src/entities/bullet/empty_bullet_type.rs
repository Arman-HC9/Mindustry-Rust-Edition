// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/EmptyBulletType.java

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};

/// `EmptyBulletType`
#[derive(Clone)]
pub struct EmptyBulletType {
    pub bullet_type: BulletType,

}

impl std::ops::Deref for EmptyBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(EmptyBulletType, bullet_type, EmptyBulletType::VT);
crate::impl_bullet_type!(EmptyBulletType);

impl EmptyBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.EmptyBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { ..BulletType::BVT };

    /// The fields and the constructor body of `EmptyBulletType()`.
    pub fn new_part() -> EmptyBulletType {
        let this = EmptyBulletType {
            bullet_type: BulletType::new_part(),
        };
        this.hittable.set(false);
        this.collides_ground.set(false);
        this.collides_air.set(false);
        this.collides_tiles.set(false);
        this.speed.set(0.0);
        this.keep_velocity.set(false);
        this
    }

    /// `EmptyBulletType()`
    pub fn new() -> &'static EmptyBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}
