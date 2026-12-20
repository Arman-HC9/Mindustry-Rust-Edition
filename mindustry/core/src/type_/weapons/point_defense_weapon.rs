// port of: Mindustry-160.8/core/src/mindustry/type/weapons/PointDefenseWeapon.java

// PORT-INCOMPLETE: addStats (stats table).

use std::cell::Cell;
use std::rc::Rc;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use crate::entities::comp::weapons_comp::MountRef;
use crate::gen_::*;
use crate::type_::weapon::WeaponT;
use crate::vars::Vars;

use arc_core::graphics::color::Color;

use crate::type_::weapon::{leak, Weapon, WeaponVt};

/// `PointDefenseWeapon`
#[derive(Clone)]
pub struct PointDefenseWeapon {
    pub weapon: Weapon,
    pub color: Cell<Color>,
    pub beam_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
}

impl std::ops::Deref for PointDefenseWeapon {
    type Target = Weapon;

    fn deref(&self) -> &Weapon {
        &self.weapon
    }
}

crate::impl_weapon!(PointDefenseWeapon, weapon);

impl PointDefenseWeapon {
    /// The class table of the weapon behavior.
    pub const WVT: WeaponVt = WeaponVt { add_stats: Self::add_stats_vt, find_target: Self::find_target, check_target: Self::check_target, shoot: Self::shoot, ..Weapon::WVT };

    /// The fields and the constructor body of `PointDefenseWeapon(String name)`.
    pub fn new_part_name(name: &str) -> PointDefenseWeapon {
        let this = PointDefenseWeapon {
            weapon: Weapon::new_part_name(name),
            color: Cell::new(Color::white),
            beam_effect: Cell::new(crate::content::fx::Fx::point_beam().this()),
        };
        this.predict_target.set(false);
        this.auto_target.set(true);
        this.controllable.set(false);
        this.rotate.set(true);
        this.use_attack_range.set(false);
        this.target_interval.set(10.0);
        this
    }

    /// `PointDefenseWeapon(String name)`
    pub fn new_name(name: &str) -> &'static PointDefenseWeapon {
        leak(Self::new_part_name(name))
    }

    /// The fields and the constructor body of `PointDefenseWeapon()`.
    pub fn new_part() -> PointDefenseWeapon {
        let this = PointDefenseWeapon {
            weapon: Weapon::new_part(),
            color: Cell::new(Color::white),
            beam_effect: Cell::new(crate::content::fx::Fx::point_beam().this()),
        };
        this.predict_target.set(false);
        this.auto_target.set(true);
        this.controllable.set(false);
        this.rotate.set(true);
        this.use_attack_range.set(false);
        this.target_interval.set(10.0);
        this
    }

    /// `PointDefenseWeapon()`
    pub fn new() -> &'static PointDefenseWeapon {
        leak(Self::new_part())
    }
}

impl PointDefenseWeapon {
    /// `findTarget(Unit unit, float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(_this: &dyn WeaponT, unit: &Rc<dyn Unitc>, x: f32, y: f32, range: f32, _air: bool, _ground: bool) -> Option<Rc<dyn Teamc>> {
        let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(x - range, y - range, range * 2.0, range * 2.0).iter().cloned().collect();
        // `Seq.min(Boolf, Floatf)`: the last of the minimal ones
        let mut result = None;
        let mut min = f32::MAX;
        for b in found {
            if !(!std::ptr::eq(b.team(), unit.team()) && b.type_().hittable.get()) {
                continue;
            }
            let val = Mathf::dst2(b.x(), b.y(), x, y);
            if val <= min {
                min = val;
                result = Some(b);
            }
        }
        result.map(|b| b as Rc<dyn Teamc>)
    }

    /// `checkTarget(Unit unit, Teamc target, float x, float y, float range)`
    pub fn check_target(_this: &dyn WeaponT, unit: &Rc<dyn Unitc>, target: &Rc<dyn Teamc>, _x: f32, _y: f32, range: f32) -> bool {
        !(target.within_xy(unit.x(), unit.y(), range)
            && !std::ptr::eq(target.team(), unit.team())
            && target.as_bulletc().is_some_and(|b| b.type_opt().is_some_and(|t| t.hittable.get())))
    }

    /// `shoot(Unit unit, WeaponMount mount, float shootX, float shootY, float rotation)`
    pub fn shoot(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef, shoot_x: f32, shoot_y: f32, rotation: f32) {
        let me = this.part::<PointDefenseWeapon>();
        let Some(target) = mount.borrow().target.as_ref().and_then(|t| t.rc_bulletc()) else { return };
        let bullet = me.bullet.get().unwrap_or_else(|| panic!("NullPointerException: Weapon.bullet"));

        // not sure whether it should multiply by the damageMultiplier of the unit
        let bullet_damage = bullet.damage.get() * unit.damage_multiplier() * Vars::state().rules.unit_damage(unit.team());

        if target.damage() > bullet_damage {
            target.set_damage(target.damage() - bullet_damage);
        } else {
            target.remove();
        }

        me.beam_effect.get().at_full(shoot_x, shoot_y, rotation, me.color.get(), Some(Rc::new(Vec2::new(target.x(), target.y()))));
        bullet.shoot_effect.get().at_rot_color(shoot_x, shoot_y, rotation, me.color.get());
        bullet.hit_effect.get().at_color(target.x(), target.y(), me.color.get());
        me.shoot_sound.borrow().at_pitch(shoot_x, shoot_y, Mathf::random_range(0.9, 1.1));
        let mut m = mount.borrow_mut();
        m.recoil = 1.0;
        m.heat = 1.0;
    }
}

#[allow(unused_variables)]
impl PointDefenseWeapon {
    fn add_stats_vt(this: &dyn WeaponT, u: &'static dyn crate::type_::unit_type::UnitTypeT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        t.add_str(&arc_core::core::Core::bundle().get("weapon.pointdefense"));
        (Weapon::WVT.add_stats)(this, u, t);
    }
}
