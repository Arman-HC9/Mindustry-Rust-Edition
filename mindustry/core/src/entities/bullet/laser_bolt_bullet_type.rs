// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/LaserBoltBulletType.java

#[allow(unused_imports)]
use crate::entities::bullet::bullet_type::BulletTypeT;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use crate::gen_::Bulletc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `LaserBoltBulletType`
#[derive(Clone)]
pub struct LaserBoltBulletType {
    pub basic_bullet_type: BasicBulletType,
    pub width: Cell<f32>,
    pub height: Cell<f32>,
}

impl std::ops::Deref for LaserBoltBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(LaserBoltBulletType, basic_bullet_type, LaserBoltBulletType::VT);
crate::impl_bullet_type!(LaserBoltBulletType);

impl LaserBoltBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.LaserBoltBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { draw: Self::draw_impl, ..BasicBulletType::BVT };

    /// The fields and the constructor body of `LaserBoltBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> LaserBoltBulletType {
        let this = LaserBoltBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage(speed, damage),
            width: Cell::new(2.0),
            height: Cell::new(7.0),
        };
        this.smoke_effect.set(crate::content::fx::Fx::hit_laser().this());
        this.hit_effect.set(crate::content::fx::Fx::hit_laser().this());
        this.despawn_effect.set(crate::content::fx::Fx::hit_laser().this());
        this.hittable.set(false);
        this.reflectable.set(false);
        this.laser_bullet.set(true);
        this.light_color.set(crate::graphics::pal::Pal::heal);
        this.light_opacity.set(0.6);
        this
    }

    /// `LaserBoltBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static LaserBoltBulletType {
        let b = leak(Self::new_part_speed_damage(speed, damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `LaserBoltBulletType()`.
    pub fn new_part() -> LaserBoltBulletType {
        Self::new_part_speed_damage(1.0, 1.0)
    }

    /// `LaserBoltBulletType()`
    pub fn new() -> &'static LaserBoltBulletType {
        Self::new_speed_damage(1.0, 1.0)
    }
}

impl LaserBoltBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<LaserBoltBulletType>().expect("ClassCastException: LaserBoltBulletType");
        BulletType::draw_base(this, b);
        crate::entities::bullet::basic_bullet_type::BasicBulletType::draw_basic(&me.basic_bullet_type, b);
        Draw::color_c(&me.basic_bullet_type.back_color.get());
        Lines::stroke(me.width.get());
        Lines::line_angle_center(b.x(), b.y(), b.rotation(), me.height.get());
        Draw::color_c(&me.basic_bullet_type.front_color.get());
        Lines::line_angle_center(b.x(), b.y(), b.rotation(), me.height.get() / 2.0);
        Draw::reset();
    }
}
