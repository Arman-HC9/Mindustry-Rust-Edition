// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/SpaceLiquidBulletType.java

#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use crate::entities::bullet::bullet_type::BulletTypeT;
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

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};

/// `SpaceLiquidBulletType`
#[derive(Clone)]
pub struct SpaceLiquidBulletType {
    pub bullet_type: BulletType,
    pub orb_size: Cell<f32>,
}

impl std::ops::Deref for SpaceLiquidBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(SpaceLiquidBulletType, bullet_type, SpaceLiquidBulletType::VT);
crate::impl_bullet_type!(SpaceLiquidBulletType);

impl SpaceLiquidBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.SpaceLiquidBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { draw: Self::draw_impl, ..BulletType::BVT };

    /// The fields and the constructor body of `SpaceLiquidBulletType()`.
    pub fn new_part() -> SpaceLiquidBulletType {
        let this = SpaceLiquidBulletType {
            bullet_type: BulletType::new_part_speed_damage(3.5, 0.0),
            orb_size: Cell::new(5.5),
        };
        this.collides.set(false);
        this.lifetime.set(90.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.hit_effect.set(crate::content::fx::Fx::none().this());
        this.smoke_effect.set(crate::content::fx::Fx::none().this());
        this.shoot_effect.set(crate::content::fx::Fx::none().this());
        this.drag.set(0.002);
        this.hittable.set(false);
        this
    }

    /// `SpaceLiquidBulletType()`
    pub fn new() -> &'static SpaceLiquidBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl SpaceLiquidBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<SpaceLiquidBulletType>().expect("ClassCastException: SpaceLiquidBulletType");
        BulletType::draw_base(this, b);

        let data = b.data();
        let Some(liquid) = data.as_ref().and_then(|d| d.downcast_ref::<&'static dyn crate::type_::liquid::LiquidT>().copied()) else { return };

        Draw::color_c(&liquid.color.get());
        Fill::circle(b.x(), b.y(), arc_core::math::interp::pow3Out.apply(b.fslope()) * me.orb_size.get());

        Draw::reset();
    }
}
