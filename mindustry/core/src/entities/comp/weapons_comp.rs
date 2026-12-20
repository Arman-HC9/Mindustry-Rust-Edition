// port of: Mindustry-160.8/core/src/mindustry/entities/comp/WeaponsComp.java

//! Port notes: mounts are shared `Rc<RefCell<WeaponMount>>` (Java objects referenced by the unit, its weapons and
//! their effects); iterate over a clone of the list (cheap) so that the calls may re-enter the unit.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use mindustry_attrs::*;

use crate::entities::units::weapon_mount::WeaponMount;
use crate::gen_::*;
use crate::type_::unit_type::UnitTypeT;

/// A shared weapon mount.
pub type MountRef = Rc<RefCell<WeaponMount>>;

#[implements(Teamc, Posc, Rotc, Velc, Statusc)]
#[component]
pub struct WeaponsComp {
    /// weapon mount array, never null
    #[sync_local]
    #[init(Vec::new())]
    mounts: Vec<MountRef>,
    #[read_only]
    #[transient]
    is_rotate: bool,
    #[no_serialize]
    aim_x: f32,
    #[no_serialize]
    aim_y: f32,
    is_shooting: bool,
}

impl WeaponsComp {
    /// `setWeaponRotation(float rotation)`
    pub fn set_weapon_rotation<E: Weaponsc + ?Sized>(this: &E, rotation: f32) {
        for mount in this.mounts().iter() {
            mount.borrow_mut().rotation = rotation;
        }
    }

    /// `setupWeapons(UnitType def)`
    pub fn setup_weapons<E: Weaponsc + ?Sized>(this: &E, def: &'static dyn UnitTypeT) {
        let weapons = def.weapons.borrow().clone();
        let mounts: Vec<MountRef> = weapons.iter().map(|w| Rc::new(RefCell::new((w.mount_type.get())(*w)))).collect();
        *this.mounts() = mounts;
    }

    /// `controlWeapons(boolean rotateShoot)`
    pub fn control_weapons<E: Weaponsc + ?Sized>(this: &E, rotate_shoot: bool) {
        this.control_weapons_shoot(rotate_shoot, rotate_shoot);
    }

    /// `controlWeapons(boolean rotate, boolean shoot)`
    pub fn control_weapons_shoot<E: Weaponsc + ?Sized>(this: &E, rotate: bool, shoot: bool) {
        for mount in this.mounts().iter() {
            let mut m = mount.borrow_mut();
            if m.weapon.controllable.get() {
                m.rotate = rotate;
                m.shoot = shoot;
            }
        }
        this.set_is_rotate(rotate);
        this.set_is_shooting(shoot);
    }

    /// `aim(Position pos)`
    pub fn aim_pos<E: Weaponsc + ?Sized>(this: &E, pos: &dyn Position) {
        this.aim(pos.get_x(), pos.get_y());
    }

    /// Aim at something. This will make all mounts point at it.
    /// `aim(float x, float y)`
    pub fn aim<E: Weaponsc + ?Sized>(this: &E, x: f32, y: f32) {
        this.aim_clear(x, y, false);
    }

    /// Aim at something. This will make all mounts point at it.
    /// `aim(float x, float y, boolean clearTarget)`
    pub fn aim_clear<E: Unitc + ?Sized>(this: &E, x: f32, y: f32, clear_target: bool) {
        // `Tmp.v1`
        let mut v = Vec2::new(x, y);
        v.sub_xy(this.x(), this.y());
        let aim_dst = this.type_().aim_dst.get();
        if v.len() < aim_dst {
            v.set_length(aim_dst);
        }

        let x = v.x + this.x();
        let y = v.y + this.y();

        for mount in this.mounts().iter() {
            let mut m = mount.borrow_mut();
            if m.weapon.controllable.get() {
                if clear_target {
                    m.target = None;
                }
                m.aim_x = x;
                m.aim_y = y;
            }
        }

        this.set_aim_x(x);
        this.set_aim_y(y);
    }

    /// `canShoot()`
    pub fn can_shoot<E: Weaponsc + ?Sized>(this: &E) -> bool {
        !this.disarmed()
    }

    /// `remove()`
    pub fn remove<E: Weaponsc + ?Sized>(this: &E) {
        let mounts = this.mounts().clone();
        let self_ptr = this as *const E as *const ();
        for mount in mounts {
            let mut m = mount.borrow_mut();
            if m.weapon.continuous.get() {
                let owned = m.bullet.as_ref().is_some_and(|b| b.owner().is_some_and(|o| std::ptr::addr_eq(Rc::as_ptr(&o), self_ptr)));
                if owned {
                    let bullet = m.bullet.take().unwrap();
                    bullet.set_time(bullet.lifetime() - 10.0);
                }
            }
            if let Some(sound) = &mut m.sound {
                sound.stop();
            }
        }
    }

    /// Update shooting and rotation for this unit.
    /// `update()`
    pub fn update<E: Weaponsc + ?Sized>(this: &E) {
        let Some(me) = this.rc_unitc() else { return };
        let mounts = this.mounts().clone();
        for mount in mounts.iter() {
            let weapon = mount.borrow().weapon;
            weapon.update(&me, mount);
        }
    }
}
