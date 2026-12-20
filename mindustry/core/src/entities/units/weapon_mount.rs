// port of: Mindustry-160.8/core/src/mindustry/entities/units/WeaponMount.java

//! Port notes: the subclass `RepairBeamWeapon.HealBeamMount` adds its fields through `extra` (`Box<dyn Any>`).

use std::any::Any;
use std::rc::Rc;

use crate::audio::sound_loop::SoundLoop;
use crate::gen_::{Bulletc, Teamc};
use crate::type_::weapon::WeaponT;

/// `WeaponMount`
pub struct WeaponMount {
    /// weapon associated with this mount
    pub weapon: &'static dyn WeaponT,
    /// reload in frames; 0 means ready to fire
    pub reload: f32,
    /// rotation relative to the unit this mount is on
    pub rotation: f32,
    /// weapon recoil
    pub recoil: f32,
    /// weapon barrel recoil
    pub recoils: Option<Vec<f32>>,
    /// destination rotation; do not modify!
    pub target_rotation: f32,
    /// current heat, 0 to 1
    pub heat: f32,
    /// lerps to 1 when shooting, 0 when not
    pub warmup: f32,
    /// is the weapon actively charging
    pub charging: bool,
    /// counts up to 1 when charging, 0 when not
    pub charge: f32,
    /// lerps to reload time
    pub smooth_reload: f32,
    /// aiming position in world coordinates
    pub aim_x: f32,
    pub aim_y: f32,
    /// whether to shoot right now
    pub shoot: bool,
    /// whether to allow any shooting effects
    pub allow_shoot_effects: bool,
    /// whether to rotate to face the target right now
    pub rotate: bool,
    /// extra state for alternating weapons
    pub side: bool,
    /// total bullets fired from this mount
    pub total_shots: i32,
    /// counter for which barrel bullets have been fired from; used for alternating patterns
    pub barrel_counter: i32,
    /// Last aim length of weapon. Only used for point lasers.
    pub last_length: f32,
    /// current bullet for continuous weapons
    pub bullet: Option<Rc<dyn Bulletc>>,
    /// sound loop for continuous weapons
    pub sound: Option<SoundLoop>,
    /// current target; used for autonomous weapons and AI
    pub target: Option<Rc<dyn Teamc>>,
    /// retarget counter
    pub retarget: f32,
    /// the fields of a subclass (`HealBeamMount`)
    pub extra: Option<Box<dyn Any>>,
}

impl WeaponMount {
    /// `WeaponMount(Weapon weapon)`
    pub fn new(weapon: &'static dyn WeaponT) -> WeaponMount {
        WeaponMount {
            weapon,
            reload: 0.0,
            rotation: weapon.base_rotation.get(),
            recoil: 0.0,
            recoils: None,
            target_rotation: 0.0,
            heat: 0.0,
            warmup: 0.0,
            charging: false,
            charge: 0.0,
            smooth_reload: 0.0,
            aim_x: 0.0,
            aim_y: 0.0,
            shoot: false,
            allow_shoot_effects: true,
            rotate: false,
            side: false,
            total_shots: 0,
            barrel_counter: 0,
            last_length: 0.0,
            bullet: None,
            sound: None,
            target: None,
            retarget: 0.0,
            extra: None,
        }
    }
}
