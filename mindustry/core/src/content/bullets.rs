// port of: Mindustry-160.8/core/src/mindustry/content/Bullets.java

//! Class for holding special internal bullets.
//! Formerly used to define preset bullets for turrets; as of v7, these have been inlined at the source.

use arc_core::graphics::color::Color;

use crate::content::fx::Fx;
use crate::content::status_effects::StatusEffects;
use crate::entities::bullet::basic_bullet_type::BasicBulletType;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT};
use crate::entities::bullet::fire_bullet_type::FireBulletType;
use crate::entities::bullet::space_liquid_bullet_type::SpaceLiquidBulletType;

/// `Bullets`
pub struct Bullets;

crate::content_statics! {
    Bullets {
        placeholder placeholder_opt set_placeholder: &'static dyn BulletTypeT,
        space_liquid space_liquid_opt set_space_liquid: &'static dyn BulletTypeT,
        damage_lightning damage_lightning_opt set_damage_lightning: &'static dyn BulletTypeT,
        damage_lightning_ground damage_lightning_ground_opt set_damage_lightning_ground: &'static dyn BulletTypeT,
        damage_lightning_air damage_lightning_air_opt set_damage_lightning_air: &'static dyn BulletTypeT,
        fireball fireball_opt set_fireball: &'static dyn BulletTypeT,
    }
}

impl Bullets {
    /// `load()`
    pub fn load() {
        // not allowed in weapons - used only to prevent NullPointerExceptions
        let placeholder = BasicBulletType::new_speed_damage_bullet_sprite(2.5, 9.0, "ohno");
        placeholder.width.set(7.0);
        placeholder.height.set(9.0);
        placeholder.lifetime.set(60.0);
        placeholder.ammo_multiplier.set(2.0);
        Bullets::set_placeholder(placeholder);

        // lightning bullets need to be initialized first.
        let damage_lightning = BulletType::new_speed_damage(0.0001, 0.0);
        damage_lightning.lifetime.set(Fx::lightning().lifetime.get());
        damage_lightning.hit_effect.set(Fx::hit_lancer().this());
        damage_lightning.despawn_effect.set(Fx::none().this());
        damage_lightning.status.set(StatusEffects::shocked_opt());
        damage_lightning.status_duration.set(10.0);
        damage_lightning.hittable.set(false);
        damage_lightning.light_color.set(Color::white);
        Bullets::set_damage_lightning(damage_lightning);

        // this is just a copy of the damage lightning bullet that doesn't damage air units
        let damage_lightning_ground = damage_lightning.copy();
        damage_lightning_ground.collides_air.set(false);
        Bullets::set_damage_lightning_ground(damage_lightning_ground);

        let damage_lightning_air = damage_lightning.copy();
        damage_lightning_air.collides_ground.set(false);
        damage_lightning_air.collides_tiles.set(false);
        Bullets::set_damage_lightning_air(damage_lightning_air);

        let fireball = FireBulletType::new_speed_damage(1.0, 4.0);
        fireball.hittable.set(false);
        Bullets::set_fireball(fireball);

        let space_liquid = SpaceLiquidBulletType::new();
        space_liquid.knockback.set(0.7);
        space_liquid.drag.set(0.01);
        Bullets::set_space_liquid(space_liquid);
    }
}
