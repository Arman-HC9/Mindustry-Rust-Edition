// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/ArtilleryBulletType.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `ArtilleryBulletType`
#[derive(Clone)]
pub struct ArtilleryBulletType {
    pub basic_bullet_type: BasicBulletType,
    pub trail_mult: Cell<f32>,
    pub trail_size: Cell<f32>,
}

impl std::ops::Deref for ArtilleryBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(ArtilleryBulletType, basic_bullet_type, ArtilleryBulletType::VT);
crate::impl_bullet_type!(ArtilleryBulletType);

impl ArtilleryBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.ArtilleryBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { update: Self::update, ..BasicBulletType::BVT };

    /// The fields and the constructor body of `ArtilleryBulletType(float speed, float damage, String bulletSprite)`.
    pub fn new_part_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> ArtilleryBulletType {
        let this = ArtilleryBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite),
            trail_mult: Cell::new(1.0),
            trail_size: Cell::new(4.0),
        };
        this.collides_tiles.set(false);
        this.collides.set(false);
        this.collides_air.set(false);
        this.scale_life.set(true);
        this.hit_shake.set(1.0);
        *this.hit_sound.borrow_mut() = crate::gen_::Sounds::explosionArtillery();
        this.hit_effect.set(crate::content::fx::Fx::flak_explosion().this());
        this.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        this.trail_effect.set(crate::content::fx::Fx::artillery_trail().this());
        this.shrink_x.set(0.15);
        this.shrink_y.set(0.5);
        this.shrink_interp.set(&arc_core::math::interp::slope);
        this
    }

    /// `ArtilleryBulletType(float speed, float damage, String bulletSprite)`
    pub fn new_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> &'static ArtilleryBulletType {
        let b = leak(Self::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `ArtilleryBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> ArtilleryBulletType {
        Self::new_part_speed_damage_bullet_sprite(speed, damage, "shell")
    }

    /// `ArtilleryBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static ArtilleryBulletType {
        Self::new_speed_damage_bullet_sprite(speed, damage, "shell")
    }

    /// The fields and the constructor body of `ArtilleryBulletType()`.
    pub fn new_part() -> ArtilleryBulletType {
        Self::new_part_speed_damage_bullet_sprite(1.0, 1.0, "shell")
    }

    /// `ArtilleryBulletType()`
    pub fn new() -> &'static ArtilleryBulletType {
        Self::new_speed_damage_bullet_sprite(1.0, 1.0, "shell")
    }
}

impl ArtilleryBulletType {
    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::update_base(this, b);
        let me = this.part::<ArtilleryBulletType>();
        let fslope = arc_core::math::scaled::Scaled::fslope(&**b);

        if b.timer_index(0, (3.0 + fslope * 2.0) * me.trail_mult.get()) {
            me.trail_effect.get().at_rot_color(b.x(), b.y(), if me.trail_rotation.get() { b.rotation() } else { fslope * me.trail_size.get() }, me.back_color.get());
        }
    }
}
