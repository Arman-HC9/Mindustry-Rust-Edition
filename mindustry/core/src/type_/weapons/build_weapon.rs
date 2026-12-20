// port of: Mindustry-160.8/core/src/mindustry/type/weapons/BuildWeapon.java


use crate::type_::weapon::{leak, Weapon, WeaponVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use crate::entities::comp::weapons_comp::MountRef;
use crate::gen_::*;
use crate::type_::weapon::WeaponT;

/// `BuildWeapon`
#[derive(Clone)]
pub struct BuildWeapon {
    pub weapon: Weapon,

}

impl std::ops::Deref for BuildWeapon {
    type Target = Weapon;

    fn deref(&self) -> &Weapon {
        &self.weapon
    }
}

crate::impl_weapon!(BuildWeapon, weapon);

impl BuildWeapon {
    /// The class table of the weapon behavior.
    pub const WVT: WeaponVt = WeaponVt { update: Self::update, draw: Self::draw, ..Weapon::WVT };

    /// The fields and the constructor body of `BuildWeapon()`.
    pub fn new_part() -> BuildWeapon {
        let this = BuildWeapon {
            weapon: Weapon::new_part(),
        };
        this.rotate.set(true);
        this.no_attack.set(true);
        this.predict_target.set(false);
        this.display.set(false);
        this.bullet.set(Some(crate::entities::bullet::bullet_type::BulletType::new()));
        this.use_attack_range.set(false);
        this
    }

    /// `BuildWeapon()`
    pub fn new() -> &'static BuildWeapon {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `BuildWeapon(String name)`.
    pub fn new_part_name(name: &str) -> BuildWeapon {
        let this = BuildWeapon {
            weapon: Weapon::new_part_name(name),
        };
        this.rotate.set(true);
        this.no_attack.set(true);
        this.predict_target.set(false);
        this.display.set(false);
        this.bullet.set(Some(crate::entities::bullet::bullet_type::BulletType::new()));
        this.use_attack_range.set(false);
        this
    }

    /// `BuildWeapon(String name)`
    pub fn new_name(name: &str) -> &'static BuildWeapon {
        leak(Self::new_part_name(name))
    }
}

impl BuildWeapon {
    /// `update(Unit unit, WeaponMount mount)`
    pub fn update(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef) {
        {
            let mut m = mount.borrow_mut();
            m.shoot = false;
            m.rotate = true;
        }

        // always aim at build plan
        if unit.actively_building() {
            let plan = unit.build_plan().unwrap_or_else(|| panic!("NullPointerException: buildPlan"));
            let mut m = mount.borrow_mut();
            m.aim_x = plan.drawx();
            m.aim_y = plan.drawy();
        } else {
        // aim for front
        let weapon_rotation = unit.rotation() - 90.0 + this.base_rotation.get();
        let mut m = mount.borrow_mut();
        m.aim_x = unit.x() + Angles::trnsx_xy(unit.rotation() - 90.0, this.x.get(), this.y.get()) + Angles::trnsx_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());
        m.aim_y = unit.y() + Angles::trnsy_xy(unit.rotation() - 90.0, this.x.get(), this.y.get()) + Angles::trnsy_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());
        }

        Weapon::update_base(this, unit, mount);
    }
}

impl BuildWeapon {
    /// `draw(Unit unit, WeaponMount mount)`
    pub fn draw(this: &dyn WeaponT, unit: &dyn Unitc, mount: &crate::entities::units::weapon_mount::WeaponMount) {
        use arc_core::graphics::g2d::draw::Draw;
        Weapon::draw_base(this, unit, mount);

        if unit.actively_building() {
            let z = Draw::get_z();
            let rotation = unit.rotation() - 90.0;
            let weapon_rotation = rotation + if this.rotate.get() { mount.rotation } else { 0.0 };
            let wx = unit.x() + Angles::trnsx_xy(rotation, this.x.get(), this.y.get()) + Angles::trnsx_xy(weapon_rotation, 0.0, -mount.recoil);
            let wy = unit.y() + Angles::trnsy_xy(rotation, this.x.get(), this.y.get()) + Angles::trnsy_xy(weapon_rotation, 0.0, -mount.recoil);
            let px = wx + Angles::trnsx_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());
            let py = wy + Angles::trnsy_xy(weapon_rotation, this.shoot_x.get(), this.shoot_y.get());

            crate::entities::comp::builder_comp::BuilderComp::draw_building_beam(unit, px, py);
            Draw::z(z);
        }
    }
}
