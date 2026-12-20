// port of: Mindustry-160.8/core/src/mindustry/type/weapons/MineWeapon.java


use crate::type_::weapon::{leak, Weapon, WeaponVt};
use std::rc::Rc;
use arc_core::math::angles::Angles;
use crate::entities::comp::weapons_comp::MountRef;
use crate::gen_::*;
use crate::type_::weapon::WeaponT;

/// `MineWeapon`
#[derive(Clone)]
pub struct MineWeapon {
    pub weapon: Weapon,

}

impl std::ops::Deref for MineWeapon {
    type Target = Weapon;

    fn deref(&self) -> &Weapon {
        &self.weapon
    }
}

crate::impl_weapon!(MineWeapon, weapon);

impl MineWeapon {
    /// The class table of the weapon behavior.
    pub const WVT: WeaponVt = WeaponVt { update: Self::update, draw: Self::draw, ..Weapon::WVT };

    /// The fields and the constructor body of `MineWeapon()`.
    pub fn new_part() -> MineWeapon {
        let this = MineWeapon {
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

    /// `MineWeapon()`
    pub fn new() -> &'static MineWeapon {
        leak(Self::new_part())
    }

    /// The fields and the constructor body of `MineWeapon(String name)`.
    pub fn new_part_name(name: &str) -> MineWeapon {
        let this = MineWeapon {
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

    /// `MineWeapon(String name)`
    pub fn new_name(name: &str) -> &'static MineWeapon {
        leak(Self::new_part_name(name))
    }
}

impl MineWeapon {
    /// `update(Unit unit, WeaponMount mount)`
    pub fn update(this: &dyn WeaponT, unit: &Rc<dyn Unitc>, mount: &MountRef) {
        {
            let mut m = mount.borrow_mut();
            m.shoot = false;
            m.rotate = true;
        }

        // always aim at mine tile
        if unit.mining() {
            let tile = unit.mine_tile().unwrap_or_else(|| panic!("NullPointerException: mineTile"));
            let mut m = mount.borrow_mut();
            m.aim_x = tile.drawx();
            m.aim_y = tile.drawy();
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

impl MineWeapon {
    /// `draw(Unit unit, WeaponMount mount)`
    pub fn draw(this: &dyn WeaponT, unit: &dyn Unitc, mount: &crate::entities::units::weapon_mount::WeaponMount) {
        use arc_core::graphics::g2d::draw::Draw;
        Weapon::draw_base(this, unit, mount);

        if unit.mining() {
            let z = Draw::get_z();
            let rotation = unit.rotation() - 90.0;
            let weapon_rotation = rotation + if this.rotate.get() { mount.rotation } else { 0.0 };
            let wx = unit.x() + Angles::trnsx_xy(rotation, this.x.get(), this.y.get()) + Angles::trnsx_xy(weapon_rotation, 0.0, -mount.recoil);
            let wy = unit.y() + Angles::trnsy_xy(rotation, this.x.get(), this.y.get()) + Angles::trnsy_xy(weapon_rotation, 0.0, -mount.recoil);
            let s_y = this.shoot_y.get() + arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().time, 1.1, 0.5);
            let px = wx + Angles::trnsx_xy(weapon_rotation, this.shoot_x.get(), s_y);
            let py = wy + Angles::trnsy_xy(weapon_rotation, this.shoot_x.get(), s_y);

            unit.type_().draw_mining_beam(unit, px, py);
            Draw::z(z);
        }
    }
}
