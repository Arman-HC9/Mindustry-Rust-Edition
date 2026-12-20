// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/ContinuousLaserBulletType.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::mathf::Mathf;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::bullet::continuous_bullet_type::ContinuousBulletType;

/// `ContinuousLaserBulletType`
#[derive(Clone)]
pub struct ContinuousLaserBulletType {
    pub continuous_bullet_type: ContinuousBulletType,
    pub colors: RefCell<Vec<Color>>,
    pub fade_time: Cell<f32>,
    pub light_stroke: Cell<f32>,
    pub divisions: Cell<i32>,
    pub stroke_from: Cell<f32>,
    pub stroke_to: Cell<f32>,
    pub pointy_scaling: Cell<f32>,
    pub back_length: Cell<f32>,
    pub front_length: Cell<f32>,
    pub width: Cell<f32>,
    pub osc_scl: Cell<f32>,
    pub osc_mag: Cell<f32>,
}

impl std::ops::Deref for ContinuousLaserBulletType {
    type Target = ContinuousBulletType;

    fn deref(&self) -> &ContinuousBulletType {
        &self.continuous_bullet_type
    }
}

crate::impl_content!(ContinuousLaserBulletType, continuous_bullet_type, ContinuousLaserBulletType::VT);
crate::impl_bullet_type!(ContinuousLaserBulletType);

impl ContinuousLaserBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.ContinuousLaserBulletType", ..ContinuousBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { current_length: Self::current_length, draw: Self::draw_impl, draw_light: |_, _| {}, ..ContinuousBulletType::BVT };

    /// The fields and the constructor body of `ContinuousLaserBulletType(float damage)`.
    pub fn new_part_damage(damage: f32) -> ContinuousLaserBulletType {
        let this = ContinuousLaserBulletType {
            continuous_bullet_type: ContinuousBulletType::new_part(),
            colors: RefCell::new(vec![Color::value_of("ec745855"), Color::value_of("ec7458aa"), Color::value_of("ff9c5a"), Color::white]),
            fade_time: Cell::new(16.0),
            light_stroke: Cell::new(40.0),
            divisions: Cell::new(13),
            stroke_from: Cell::new(2.0),
            stroke_to: Cell::new(0.5),
            pointy_scaling: Cell::new(0.75),
            back_length: Cell::new(7.0),
            front_length: Cell::new(35.0),
            width: Cell::new(9.0),
            osc_scl: Cell::new(0.8),
            osc_mag: Cell::new(1.5),
        };
        this.shake.set(1.0);
        this.large_hit.set(true);
        this.hit_effect.set(crate::content::fx::Fx::hit_beam().this());
        this.hit_size.set(4.0);
        this.draw_size.set(420.0);
        this.lifetime.set(16.0);
        this.hit_color.set(this.colors.borrow()[2]);
        this.incend_amount.set(1);
        this.incend_spread.set(5.0);
        this.incend_chance.set(0.4);
        this.light_color.set(Color::orange);
        this.light_opacity.set(0.7);
        this.damage.set(damage);
        this
    }

    /// `ContinuousLaserBulletType(float damage)`
    pub fn new_damage(damage: f32) -> &'static ContinuousLaserBulletType {
        let b = leak(Self::new_part_damage(damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `ContinuousLaserBulletType()`.
    pub fn new_part() -> ContinuousLaserBulletType {
        let this = ContinuousLaserBulletType {
            continuous_bullet_type: ContinuousBulletType::new_part(),
            colors: RefCell::new(vec![Color::value_of("ec745855"), Color::value_of("ec7458aa"), Color::value_of("ff9c5a"), Color::white]),
            fade_time: Cell::new(16.0),
            light_stroke: Cell::new(40.0),
            divisions: Cell::new(13),
            stroke_from: Cell::new(2.0),
            stroke_to: Cell::new(0.5),
            pointy_scaling: Cell::new(0.75),
            back_length: Cell::new(7.0),
            front_length: Cell::new(35.0),
            width: Cell::new(9.0),
            osc_scl: Cell::new(0.8),
            osc_mag: Cell::new(1.5),
        };
        this.shake.set(1.0);
        this.large_hit.set(true);
        this.hit_effect.set(crate::content::fx::Fx::hit_beam().this());
        this.hit_size.set(4.0);
        this.draw_size.set(420.0);
        this.lifetime.set(16.0);
        this.hit_color.set(this.colors.borrow()[2]);
        this.incend_amount.set(1);
        this.incend_spread.set(5.0);
        this.incend_chance.set(0.4);
        this.light_color.set(Color::orange);
        this.light_opacity.set(0.7);
        this
    }

    /// `ContinuousLaserBulletType()`
    pub fn new() -> &'static ContinuousLaserBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl ContinuousLaserBulletType {
    /// `currentLength(Bullet b)`
    pub fn current_length(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) -> f32 {
        let me = this.part::<ContinuousLaserBulletType>();
        let fade = me.fade_time.get();
        let fout = Mathf::clamp(if b.time() > b.lifetime() - fade { 1.0 - (b.time() - (me.lifetime.get() - fade)) / fade } else { 1.0 }, 0.0, 1.0);
        me.length.get() * fout
    }
}

impl ContinuousLaserBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        use crate::graphics::drawf::Drawf;
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        use arc_core::math::mathf::Mathf;
        use arc_core::util::time::Time;
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<ContinuousLaserBulletType>().expect("ContinuousLaserBulletType");
        let rc = Entityc::rc_bulletc(b).expect("rc_bulletc");
        let (bx, by, rot) = (b.x(), b.y(), b.rotation());
        let (time, lifetime, fade) = (b.time(), b.lifetime(), me.fade_time.get());
        let fout = Mathf::clamp01(if time > lifetime - fade { 1.0 - (time - (me.lifetime.get() - fade)) / fade } else { 1.0 });
        let real_length = crate::entities::damage::Damage::find_length(&rc, me.length.get() * fout, me.laser_absorb.get(), me.pierce_cap.get());
        let t = Time::get().time;

        let colors = me.colors.borrow();
        for (i, col) in colors.iter().enumerate() {
            let mut c = *col;
            c.mul_f(1.0 + Mathf::absin(t, 1.0, 0.1));
            Draw::color_c(&c);

            let color_fin = i as f32 / (colors.len() as f32 - 1.0);
            let base_stroke = Mathf::lerp(me.stroke_from.get(), me.stroke_to.get(), color_fin);
            let stroke = (me.width.get() + Mathf::absin(t, me.osc_scl.get(), me.osc_mag.get())) * fout * base_stroke;
            let ellipse_len_scl = Mathf::lerp(1.0 - i as f32 / colors.len() as f32, 1.0, me.pointy_scaling.get());

            Lines::stroke(stroke);
            Lines::line_angle_cap(bx, by, rot, (real_length - me.front_length.get()).max(0.0), false);

            // back ellipse
            Drawf::flame_front(bx, by, me.divisions.get(), rot + 180.0, me.back_length.get(), stroke / 2.0);

            // front ellipse
            let mut v1 = arc_core::math::geom::vec2::Vec2::default();
            v1.trns_exact(rot, (real_length - me.front_length.get()).max(0.0));
            Drawf::flame_front(bx + v1.x, by + v1.y, me.divisions.get(), rot, me.front_length.get() * ellipse_len_scl, stroke / 2.0);
        }

        let mut v1 = arc_core::math::geom::vec2::Vec2::default();
        v1.trns(rot, real_length * 1.1);

        Drawf::light_line_stroke(bx, by, bx + v1.x, by + v1.y, me.light_stroke.get(), &me.light_color.get(), me.light_opacity.get());
        Draw::reset();
    }
}
