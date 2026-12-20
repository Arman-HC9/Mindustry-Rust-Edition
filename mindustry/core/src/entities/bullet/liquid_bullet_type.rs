// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/LiquidBulletType.java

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
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::mathf::Mathf;
use crate::content::fx::Fx;
use crate::entities::fires::Fires;
use crate::entities::puddles::Puddles;
use crate::vars::Vars;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt};

/// `LiquidBulletType`
#[derive(Clone)]
pub struct LiquidBulletType {
    pub bullet_type: BulletType,
    pub liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub puddle_size: Cell<f32>,
    pub orb_size: Cell<f32>,
    pub boil_time: Cell<f32>,
}

impl std::ops::Deref for LiquidBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(LiquidBulletType, bullet_type, LiquidBulletType::VT);
crate::impl_bullet_type!(LiquidBulletType);

impl LiquidBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.LiquidBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { update: Self::update, despawned: Self::despawned, hit: Self::hit, draw: Self::draw_impl, ..BulletType::BVT };

    /// The fields and the constructor body of `LiquidBulletType(@Nullable Liquid liquid)`.
    pub fn new_part_liquid(liquid: Option<&'static dyn crate::type_::liquid::LiquidT>) -> LiquidBulletType {
        let this = LiquidBulletType {
            bullet_type: BulletType::new_part_speed_damage(3.5, 0.0),
            liquid: Cell::new(None),
            puddle_size: Cell::new(6.0),
            orb_size: Cell::new(3.0),
            boil_time: Cell::new(5.0),
        };
        if let Some(liquid) = liquid {
            this.liquid.set(Some(liquid));
            this.status.set(liquid.effect.get());
            this.hit_color.set(liquid.color.get());
            this.light_color.set(liquid.light_color.get());
            this.light_opacity.set(liquid.light_color.get().a);
        }
        this.ammo_multiplier.set(1.0);
        this.lifetime.set(34.0);
        this.status_duration.set(60.0 * 2.0);
        this.despawn_effect.set(crate::content::fx::Fx::none().this());
        this.hit_effect.set(crate::content::fx::Fx::hit_liquid().this());
        this.smoke_effect.set(crate::content::fx::Fx::none().this());
        this.shoot_effect.set(crate::content::fx::Fx::none().this());
        this.drag.set(0.001);
        this.knockback.set(0.55);
        this.display_ammo_multiplier.set(false);
        this
    }

    /// `LiquidBulletType(@Nullable Liquid liquid)`
    pub fn new_liquid(liquid: Option<&'static dyn crate::type_::liquid::LiquidT>) -> &'static LiquidBulletType {
        let b = leak(Self::new_part_liquid(liquid));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `LiquidBulletType()`.
    pub fn new_part() -> LiquidBulletType {
        Self::new_part_liquid(None)
    }

    /// `LiquidBulletType()`
    pub fn new() -> &'static LiquidBulletType {
        Self::new_liquid(None)
    }
}

impl LiquidBulletType {
    /// `update(Bullet b)`
    pub fn update(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::update_base(this, b);
        let me = this.part::<LiquidBulletType>();
        let liquid = me.liquid.get().unwrap_or_else(|| panic!("NullPointerException: LiquidBulletType.liquid"));

        if liquid.will_boil() && b.time() >= Mathf::random_seed_max(b.id() as i64, me.boil_time.get()) {
            Fx::vapor_small().at_color(b.x(), b.y(), liquid.gas_color.get());
            b.remove();
            return;
        }

        if liquid.can_extinguish() {
            let tile = Vars::world().tile_world(b.x(), b.y());
            if let Some(tile) = tile {
                if Fires::has(tile.x.get() as i32, tile.y.get() as i32) {
                    Fires::extinguish(Some(&tile), 100.0);
                    b.remove();
                    this.hit_bullet(b);
                }
            }
        }
    }

    /// `despawned(Bullet b)`
    pub fn despawned(this: &dyn BulletTypeT, b: &Rc<dyn Bulletc>) {
        BulletType::despawned_base(this, b);
        let liquid = this.part::<LiquidBulletType>().liquid.get().unwrap_or_else(|| panic!("NullPointerException: LiquidBulletType.liquid"));

        // don't create liquids when the projectile despawns
        if !liquid.will_boil() {
            this.hit_effect.get().at_rot_color(b.x(), b.y(), b.rotation(), liquid.color.get());
        }
    }

    /// `hit(Bullet b, float hitx, float hity, boolean createFrags)`
    pub fn hit(this: &dyn BulletTypeT, _b: &Rc<dyn Bulletc>, hitx: f32, hity: f32, _create_frags: bool) {
        let me = this.part::<LiquidBulletType>();
        let liquid = me.liquid.get().unwrap_or_else(|| panic!("NullPointerException: LiquidBulletType.liquid"));
        this.hit_effect.get().at_color(hitx, hity, liquid.color.get());
        if let Some(tile) = Vars::world().tile_world(hitx, hity) {
            Puddles::deposit(&tile, liquid, me.puddle_size.get());
        }

        if liquid.temperature.get() <= 0.5 && liquid.flammability.get() < 0.3 {
            let intensity = 400.0 * (liquid.heat_capacity.get() / 0.4) * (me.puddle_size.get() / 6.0);
            Fires::extinguish(Vars::world().tile_world(hitx, hity).as_ref(), intensity);
            for p in arc_core::math::geom::geometry::d4.iter() {
                Fires::extinguish(Vars::world().tile_world(hitx + p.x as f32 * Vars::tilesize as f32, hity + p.y as f32 * Vars::tilesize as f32).as_ref(), intensity);
            }
        }
    }
}

impl LiquidBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<LiquidBulletType>().expect("ClassCastException: LiquidBulletType");
        BulletType::draw_base(this, b);
        let liquid = me.liquid.get().expect("NullPointerException: liquid");
        if liquid.will_boil() {
            let mut c3 = liquid.gas_color.get();
            c3.a = 0.4;
            Draw::color_lerp(&liquid.color.get(), &c3, b.time() / Mathf::random_seed_range(b.id() as i64, 0.0, me.boil_time.get()));
            Fill::circle(b.x(), b.y(), me.orb_size.get() * (b.fin() * 1.1 + 1.0));
        } else {
            Draw::color_lerp(&liquid.color.get(), &arc_core::graphics::color::Color::white, b.fout() / 100.0);
            Fill::circle(b.x(), b.y(), me.orb_size.get());
        }

        Draw::reset();
    }
}
