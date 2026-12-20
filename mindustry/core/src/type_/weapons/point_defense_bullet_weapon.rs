// port of: Mindustry-160.8/core/src/mindustry/type/weapons/PointDefenseBulletWeapon.java

use std::cell::Cell;
use std::rc::Rc;
use arc_core::math::mathf::Mathf;
use crate::entities::comp::weapons_comp::MountRef;
use crate::gen_::*;
use crate::type_::weapon::WeaponT;

use crate::type_::weapon::{leak, Weapon, WeaponVt};

/// `PointDefenseBulletWeapon`
#[derive(Clone)]
pub struct PointDefenseBulletWeapon {
    pub weapon: Weapon,
    pub damage_target_weight: Cell<f32>,
}

impl std::ops::Deref for PointDefenseBulletWeapon {
    type Target = Weapon;

    fn deref(&self) -> &Weapon {
        &self.weapon
    }
}

crate::impl_weapon!(PointDefenseBulletWeapon, weapon);

impl PointDefenseBulletWeapon {
    /// The class table of the weapon behavior.
    pub const WVT: WeaponVt = WeaponVt { find_target: Self::find_target, check_target: Self::check_target, handle_bullet: Self::handle_bullet, ..Weapon::WVT };

    /// The fields and the constructor body of `PointDefenseBulletWeapon(String name)`.
    pub fn new_part_name(name: &str) -> PointDefenseBulletWeapon {
        let this = PointDefenseBulletWeapon {
            weapon: Weapon::new_part_name(name),
            damage_target_weight: Cell::new(10.0),
        };
        this.auto_target.set(true);
        this.controllable.set(false);
        this.rotate.set(true);
        this.use_attack_range.set(false);
        this.target_interval.set(5.0);
        this.target_switch_interval.set(5.0);
        this
    }

    /// `PointDefenseBulletWeapon(String name)`
    pub fn new_name(name: &str) -> &'static PointDefenseBulletWeapon {
        leak(Self::new_part_name(name))
    }

    /// The fields and the constructor body of `PointDefenseBulletWeapon()`.
    pub fn new_part() -> PointDefenseBulletWeapon {
        let this = PointDefenseBulletWeapon {
            weapon: Weapon::new_part(),
            damage_target_weight: Cell::new(10.0),
        };
        this.auto_target.set(true);
        this.controllable.set(false);
        this.rotate.set(true);
        this.use_attack_range.set(false);
        this.target_interval.set(5.0);
        this.target_switch_interval.set(5.0);
        this
    }

    /// `PointDefenseBulletWeapon()`
    pub fn new() -> &'static PointDefenseBulletWeapon {
        leak(Self::new_part())
    }
}

impl PointDefenseBulletWeapon {
    /// `findTarget(Unit unit, float x, float y, float range, boolean air, boolean ground)`
    pub fn find_target(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, x: f32, y: f32, range: f32, _air: bool, _ground: bool) -> Option<Rc<dyn Teamc>> {
        let weight = this.part::<PointDefenseBulletWeapon>().damage_target_weight.get();
        let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(x - range, y - range, range * 2.0, range * 2.0).iter().cloned().collect();
        // `Seq.min(Boolf, Floatf)`: the last of the minimal ones
        let mut result = None;
        let mut min = f32::MAX;
        for b in found {
            let t = b.type_();
            if !(!std::ptr::eq(b.team(), unit.team()) && t.hittable.get() && !(t.collides_air.get() && !t.collides_tiles.get())) {
                continue;
            }
            let val = Mathf::dst2(b.x(), b.y(), x, y) - b.damage() * weight;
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

    /// `handleBullet(Unit unit, WeaponMount mount, Bullet bullet)`
    pub fn handle_bullet(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef, bullet: &Rc<dyn Bulletc>) {
        Weapon::handle_bullet_base(this, unit, mount, bullet);
        if let Some(b) = mount.borrow().target.as_ref().and_then(|t| t.rc_bulletc()) {
            bullet.set_data(Some(Rc::new(b)));
        }
    }
}
