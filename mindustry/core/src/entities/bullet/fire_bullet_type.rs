// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/FireBulletType.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use crate::gen_::Bulletc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use crate::entities::fires::Fires;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `FireBulletType`
#[derive(Clone)]
pub struct FireBulletType {
    pub bullet_type: BulletType,
    pub color_from: Cell<Color>,
    pub color_mid: Cell<Color>,
    pub color_to: Cell<Color>,
    pub radius: Cell<f32>,
    pub vel_min: Cell<f32>,
    pub vel_max: Cell<f32>,
    pub fire_trail_chance: Cell<f32>,
    pub trail_effect2: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub fire_effect_chance: Cell<f32>,
    pub fire_effect_chance2: Cell<f32>,
}

impl std::ops::Deref for FireBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(FireBulletType, bullet_type, FireBulletType::VT);
crate::impl_bullet_type!(FireBulletType);

impl FireBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.FireBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { init_bullet: Self::init_bullet, update: Self::update, draw: Self::draw_impl, ..BulletType::BVT };

    /// The fields and the constructor body of `FireBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> FireBulletType {
        let this = FireBulletType {
            bullet_type: BulletType::new_part_speed_damage(speed, damage),
            color_from: Cell::new(crate::graphics::pal::Pal::lightFlame),
            color_mid: Cell::new(crate::graphics::pal::Pal::darkFlame),
            color_to: Cell::new(Color::gray),
            radius: Cell::new(3.0),
            vel_min: Cell::new(0.6),
            vel_max: Cell::new(2.6),
            fire_trail_chance: Cell::new(0.04),
            trail_effect2: Cell::new(crate::content::fx::Fx::ballfire().this()),
            fire_effect_chance: Cell::new(0.1),
            fire_effect_chance2: Cell::new(0.1),
        };
        this.pierce.set(true);
        this.collides_tiles.set(false);
        this.collides.set(false);
        this.drag.set(0.03);
        this.hit_effect.set(crate::content::fx::Fx::none().this());
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.trail_effect.set(crate::content::fx::Fx::fireballsmoke().this());
        this
    }

    /// `FireBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static FireBulletType {
        let b = leak(Self::new_part_speed_damage(speed, damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `FireBulletType()`.
    pub fn new_part() -> FireBulletType {
        let this = FireBulletType {
            bullet_type: BulletType::new_part(),
            color_from: Cell::new(crate::graphics::pal::Pal::lightFlame),
            color_mid: Cell::new(crate::graphics::pal::Pal::darkFlame),
            color_to: Cell::new(Color::gray),
            radius: Cell::new(3.0),
            vel_min: Cell::new(0.6),
            vel_max: Cell::new(2.6),
            fire_trail_chance: Cell::new(0.04),
            trail_effect2: Cell::new(crate::content::fx::Fx::ballfire().this()),
            fire_effect_chance: Cell::new(0.1),
            fire_effect_chance2: Cell::new(0.1),
        };
        this.pierce.set(true);
        this.collides_tiles.set(false);
        this.collides.set(false);
        this.drag.set(0.03);
        this.hit_effect.set(crate::content::fx::Fx::none().this());
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.trail_effect.set(crate::content::fx::Fx::fireballsmoke().this());
        this
    }

    /// `FireBulletType()`
    pub fn new() -> &'static FireBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl FireBulletType {
    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        let me = this.part::<FireBulletType>();
        b.vel().set_length(Mathf::random_range(me.vel_min.get(), me.vel_max.get()));
    }

    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::update_base(this, b);
        let me = this.part::<FireBulletType>();
        if Mathf::chance_delta(me.fire_trail_chance.get() as f64) {
            Fires::create(b.tile_on().as_ref());
        }

        if Mathf::chance_delta(me.fire_effect_chance.get() as f64) {
            me.trail_effect.get().at(b.x(), b.y());
        }

        if Mathf::chance_delta(me.fire_effect_chance2.get() as f64) {
            me.trail_effect2.get().at(b.x(), b.y());
        }
    }
}

impl FireBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<FireBulletType>().expect("ClassCastException: FireBulletType");
        Draw::color_3(&me.color_from.get(), &me.color_mid.get(), &me.color_to.get(), b.fin());
        Fill::circle(b.x(), b.y(), me.radius.get() * b.fout());
        Draw::reset();
    }
}
