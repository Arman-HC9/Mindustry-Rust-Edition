// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/MassDriverBolt.java

use crate::ctype::content::{leak, ContentVt};
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;

use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};
use crate::entities::damage::Damage;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::blocks::distribution::mass_driver::{DriverBulletData, MassDriverBuild};
use crate::entities::bullet::basic_bullet_type::BasicBulletType;

/// `MassDriverBolt`
#[derive(Clone)]
pub struct MassDriverBolt {
    pub basic_bullet_type: BasicBulletType,

}

impl std::ops::Deref for MassDriverBolt {
    type Target = BasicBulletType;

    fn deref(&self) -> &BasicBulletType {
        &self.basic_bullet_type
    }
}

crate::impl_content!(MassDriverBolt, basic_bullet_type, MassDriverBolt::VT);
crate::impl_bullet_type!(MassDriverBolt);

impl MassDriverBolt {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.MassDriverBolt", ..BasicBulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { update: Self::update, despawned: Self::despawned, hit: Self::hit, ..BasicBulletType::BVT };

    /// The fields and the constructor body of `MassDriverBolt()`.
    pub fn new_part() -> MassDriverBolt {
        let this = MassDriverBolt {
            basic_bullet_type: BasicBulletType::new_part_speed_damage(1.0, 75.0),
        };
        this.collides_tiles.set(false);
        this.lifetime.set(1.0);
        this.width.set(11.0);
        this.height.set(13.0);
        this.shrink_y.set(0.0);
        *this.sprite.borrow_mut() = "shell".to_string();
        this.despawn_effect.set(crate::content::fx::Fx::smeltsmoke().this());
        this.hit_effect.set(crate::content::fx::Fx::hit_bullet_big().this());
        this
    }

    /// `MassDriverBolt()`
    pub fn new() -> &'static MassDriverBolt {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl MassDriverBolt {
    fn data(b: &Rc<dyn Bulletc>) -> Option<Rc<RefCell<DriverBulletData>>> {
        b.data().and_then(|d| d.downcast_ref::<Rc<RefCell<DriverBulletData>>>().cloned().or_else(|| Rc::downcast::<RefCell<DriverBulletData>>(d.clone()).ok()))
    }

    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::update_base(this, b);

        // data MUST be an instance of DriverBulletData
        let Some(data) = Self::data(b) else {
            this.hit_bullet(b);
            return;
        };

        let hit_dst = 7.0;
        let (from, to) = {
            let d = data.borrow();
            (d.from.clone().expect("NullPointerException: from"), d.to.clone().expect("NullPointerException: to"))
        };

        // if the target is dead, just keep flying until the bullet explodes
        if to.dead() {
            return;
        }

        let base_dst = Mathf::dst(from.x(), from.y(), to.x(), to.y());
        let dst1 = Mathf::dst(b.x(), b.y(), from.x(), from.y());
        let dst2 = Mathf::dst(b.x(), b.y(), to.x(), to.y());

        let mut intersect = false;

        // bullet has gone past the destination point: but did it intersect it?
        if dst1 > base_dst {
            let angle_to = Angles::angle(b.x(), b.y(), to.x(), to.y());
            let base_angle = Angles::angle(to.x(), to.y(), from.x(), from.y());

            // if angles are nearby, then yes, it did
            if Angles::near(angle_to, base_angle, 2.0) {
                intersect = true;
                // snap bullet position back; this is used for low-FPS situations
                b.set(to.x() + Angles::trnsx(base_angle, hit_dst), to.y() + Angles::trnsy(base_angle, hit_dst));
            }
        }

        // if on course and it's in range of the target
        if (dst1 + dst2 - base_dst).abs() < 4.0 && dst2 <= hit_dst {
            intersect = true;
        } // else, bullet has gone off course, does not get received.

        if intersect {
            let mut d = data.borrow_mut();
            MassDriverBuild::handle_payload(&*to, b, &mut d);
        }
    }

    /// `despawned(Bullet b)`
    pub fn despawned(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::despawned_base(this, b);

        let Some(data) = Self::data(b) else { return };
        let d = data.borrow();

        for i in 0..d.items.len() {
            let amount_dropped = Mathf::random_int_range(0, d.items[i]);
            if amount_dropped > 0 {
                let angle = b.rotation() + Mathf::range(100.0);
                crate::content::fx::Fx::drop_item().at_full(b.x(), b.y(), angle, Color::white, Vars::content().item(i as i32).map(|it| Rc::new(it) as arc_core::rt::java::AnyObj));
            }
        }
    }

    /// `hit(Bullet b, float hitx, float hity, boolean createFrags)`
    pub fn hit(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>, hitx: f32, hity: f32, create_frags: bool) {
        BulletType::hit_base(this, b, hitx, hity, create_frags);
        this.despawned(b);

        if let Some(data) = Self::data(b) {
            let d = data.borrow();
            let mut explosiveness = 0.0;
            let mut flammability = 0.0;
            let mut power = 0.0;

            for i in 0..d.items.len() {
                if let Some(item) = Vars::content().item(i as i32) {
                    explosiveness += item.explosiveness.get() * d.items[i] as f32;
                    flammability += item.flammability.get() * d.items[i] as f32;
                    power += item.charge.get() * Mathf::pow(d.items[i] as f32, 1.1) * 25.0;
                }
            }

            Damage::dynamic_explosion(b.x(), b.y(), flammability / 10.0, explosiveness / 10.0, power, 1.0, Vars::state().rules.damage_explosions);
        }
    }
}
