// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/FlakBulletType.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::geom::rect::Rect;
use arc_core::util::time::Time;
use crate::entities::units_class::Units;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `FlakBulletType`
#[derive(Clone)]
pub struct FlakBulletType {
    pub basic_bullet_type: BasicBulletType,
    pub explode_range: Cell<f32>,
    pub explode_delay: Cell<f32>,
    pub flak_delay: Cell<f32>,
    pub flak_interval: Cell<f32>,
}

impl std::ops::Deref for FlakBulletType {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(FlakBulletType, basic_bullet_type, FlakBulletType::VT);
crate::impl_bullet_type!(FlakBulletType);

impl FlakBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.FlakBulletType", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { update: Self::update, ..BasicBulletType::BVT };

    /// The fields and the constructor body of `FlakBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> FlakBulletType {
        let this = FlakBulletType {
            basic_bullet_type: BasicBulletType::new_part_speed_damage_bullet_sprite(speed, damage, "shell"),
            explode_range: Cell::new(30.0),
            explode_delay: Cell::new(5.0),
            flak_delay: Cell::new(0.0),
            flak_interval: Cell::new(6.0),
        };
        this.splash_damage.set(15.0);
        this.splash_damage_radius.set(34.0);
        this.hit_effect.set(crate::content::fx::Fx::flak_explosion_big().this());
        this.width.set(8.0);
        this.height.set(10.0);
        this.collides_ground.set(false);
        this
    }

    /// `FlakBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static FlakBulletType {
        let b = leak(Self::new_part_speed_damage(speed, damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `FlakBulletType()`.
    pub fn new_part() -> FlakBulletType {
        Self::new_part_speed_damage(1.0, 1.0)
    }

    /// `FlakBulletType()`
    pub fn new() -> &'static FlakBulletType {
        Self::new_speed_damage(1.0, 1.0)
    }
}

impl FlakBulletType {
    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::update_base(this, b);
        let me = this.part::<FlakBulletType>();
        // don't check for targets if primed to explode
        if b.time() >= me.flak_delay.get() && b.fdata() >= 0.0 && b.timer_index(2, me.flak_interval.get()) {
            let mut rect = Rect::default();
            rect.set_size_xy(me.explode_range.get() * 2.0).set_center(b.x(), b.y());
            let team = b.team();
            let collides_air = me.collides_air.get();
            let collides_ground = me.collides_ground.get();
            let explode_range = me.explode_range.get();
            let explode_delay = me.explode_delay.get();
            Units::nearby_enemies_rect_obj(team, &rect, &mut |unit| {
                // fdata < 0 means it's primed to explode
                if b.fdata() < 0.0 || !unit.check_target(collides_air, collides_ground) || !unit.targetable(team) {
                    return;
                }

                if unit.within_xy(b.x(), b.y(), explode_range + unit.hit_size() / 2.0) {
                    // mark as primed
                    b.set_fdata(-1.0);

                    let b2 = b.clone();
                    Time::run(explode_delay, move || {
                        // explode
                        if b2.fdata() < 0.0 {
                            b2.set_time(b2.lifetime());
                        }
                    });
                }
            });
        }
    }
}
