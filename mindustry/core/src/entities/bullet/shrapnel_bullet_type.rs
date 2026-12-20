// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/ShrapnelBulletType.java

#[allow(unused_imports)]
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

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::mathf::java_fmax;
use crate::entities::damage::Damage;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `ShrapnelBulletType`
#[derive(Clone)]
pub struct ShrapnelBulletType {
    pub bullet_type: BulletType,
    pub length: Cell<f32>,
    pub width: Cell<f32>,
    pub from_color: Cell<Color>,
    pub to_color: Cell<Color>,
    pub hit_large: Cell<bool>,
    pub serrations: Cell<i32>,
    pub serration_len_scl: Cell<f32>,
    pub serration_width: Cell<f32>,
    pub serration_spacing: Cell<f32>,
    pub serration_space_offset: Cell<f32>,
    pub serration_fade_offset: Cell<f32>,
}

impl std::ops::Deref for ShrapnelBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(ShrapnelBulletType, bullet_type, ShrapnelBulletType::VT);
crate::impl_bullet_type!(ShrapnelBulletType);

impl ShrapnelBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.ShrapnelBulletType", init: Self::init_content, ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { calculate_range: Self::calculate_range, init_bullet: Self::init_bullet, draw: Self::draw_impl, ..BulletType::BVT };

    /// The fields and the constructor body of `ShrapnelBulletType()`.
    pub fn new_part() -> ShrapnelBulletType {
        let this = ShrapnelBulletType {
            bullet_type: BulletType::new_part(),
            length: Cell::new(100.0),
            width: Cell::new(20.0),
            from_color: Cell::new(Color::white),
            to_color: Cell::new(crate::graphics::pal::Pal::lancerLaser),
            hit_large: Cell::new(false),
            serrations: Cell::new(7),
            serration_len_scl: Cell::new(10.0),
            serration_width: Cell::new(4.0),
            serration_spacing: Cell::new(8.0),
            serration_space_offset: Cell::new(80.0),
            serration_fade_offset: Cell::new(0.5),
        };
        this.speed.set(0.0);
        this.hit_effect.set(crate::content::fx::Fx::hit_lancer().this());
        this.shoot_effect.set(crate::content::fx::Fx::lightning_shoot().this());
        this.smoke_effect.set(crate::content::fx::Fx::lightning_shoot().this());
        this.lifetime.set(10.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.keep_velocity.set(false);
        this.collides.set(false);
        this.pierce.set(true);
        this.hittable.set(false);
        this.absorbable.set(false);
        this.light_opacity.set(0.6);
        this
    }

    /// `ShrapnelBulletType()`
    pub fn new() -> &'static ShrapnelBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl ShrapnelBulletType {
    /// `init()`
    fn init_content(c: &dyn crate::ctype::content::ContentT) {
        let this = BulletType::of(c).this();
        BulletType::init_type(this);
        this.draw_size.set(java_fmax(this.draw_size.get(), this.part::<ShrapnelBulletType>().length.get() * 2.0));
    }

    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        java_fmax(this.part::<ShrapnelBulletType>().length.get(), this.max_range.get())
    }

    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        let me = this.part::<ShrapnelBulletType>();
        Damage::collide_laser(b, me.length.get(), me.hit_large.get(), me.laser_absorb.get(), me.pierce_cap.get());
    }
}

impl ShrapnelBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        use arc_core::math::angles::Angles;
        use arc_core::math::geom::vec2::Vec2;
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<ShrapnelBulletType>().expect("ClassCastException: ShrapnelBulletType");
        let real_length = b.fdata();
        let rot = b.rotation();

        Draw::color_lerp(&me.from_color.get(), &me.to_color.get(), b.fin());
        for i in 0..((me.serrations.get() as f32 * real_length / me.length.get()) as i32) {
            let mut v1 = Vec2::default();
            v1.trns(rot, i as f32 * me.serration_spacing.get());
            let sl = Mathf::clamp01(b.fout() - me.serration_fade_offset.get()) * (me.serration_space_offset.get() - i as f32 * me.serration_len_scl.get());
            Drawf::tri(b.x() + v1.x, b.y() + v1.y, me.serration_width.get(), sl, b.rotation() + 90.0);
            Drawf::tri(b.x() + v1.x, b.y() + v1.y, me.serration_width.get(), sl, b.rotation() - 90.0);
        }
        Drawf::tri(b.x(), b.y(), me.width.get() * b.fout(), real_length + 4.0, b.rotation());
        Drawf::tri(b.x(), b.y(), me.width.get() * b.fout(), 10.0, b.rotation() + 180.0);
        Draw::reset();

        Drawf::light_line_stroke(b.x(), b.y(), b.x() + Angles::trnsx(rot, real_length), b.y() + Angles::trnsy(rot, real_length), me.width.get() * 2.5 * b.fout(), &me.to_color.get(), me.bullet_type.light_opacity.get());
    }
}
