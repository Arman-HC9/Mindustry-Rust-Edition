// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/LaserBulletType.java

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

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::util::time::Time;
use crate::entities::damage::Damage;
use crate::entities::lightning::Lightning;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `LaserBulletType`
#[derive(Clone)]
pub struct LaserBulletType {
    pub bullet_type: BulletType,
    pub colors: RefCell<Vec<Color>>,
    pub laser_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub length: Cell<f32>,
    pub width: Cell<f32>,
    pub length_falloff: Cell<f32>,
    pub side_length: Cell<f32>,
    pub side_width: Cell<f32>,
    pub side_angle: Cell<f32>,
    pub lightning_spacing: Cell<f32>,
    pub lightning_delay: Cell<f32>,
    pub lightning_angle_rand: Cell<f32>,
    pub large_hit: Cell<bool>,
}

impl std::ops::Deref for LaserBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(LaserBulletType, bullet_type, LaserBulletType::VT);
crate::impl_bullet_type!(LaserBulletType);

impl LaserBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.LaserBulletType", init: Self::init_content, ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { calculate_range: Self::calculate_range, estimate_dps: Self::estimate_dps, init_bullet: Self::init_bullet, draw: Self::draw_impl, draw_light: |_, _| {}, ..BulletType::BVT };

    /// The fields and the constructor body of `LaserBulletType(float damage)`.
    pub fn new_part_damage(damage: f32) -> LaserBulletType {
        let this = LaserBulletType {
            bullet_type: BulletType::new_part(),
            colors: RefCell::new(vec![{ let mut c = crate::graphics::pal::Pal::lancerLaser; c.mul_rgba(1.0, 1.0, 1.0, 0.4); c }, crate::graphics::pal::Pal::lancerLaser, Color::white]),
            laser_effect: Cell::new(crate::content::fx::Fx::lancer_laser_shoot_smoke().this()),
            length: Cell::new(160.0),
            width: Cell::new(15.0),
            length_falloff: Cell::new(0.5),
            side_length: Cell::new(29.0),
            side_width: Cell::new(0.7),
            side_angle: Cell::new(90.0),
            lightning_spacing: Cell::new(-1.0),
            lightning_delay: Cell::new(0.1),
            lightning_angle_rand: Cell::new(0.0),
            large_hit: Cell::new(false),
        };
        this.damage.set(damage);
        this.speed.set(0.0);
        this.hit_effect.set(crate::content::fx::Fx::hit_laser_blast().this());
        this.hit_color.set(this.colors.borrow()[2]);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.shoot_effect.set(crate::content::fx::Fx::hit_lancer().this());
        this.smoke_effect.set(crate::content::fx::Fx::none().this());
        this.hit_size.set(4.0);
        this.lifetime.set(16.0);
        this.impact.set(true);
        this.keep_velocity.set(false);
        this.collides.set(false);
        this.pierce.set(true);
        this.hittable.set(false);
        this.absorbable.set(false);
        this.remove_after_pierce.set(false);
        this.delay_frags.set(true);
        this
    }

    /// `LaserBulletType(float damage)`
    pub fn new_damage(damage: f32) -> &'static LaserBulletType {
        let b = leak(Self::new_part_damage(damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `LaserBulletType()`.
    pub fn new_part() -> LaserBulletType {
        Self::new_part_damage(1.0)
    }

    /// `LaserBulletType()`
    pub fn new() -> &'static LaserBulletType {
        Self::new_damage(1.0)
    }
}

impl LaserBulletType {
    /// `init()`
    fn init_content(c: &dyn crate::ctype::content::ContentT) {
        let this = BulletType::of(c).this();
        BulletType::init_type(this);
        this.draw_size.set(java_fmax(this.draw_size.get(), this.part::<LaserBulletType>().length.get() * 2.0));
    }

    /// assume it pierces at least 3 blocks
    /// `estimateDPS()`
    pub fn estimate_dps(this: &dyn BulletTypeT) -> f32 {
        BulletType::estimate_dps_base(this) * 3.0
    }

    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        java_fmax(this.part::<LaserBulletType>().length.get(), this.max_range.get())
    }

    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        let me = this.part::<LaserBulletType>();
        let result_length = Damage::collide_laser(b, me.length.get(), me.large_hit.get(), me.laser_absorb.get(), me.pierce_cap.get());
        let rot = b.rotation();

        me.laser_effect.get().at_rot_data(b.x(), b.y(), rot, Some(Rc::new(result_length * 0.75)));

        if me.lightning_spacing.get() > 0.0 {
            let mut idx = 0;
            let mut i = 0.0;
            while i <= result_length {
                let cx = b.x() + Angles::trnsx(rot, i);
                let cy = b.y() + Angles::trnsy(rot, i);
                let f = idx;
                idx += 1;

                for s in Mathf::signs {
                    let b2 = b.clone();
                    let ty = this.this();
                    Time::run(f as f32 * me.lightning_delay.get(), move || {
                        let me = ty.part::<LaserBulletType>();
                        if b2.is_added() && b2.type_opt().is_some_and(|t| std::ptr::addr_eq(t as *const dyn BulletTypeT, ty as *const dyn BulletTypeT)) {
                            Lightning::create_bullet(
                                &b2,
                                me.lightning_color.get(),
                                if me.lightning_damage.get() < 0.0 { me.damage.get() } else { me.lightning_damage.get() },
                                cx,
                                cy,
                                rot + 90.0 * s as f32 + Mathf::range(me.lightning_angle_rand.get()),
                                me.lightning_length.get() + Mathf::random_int(me.lightning_length_rand.get()),
                            );
                        }
                    });
                }
                i += me.lightning_spacing.get();
            }
        }
    }
}

impl LaserBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        use arc_core::math::geom::vec2::Vec2;
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<LaserBulletType>().expect("ClassCastException: LaserBulletType");
        let real_length = b.fdata();

        let f = Mathf::curve_range(b.fin(), 0.0, 0.2);
        let base_len = real_length * f;
        let mut cwidth = me.width.get();
        let mut compound = 1.0;

        Lines::line_angle(b.x(), b.y(), b.rotation(), base_len);
        for color in me.colors.borrow().iter() {
            Draw::color_c(color);
            cwidth *= me.length_falloff.get();
            Lines::stroke(cwidth * b.fout());
            Lines::line_angle_cap(b.x(), b.y(), b.rotation(), base_len, false);
            let mut v1 = Vec2::default();
            v1.trns(b.rotation(), base_len);
            Drawf::tri(b.x() + v1.x, b.y() + v1.y, Lines::get_stroke(), cwidth * 2.0 + me.width.get() / 2.0, b.rotation());

            Fill::circle(b.x(), b.y(), 1.0 * cwidth * b.fout());
            for i in [-1, 1] {
                Drawf::tri(b.x(), b.y(), me.side_width.get() * b.fout() * cwidth, me.side_length.get() * compound, b.rotation() + me.side_angle.get() * i as f32);
            }

            compound *= me.length_falloff.get();
        }
        Draw::reset();

        let mut v1 = Vec2::default();
        v1.trns(b.rotation(), base_len * 1.1);
        Drawf::light_line_stroke(b.x(), b.y(), b.x() + v1.x, b.y() + v1.y, me.width.get() * 1.4 * b.fout(), &me.colors.borrow()[0], 0.6);
    }
}
