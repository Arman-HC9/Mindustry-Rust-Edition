// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/ContinuousFlameBulletType.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::bullet::continuous_bullet_type::ContinuousBulletType;

/// `ContinuousFlameBulletType`
#[derive(Clone)]
pub struct ContinuousFlameBulletType {
    pub continuous_bullet_type: ContinuousBulletType,
    /// Lengths, widths, ellipse panning, and offsets, all as fractions of the base width and length. Stored as an
    /// 'interleaved' array of values: LWPO1 LWPO2 LWPO3...
    pub length_width_pans: RefCell<Vec<f32>>,
    pub colors: RefCell<Vec<Color>>,
    pub light_stroke: Cell<f32>,
    pub width: Cell<f32>,
    pub osc_scl: Cell<f32>,
    pub osc_mag: Cell<f32>,
    pub divisions: Cell<i32>,
    pub draw_flare: Cell<bool>,
    pub flare_color: Cell<Color>,
    pub flare_width: Cell<f32>,
    pub flare_inner_scl: Cell<f32>,
    pub flare_length: Cell<f32>,
    pub flare_inner_len_scl: Cell<f32>,
    pub flare_layer: Cell<f32>,
    pub flare_rot_speed: Cell<f32>,
    pub rotate_flare: Cell<bool>,
    pub length_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
}

impl std::ops::Deref for ContinuousFlameBulletType {
    type Target = ContinuousBulletType;

    fn deref(&self) -> &ContinuousBulletType {
        &self.continuous_bullet_type
    }
}

crate::impl_content!(ContinuousFlameBulletType, continuous_bullet_type, ContinuousFlameBulletType::VT);
crate::impl_bullet_type!(ContinuousFlameBulletType);

impl ContinuousFlameBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.ContinuousFlameBulletType", ..ContinuousBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { current_length: Self::current_length, draw: Self::draw_impl, draw_light: |_, _| {}, ..ContinuousBulletType::BVT };

    /// The fields and the constructor body of `ContinuousFlameBulletType(float damage)`.
    pub fn new_part_damage(damage: f32) -> ContinuousFlameBulletType {
        let this = ContinuousFlameBulletType {
            continuous_bullet_type: ContinuousBulletType::new_part(),
            length_width_pans: RefCell::new(vec![1.12, 1.3, 0.32, 1.0, 1.0, 0.3, 0.8, 0.9, 0.2, 0.5, 0.8, 0.15, 0.25, 0.7, 0.1]),
            colors: RefCell::new(vec![
                { let mut c = Color::value_of("eb7abe"); c.set_a(0.55); c },
                { let mut c = Color::value_of("e189f5"); c.set_a(0.7); c },
                { let mut c = Color::value_of("907ef7"); c.set_a(0.8); c },
                Color::value_of("91a4ff"),
                Color::white,
            ]),
            light_stroke: Cell::new(40.0),
            width: Cell::new(3.7),
            osc_scl: Cell::new(1.2),
            osc_mag: Cell::new(0.02),
            divisions: Cell::new(25),
            draw_flare: Cell::new(true),
            flare_color: Cell::new(Color::value_of("e189f5")),
            flare_width: Cell::new(3.0),
            flare_inner_scl: Cell::new(0.5),
            flare_length: Cell::new(40.0),
            flare_inner_len_scl: Cell::new(0.5),
            flare_layer: Cell::new(crate::graphics::layer::Layer::bullet - 0.0001),
            flare_rot_speed: Cell::new(1.2),
            rotate_flare: Cell::new(false),
            length_interp: Cell::new(&arc_core::math::interp::slope),
        };
        this.optimal_life_fract.set(0.5);
        this.length.set(120.0);
        this.hit_effect.set(crate::content::fx::Fx::hit_flame_beam().this());
        this.hit_size.set(4.0);
        this.draw_size.set(420.0);
        this.lifetime.set(16.0);
        this.hit_color.set({ let mut c = this.colors.borrow()[1]; c.set_a(1.0); c });
        this.light_color.set(this.hit_color.get());
        this.light_opacity.set(0.7);
        this.laser_absorb.set(false);
        this.ammo_multiplier.set(1.0);
        this.pierce_armor.set(true);
        this.damage.set(damage);
        this
    }

    /// `ContinuousFlameBulletType(float damage)`
    pub fn new_damage(damage: f32) -> &'static ContinuousFlameBulletType {
        let b = leak(Self::new_part_damage(damage));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `ContinuousFlameBulletType()`.
    pub fn new_part() -> ContinuousFlameBulletType {
        let this = ContinuousFlameBulletType {
            continuous_bullet_type: ContinuousBulletType::new_part(),
            length_width_pans: RefCell::new(vec![1.12, 1.3, 0.32, 1.0, 1.0, 0.3, 0.8, 0.9, 0.2, 0.5, 0.8, 0.15, 0.25, 0.7, 0.1]),
            colors: RefCell::new(vec![
                { let mut c = Color::value_of("eb7abe"); c.set_a(0.55); c },
                { let mut c = Color::value_of("e189f5"); c.set_a(0.7); c },
                { let mut c = Color::value_of("907ef7"); c.set_a(0.8); c },
                Color::value_of("91a4ff"),
                Color::white,
            ]),
            light_stroke: Cell::new(40.0),
            width: Cell::new(3.7),
            osc_scl: Cell::new(1.2),
            osc_mag: Cell::new(0.02),
            divisions: Cell::new(25),
            draw_flare: Cell::new(true),
            flare_color: Cell::new(Color::value_of("e189f5")),
            flare_width: Cell::new(3.0),
            flare_inner_scl: Cell::new(0.5),
            flare_length: Cell::new(40.0),
            flare_inner_len_scl: Cell::new(0.5),
            flare_layer: Cell::new(crate::graphics::layer::Layer::bullet - 0.0001),
            flare_rot_speed: Cell::new(1.2),
            rotate_flare: Cell::new(false),
            length_interp: Cell::new(&arc_core::math::interp::slope),
        };
        this.optimal_life_fract.set(0.5);
        this.length.set(120.0);
        this.hit_effect.set(crate::content::fx::Fx::hit_flame_beam().this());
        this.hit_size.set(4.0);
        this.draw_size.set(420.0);
        this.lifetime.set(16.0);
        this.hit_color.set({ let mut c = this.colors.borrow()[1]; c.set_a(1.0); c });
        this.light_color.set(this.hit_color.get());
        this.light_opacity.set(0.7);
        this.laser_absorb.set(false);
        this.ammo_multiplier.set(1.0);
        this.pierce_armor.set(true);
        this
    }

    /// `ContinuousFlameBulletType()`
    pub fn new() -> &'static ContinuousFlameBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl ContinuousFlameBulletType {
    /// `currentLength(Bullet b)`
    pub fn current_length(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) -> f32 {
        let me = this.part::<ContinuousFlameBulletType>();
        me.length.get() * me.length_interp.get().apply(arc_core::math::scaled::Scaled::fin(&**b))
    }
}

impl ContinuousFlameBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        use crate::graphics::drawf::Drawf;
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        use arc_core::util::time::Time;
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<ContinuousFlameBulletType>().expect("ContinuousFlameBulletType");
        let rc = Entityc::rc_bulletc(b).expect("rc_bulletc");
        let (bx, by, rot) = (b.x(), b.y(), b.rotation());
        let mult = b.fin_interp(me.length_interp.get());
        let real_length = crate::entities::damage::Damage::find_length(&rc, me.length.get() * mult, me.laser_absorb.get(), me.pierce_cap.get());

        let t = Time::get().time;
        let sin = Mathf::sin_scl(t, me.osc_scl.get(), me.osc_mag.get());

        let lwp = me.length_width_pans.borrow();
        for (i, col) in me.colors.borrow().iter().enumerate() {
            let mut c = *col;
            c.mul_f(0.9);
            c.mul_f(1.0 + Mathf::absin(t, 1.0, 0.1));
            Draw::color_c(&c);
            Drawf::flame(bx, by, me.divisions.get(), rot, real_length * lwp[i * 3] * (1.0 - sin), me.width.get() * lwp[i * 3 + 1] * mult * (1.0 + sin), lwp[i * 3 + 2]);
        }

        if me.draw_flare.get() {
            Draw::color_c(&me.flare_color.get());
            Draw::z(me.flare_layer.get());

            let angle = t * me.flare_rot_speed.get() + if me.rotate_flare.get() { rot } else { 0.0 };

            for i in 0..4 {
                Drawf::tri(bx, by, me.flare_width.get(), me.flare_length.get() * (mult + sin), (i * 90 + 45) as f32 + angle);
            }

            Draw::color();
            for i in 0..4 {
                Drawf::tri(bx, by, me.flare_width.get() * me.flare_inner_scl.get(), me.flare_length.get() * me.flare_inner_len_scl.get() * (mult + sin), (i * 90 + 45) as f32 + angle);
            }
        }

        let mut v1 = arc_core::math::geom::vec2::Vec2::default();
        v1.trns(rot, real_length * 1.1);
        Drawf::light_line_stroke(bx, by, bx + v1.x, by + v1.y, me.light_stroke.get(), &me.light_color.get(), me.light_opacity.get());
        Draw::reset();
    }
}
