// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/SapBulletType.java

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
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use crate::entities::damage::Damage;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `SapBulletType`
#[derive(Clone)]
pub struct SapBulletType {
    pub bullet_type: BulletType,
    pub length: Cell<f32>,
    pub length_rand: Cell<f32>,
    pub sap_strength: Cell<f32>,
    pub color: Cell<Color>,
    pub width: Cell<f32>,
    pub sprite: RefCell<String>,
    pub laser_region: RefCell<TextureRegion>,
    pub laser_end_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for SapBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(SapBulletType, bullet_type, SapBulletType::VT);
crate::impl_bullet_type!(SapBulletType);

impl SapBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.SapBulletType", load: Self::load_impl, ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { calculate_range: Self::calculate_range, init_bullet: Self::init_bullet, draw: Self::draw_impl, draw_light: |_, _| {}, ..BulletType::BVT };

    /// The fields and the constructor body of `SapBulletType()`.
    pub fn new_part() -> SapBulletType {
        let this = SapBulletType {
            bullet_type: BulletType::new_part(),
            length: Cell::new(100.0),
            length_rand: Cell::new(0.0),
            sap_strength: Cell::new(0.5),
            color: Cell::new(Color::white),
            width: Cell::new(0.4),
            sprite: RefCell::new(String::from("laser")),
            laser_region: RefCell::new(Default::default()),
            laser_end_region: RefCell::new(Default::default()),
        };
        this.speed.set(0.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.pierce.set(true);
        this.collides.set(false);
        this.hit_size.set(0.0);
        this.hittable.set(false);
        this.hit_effect.set(crate::content::fx::Fx::hit_liquid().this());
        this.status.set(crate::content::status_effects::StatusEffects::sapped_opt());
        this.light_color.set(crate::graphics::pal::Pal::sap);
        this.light_opacity.set(0.6);
        this.status_duration.set(60.0 * 3.0);
        this.impact.set(true);
        this
    }

    /// `SapBulletType()`
    pub fn new() -> &'static SapBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl SapBulletType {
    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        java_fmax(this.part::<SapBulletType>().length.get(), this.max_range.get())
    }

    /// `init(Bullet b)`: `data` holds the target (an `Rc<dyn Healthc>`) or the end point (a `Vec2`).
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        let me = this.part::<SapBulletType>();

        let len = Mathf::random_range(me.length.get(), me.length.get() + me.length_rand.get());
        let target = Damage::linecast(b, b.x(), b.y(), b.rotation(), len);
        b.set_data(target.clone().map(|t| Rc::new(t) as arc_core::rt::java::AnyObj));

        if let Some(target) = &target {
            let result = java_fmax(java_fmin(target.health(), me.damage.get()), 0.0);
            if let Some(h) = b.owner().and_then(|o| o.rc_healthc()) {
                h.heal_amount(result * me.sap_strength.get());
            }
        }

        if let Some(hit) = target.as_ref().and_then(|t| t.rc_hitboxc()) {
            hit.collision(&**b, hit.x(), hit.y());
            b.collision(&*hit, hit.x(), hit.y());
        } else if let Some(tile) = target.as_ref().and_then(|t| t.rc_buildingc()) {
            if tile.collide(b) {
                tile.collision(b);
                this.hit_xy(b, tile.x(), tile.y());
            }
        } else {
            let mut v = Vec2::default();
            v.trns(b.rotation(), len).add(&Vec2::new(b.x(), b.y()));
            b.set_data(Some(Rc::new(v)));
        }
    }
}

impl SapBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        use arc_core::math::geom::position::Position;
        use arc_core::math::geom::vec2::Vec2;
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<SapBulletType>().expect("ClassCastException: SapBulletType");
        let data = b.data();
        let target: Option<(f32, f32)> = data.as_ref().and_then(|d| {
            if let Some(h) = d.downcast_ref::<std::rc::Rc<dyn crate::gen_::Healthc>>() {
                Some((h.x(), h.y()))
            } else {
                d.downcast_ref::<Vec2>().map(|v| (v.x, v.y))
            }
        });
        let _: Option<&dyn Position> = None;
        if let Some((tx, ty)) = target {
            let mut v1 = Vec2::new(tx, ty);
            v1.lerp(&Vec2::new(b.x(), b.y()), b.fin());

            Draw::color_c(&me.color.get());
            Drawf::laser_edge_scale(&me.laser_region.borrow(), &me.laser_end_region.borrow(), b.x(), b.y(), v1.x, v1.y, me.width.get() * b.fout());

            Draw::reset();

            Drawf::light_line_stroke(b.x(), b.y(), v1.x, v1.y, 15.0 * b.fout(), &me.bullet_type.light_color.get(), me.bullet_type.light_opacity.get());
        }
    }

    /// `load()`
    pub fn load_impl(c: &dyn crate::ctype::content::ContentT) {
        (BulletType::VT.load)(c);
        let me = c.find_class::<SapBulletType>().expect("ClassCastException: SapBulletType");
        let atlas = Core::atlas();
        *me.laser_region.borrow_mut() = atlas.find(&me.sprite.borrow());
        *me.laser_end_region.borrow_mut() = atlas.find(&format!("{}-end", me.sprite.borrow()));
    }
}
