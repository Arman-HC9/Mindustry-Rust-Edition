// port of: Mindustry-160.8/core/src/mindustry/type/unit/MissileUnitType.java

use std::rc::Rc;

use crate::ai::types::missile_ai::MissileAI;
use crate::ctype::content::{leak, ContentVt};
use crate::type_::unit_type::UnitType;

/// `MissileUnitType`
pub struct MissileUnitType {
    pub unit_type: UnitType,

}

impl std::ops::Deref for MissileUnitType {
    type Target = UnitType;

    fn deref(&self) -> &UnitType {
        &self.unit_type
    }
}

crate::impl_content!(MissileUnitType, unit_type, MissileUnitType::VT, unlockable);
crate::impl_unit_type!(MissileUnitType);

impl MissileUnitType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.unit.MissileUnitType", ..UnitType::VT };

    /// The fields and the constructor body of `MissileUnitType(String name)`.
    pub fn new_part(name: &str) -> MissileUnitType {
        let this = MissileUnitType {
            unit_type: UnitType::new_part(name),
        };
        this.player_controllable.set(false);
        this.create_wreck.set(false);
        this.create_scorch.set(false);
        this.logic_controllable.set(false);
        this.is_enemy.set(false);
        this.use_unit_cap.set(false);
        this.draw_cell.set(false);
        this.allowed_in_payloads.set(false);
        *this.controller.borrow_mut() = Rc::new(|_, _| MissileAI::new());
        this.flying.set(true);
        this.constructor.set(Some(|| crate::gen_::TimedKillUnit::create() as Rc<dyn crate::gen_::Entityc>));
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.env_disabled.set(crate::world::meta::env::Env::none);
        this.physics.set(false);
        this.bounded.set(false);
        this.trail_length.set(7);
        this.hidden.set(true);
        this.hoverable.set(false);
        this.speed.set(4.0);
        this.lifetime.set(60.0 * 1.7);
        this.rotate_speed.set(2.5);
        this.range.set(6.0);
        this.target_priority.set(-1.0);
        this.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        this.fog_radius.set(2.0);
        *this.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMissileTrail();
        this.loop_sound_volume.set(0.05);
        this.draw_minimap.set(false);
        this
    }

    /// `MissileUnitType(String name)`
    pub fn new(name: &str) -> &'static MissileUnitType {
        let b = leak(Self::new_part(name));
        UnitType::init(b);
        b
    }
}
