// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/PointLaserBulletType.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use crate::gen_::Bulletc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::entities::damage::Damage;
use crate::entities::effect_class::Effect;
use crate::graphics::trail::Trail;
use crate::vars::Vars;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `PointLaserBulletType`
#[derive(Clone)]
pub struct PointLaserBulletType {
    pub bullet_type: BulletType,
    pub sprite: RefCell<String>,
    pub laser: RefCell<TextureRegion>,
    pub laser_end: RefCell<TextureRegion>,
    pub color: Cell<Color>,
    pub beam_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub beam_effect_interval: Cell<f32>,
    pub beam_effect_size: Cell<f32>,
    pub osc_scl: Cell<f32>,
    pub osc_mag: Cell<f32>,
    pub damage_interval: Cell<f32>,
    pub shake: Cell<f32>,
}

impl std::ops::Deref for PointLaserBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(PointLaserBulletType, bullet_type, PointLaserBulletType::VT);
crate::impl_bullet_type!(PointLaserBulletType);

impl PointLaserBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.PointLaserBulletType", load: Self::load_impl, ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { continuous_damage: Self::continuous_damage, estimate_dps: Self::estimate_dps, update: Self::update, update_trail_effects: Self::update_trail_effects, update_trail: Self::update_trail, update_bullet_interval: Self::update_bullet_interval, draw: Self::draw_impl, ..BulletType::BVT };

    /// The fields and the constructor body of `PointLaserBulletType()`.
    pub fn new_part() -> PointLaserBulletType {
        let this = PointLaserBulletType {
            bullet_type: BulletType::new_part(),
            sprite: RefCell::new(String::from("point-laser")),
            laser: RefCell::new(Default::default()),
            laser_end: RefCell::new(Default::default()),
            color: Cell::new(Color::white),
            beam_effect: Cell::new(crate::content::fx::Fx::color_trail().this()),
            beam_effect_interval: Cell::new(3.0),
            beam_effect_size: Cell::new(3.5),
            osc_scl: Cell::new(2.0),
            osc_mag: Cell::new(0.3),
            damage_interval: Cell::new(5.0),
            shake: Cell::new(0.0),
        };
        this.remove_after_pierce.set(false);
        this.speed.set(0.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.lifetime.set(20.0);
        this.impact.set(true);
        this.keep_velocity.set(false);
        this.collides.set(false);
        this.pierce.set(true);
        this.hittable.set(false);
        this.absorbable.set(false);
        this.optimal_life_fract.set(0.5);
        this.shoot_effect.set(crate::content::fx::Fx::none().this());
        this.smoke_effect.set(crate::content::fx::Fx::none().this());
        this.draw_size.set(1000.0);
        this
    }

    /// `PointLaserBulletType()`
    pub fn new() -> &'static PointLaserBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl PointLaserBulletType {
    /// `continuousDamage()`
    pub fn continuous_damage(this: &dyn BulletTypeT) -> f32 {
        this.damage.get() / this.part::<PointLaserBulletType>().damage_interval.get() * 60.0
    }

    /// `estimateDPS()`
    pub fn estimate_dps(this: &dyn BulletTypeT) -> f32 {
        this.damage.get() * 100.0 / this.part::<PointLaserBulletType>().damage_interval.get() * 3.0
    }

    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let me = this.part::<PointLaserBulletType>();
        this.update_trail(b);
        this.update_trail_effects(b);
        this.update_bullet_interval(b);

        if b.timer_index(0, me.damage_interval.get()) {
            Damage::collide_point(b, b.team(), me.hit_effect.get(), b.aim_x(), b.aim_y());
        }

        if b.timer_index(1, me.beam_effect_interval.get()) {
            me.beam_effect.get().at_rot_color(b.aim_x(), b.aim_y(), me.beam_effect_size.get() * arc_core::math::scaled::Scaled::fslope(&**b), me.hit_color.get());
        }

        if me.shake.get() > 0.0 {
            Effect::shake(me.shake.get(), me.shake.get(), &**b);
        }
    }

    /// `updateTrailEffects(Bullet b)`
    pub fn update_trail_effects(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let fslope = arc_core::math::scaled::Scaled::fslope(&**b);
        let angle = |this: &dyn BulletTypeT| if this.trail_rotation.get() { Angles::angle(b.x(), b.y(), b.aim_x(), b.aim_y()) } else { this.trail_param.get() * fslope };
        if this.trail_chance.get() > 0.0 && Mathf::chance_delta(this.trail_chance.get() as f64) {
            this.trail_effect.get().at_rot_color(b.aim_x(), b.aim_y(), angle(this), this.trail_color.get());
        }

        if this.trail_interval.get() > 0.0 && b.timer_index(0, this.trail_interval.get()) {
            this.trail_effect.get().at_rot_color(b.aim_x(), b.aim_y(), angle(this), this.trail_color.get());
        }
    }

    /// `updateTrail(Bullet b)`
    pub fn update_trail(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if !Vars::headless() && this.trail_length.get() > 0 {
            if b.trail().is_none() {
                b.set_trail(Some(Rc::new(std::cell::RefCell::new(Trail::new(this.trail_length.get())))));
            }
            let trail = b.trail().unwrap();
            let mut trail = trail.borrow_mut();
            trail.length = this.trail_length.get();
            let sin = if this.trail_sin_mag.get() > 0.0 { Mathf::absin(Time::get().time, this.trail_sin_scl.get(), this.trail_sin_mag.get()) } else { 0.0 };
            trail.update_width(b.aim_x(), b.aim_y(), arc_core::math::scaled::Scaled::fslope(&**b) * (1.0 - sin));
        }
    }

    /// `updateBulletInterval(Bullet b)`
    pub fn update_bullet_interval(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        if let Some(interval) = this.interval_bullet.get() {
            if b.time() >= this.interval_delay.get() && b.timer_index(2, this.bullet_interval.get()) {
                let ang = b.rotation();
                let n = this.interval_bullets.get();
                for i in 0..n {
                    interval.create_parent(
                        b,
                        b.aim_x(),
                        b.aim_y(),
                        ang + Mathf::range(this.interval_random_spread.get()) + this.interval_angle.get() + ((i as f32 - (n as f32 - 1.0) / 2.0) * this.interval_spread.get()),
                    );
                }
            }
        }
    }
}

impl PointLaserBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<PointLaserBulletType>().expect("ClassCastException: PointLaserBulletType");
        BulletType::draw_base(this, b);

        Draw::color_c(&me.color.get());
        Drawf::laser_edge_scale(&me.laser.borrow(), &me.laser_end.borrow(), b.x(), b.y(), b.aim_x(), b.aim_y(), b.fslope() * (1.0 - me.osc_mag.get() + Mathf::absin(Time::get().time, me.osc_scl.get(), me.osc_mag.get())));

        Draw::reset();
    }

    /// `load()`
    pub fn load_impl(c: &dyn crate::ctype::content::ContentT) {
        (BulletType::VT.load)(c);
        let me = c.find_class::<PointLaserBulletType>().expect("ClassCastException: PointLaserBulletType");
        let atlas = Core::atlas();
        *me.laser.borrow_mut() = atlas.find(&me.sprite.borrow());
        *me.laser_end.borrow_mut() = atlas.find(&format!("{}-end", me.sprite.borrow()));
    }
}
