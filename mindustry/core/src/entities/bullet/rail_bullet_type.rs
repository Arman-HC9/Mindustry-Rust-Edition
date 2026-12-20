// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/RailBulletType.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use crate::content::fx::Fx;
use crate::entities::damage::Damage;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `RailBulletType`
#[derive(Clone)]
pub struct RailBulletType {
    pub bullet_type: BulletType,
    pub pierce_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub point_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub line_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub end_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub length: Cell<f32>,
    pub point_effect_space: Cell<f32>,
}

impl std::ops::Deref for RailBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(RailBulletType, bullet_type, RailBulletType::VT);
crate::impl_bullet_type!(RailBulletType);

impl RailBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.RailBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { calculate_range: Self::calculate_range, handle_pierce: Self::handle_pierce, init_bullet: Self::init_bullet, test_collision: Self::test_collision, hit_tile: Self::hit_tile, ..BulletType::BVT };

    /// The fields and the constructor body of `RailBulletType()`.
    pub fn new_part() -> RailBulletType {
        let this = RailBulletType {
            bullet_type: BulletType::new_part(),
            pierce_effect: Cell::new(crate::content::fx::Fx::hit_bullet_small().this()),
            point_effect: Cell::new(crate::content::fx::Fx::none().this()),
            line_effect: Cell::new(crate::content::fx::Fx::none().this()),
            end_effect: Cell::new(crate::content::fx::Fx::none().this()),
            length: Cell::new(100.0),
            point_effect_space: Cell::new(20.0),
        };
        this.speed.set(0.0);
        this.pierce_building.set(true);
        this.pierce.set(true);
        this.reflectable.set(false);
        this.hit_effect.set(crate::content::fx::Fx::none().this());
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.collides.set(false);
        this.keep_velocity.set(false);
        this.lifetime.set(1.0);
        this.delay_frags.set(true);
        this
    }

    /// `RailBulletType()`
    pub fn new() -> &'static RailBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl RailBulletType {
    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        this.part::<RailBulletType>().length.get()
    }

    /// `handlePierce(Bullet b, float initialHealth, float x, float y)`
    pub fn handle_pierce(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, initial_health: f32, x: f32, y: f32) {
        let me = this.part::<RailBulletType>();
        let sub = java_fmax(initial_health * me.pierce_damage_factor.get(), 0.0);

        // units pass their center as the hit position; project it onto the rail line so effects/stop distance line up with the beam
        let dist = java_fmax(Angles::trnsx_xy(-b.rotation(), x - b.x(), y - b.y()), 0.0);
        let x = b.x() + Angles::trnsx(b.rotation(), dist);
        let y = b.y() + Angles::trnsy(b.rotation(), dist);

        if b.damage() <= 0.0 {
            b.set_fdata(java_fmin(b.fdata(), Mathf::dst(b.x(), b.y(), x, y)));
            return;
        }

        if b.damage() > 0.0 {
            me.pierce_effect.get().at_rot(x, y, b.rotation());
        }

        // subtract health from each consecutive pierce
        b.set_damage(b.damage() - java_fmin(b.damage(), sub));

        // bullet was stopped, decrease furthest distance
        if b.damage() <= 0.0 {
            b.set_fdata(java_fmin(b.fdata(), Mathf::dst(b.x(), b.y(), x, y)));
        }
    }

    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        let me = this.part::<RailBulletType>();
        b.set_fdata(me.length.get());
        Damage::collide_line_cap(b, b.team(), b.x(), b.y(), b.rotation(), me.length.get(), false, false, me.pierce_cap.get());
        let result_len = b.fdata();

        let mut nor = Vec2::default();
        nor.trns(b.rotation(), 1.0).nor();

        let none = Fx::none().this();
        let same = |e: &'static dyn crate::entities::effect_class::EffectT| std::ptr::addr_eq(e as *const dyn crate::entities::effect_class::EffectT, none as *const dyn crate::entities::effect_class::EffectT);
        if !same(me.point_effect.get()) {
            let mut i = 0.0;
            while i <= result_len {
                me.point_effect.get().at_rot_color(b.x() + nor.x * i, b.y() + nor.y * i, b.rotation(), me.trail_color.get());
                i += me.point_effect_space.get();
            }
        }

        let any = b.collided().size > 0;
        if !any && !same(me.end_effect.get()) {
            me.end_effect.get().at_rot_color(b.x() + nor.x * result_len, b.y() + nor.y * result_len, b.rotation(), me.hit_color.get());
        }

        if !same(me.line_effect.get()) {
            let mut end = Vec2::new(b.x(), b.y());
            end.mul_add(&nor, result_len);
            me.line_effect.get().at_full(b.x(), b.y(), b.rotation(), me.hit_color.get(), Some(Rc::new(end)));
        }
    }

    /// `testCollision(Bullet bullet, Building tile)`
    pub fn test_collision(_this: &dyn BulletTypeT, bullet: &Rc<dyn Bulletc>, tile: &Rc<dyn Buildingc>) -> bool {
        !std::ptr::eq(bullet.team(), tile.team())
    }

    /// `hitTile(Bullet b, Building build, float x, float y, float initialHealth, boolean direct)`
    pub fn hit_tile(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, _build: &Rc<dyn Buildingc>, x: f32, y: f32, initial_health: f32, _direct: bool) {
        this.handle_pierce(b, initial_health, x, y);
    }
}
