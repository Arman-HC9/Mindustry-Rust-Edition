// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/InterceptorBulletType.java

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::geom::vec2::Vec2;
use crate::entities::entity_collisions::EntityCollisions;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `InterceptorBulletType`
#[derive(Clone)]
pub struct InterceptorBulletType {
    pub basic_bullet_type: BasicBulletType,

}

impl std::ops::Deref for InterceptorBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(InterceptorBulletType, basic_bullet_type, InterceptorBulletType::VT);
crate::impl_bullet_type!(InterceptorBulletType);

impl InterceptorBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.InterceptorBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { update: Self::update, ..BasicBulletType::BVT };

    /// The fields and the constructor body of `InterceptorBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> InterceptorBulletType {
        InterceptorBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage(speed, damage),
        }
    }

    /// `InterceptorBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static InterceptorBulletType {
        let b = leak(Self::new_part_speed_damage(speed, damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `InterceptorBulletType()`.
    pub fn new_part() -> InterceptorBulletType {
        InterceptorBulletType {
            basic_bullet_type: BasicBulletType::new_part(),
        }
    }

    /// `InterceptorBulletType()`
    pub fn new() -> &'static InterceptorBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `InterceptorBulletType(float speed, float damage, String bulletSprite)`.
    pub fn new_part_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> InterceptorBulletType {
        InterceptorBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite),
        }
    }

    /// `InterceptorBulletType(float speed, float damage, String bulletSprite)`
    pub fn new_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> &'static InterceptorBulletType {
        let b = leak(Self::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite));
        BulletType::init(b);
        b
    }
}

impl InterceptorBulletType {
    /// `update(Bullet b)`: `data` holds the target as an `Rc<dyn Bulletc>` (`b.data instanceof Bullet other`).
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::update_base(this, b);
        let Some(data) = b.data() else { return };
        let Some(other) = data.downcast_ref::<Rc<dyn Bulletc>>().cloned() else { return };

        if other.is_added() {
            // check for an overlap between the two bullet trajectories; it is the responsibility of the creator to make sure the bullet is a valid target
            let mut v1 = Vec2::default();
            if EntityCollisions::collide(
                b.x(),
                b.y(),
                b.hit_size_field(),
                b.hit_size_field(),
                b.delta_x(),
                b.delta_y(),
                other.x(),
                other.y(),
                other.hit_size_field(),
                other.hit_size_field(),
                other.delta_x(),
                other.delta_y(),
                &mut v1,
            ) {
                b.set(v1.x, v1.y);
                this.hit_xy(b, b.x(), b.y());
                b.remove();
                if other.damage() > this.damage.get() {
                    other.set_damage(other.damage() - b.damage());
                } else {
                    other.remove();
                }
            }
        } else {
            b.set_data(None);
        }
    }
}
