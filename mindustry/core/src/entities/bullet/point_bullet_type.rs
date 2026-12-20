// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/PointBulletType.java

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::shape2_d::Shape2D;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use crate::entities::units_class::Units;
use crate::gen_::*;
use crate::vars::Vars;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `PointBulletType`
#[derive(Clone)]
pub struct PointBulletType {
    pub bullet_type: BulletType,
    pub trail_spacing: Cell<f32>,
}

impl std::ops::Deref for PointBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(PointBulletType, bullet_type, PointBulletType::VT);
crate::impl_bullet_type!(PointBulletType);

impl PointBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.PointBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { init_bullet: Self::init_bullet, ..BulletType::BVT };

    /// The fields and the constructor body of `PointBulletType()`.
    pub fn new_part() -> PointBulletType {
        let this = PointBulletType {
            bullet_type: BulletType::new_part(),
            trail_spacing: Cell::new(10.0),
        };
        this.scale_life.set(true);
        this.lifetime.set(100.0);
        this.collides.set(false);
        this.reflectable.set(false);
        this.keep_velocity.set(false);
        this
    }

    /// `PointBulletType()`
    pub fn new() -> &'static PointBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl PointBulletType {
    /// `init(Bullet b)`
    pub fn init_bullet(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::init_bullet_base(this, b);
        let me = this.part::<PointBulletType>();
        let vel = *b.vel();
        let px = b.x() + b.lifetime() * vel.x;
        let py = b.y() + b.lifetime() * vel.y;
        let rot = b.rotation();

        Geometry::iterate_line(0.0, b.x(), b.y(), px, py, me.trail_spacing.get(), |x, y| {
            me.trail_effect.get().at_rot(x, y, rot);
        });

        b.set_time(b.lifetime());
        b.set(px, py);

        // calculate hit entity
        let mut cdist = 0.0;
        let mut result: Option<Rc<dyn Unitc>> = None;
        let range = 1.0;
        let collides_air = me.collides_air.get();
        let collides_ground = me.collides_ground.get();
        Units::nearby_enemies_rect(b.team(), px - range, py - range, range * 2.0, range * 2.0, &mut |e| {
            if e.dead() || !e.check_target(collides_air, collides_ground) || !e.hittable() {
                return;
            }

            let mut r1 = Rect::default();
            e.hitbox(&mut r1);

            if !r1.contains(px, py) {
                return;
            }

            let dst = Mathf::dst(e.x(), e.y(), px, py) - e.hit_size();
            if result.is_none() || dst < cdist {
                result = Some(e.clone());
                cdist = dst;
            }
        });

        if let Some(result) = result {
            b.collision(&*result, px, py);
        } else if me.collides_tiles.get() {
            let build = Vars::world().build_world(px, py);
            if let Some(build) = build {
                if !std::ptr::eq(build.team(), b.team()) {
                    build.collision(b);
                    this.hit_xy(b, px, py);
                    b.set_hit(true);
                }
            }
        }

        b.remove();
        b.vel().set_zero();
    }
}
