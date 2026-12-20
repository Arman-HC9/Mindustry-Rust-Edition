// port of: Mindustry-160.8/core/src/mindustry/type/unit/TankUnitType.java

use crate::ctype::content::{leak, ContentVt};
use crate::type_::unit_type::UnitType;
use crate::type_::unit::erekir_unit_type::ErekirUnitType;

/// `TankUnitType`
pub struct TankUnitType {
    pub erekir_unit_type: ErekirUnitType,

}

impl std::ops::Deref for TankUnitType {
    type Target = ErekirUnitType;

    fn deref(&self) -> &ErekirUnitType {
        &self.erekir_unit_type
    }
}

crate::impl_content!(TankUnitType, erekir_unit_type, TankUnitType::VT, unlockable);
crate::impl_unit_type!(TankUnitType);

impl TankUnitType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.unit.TankUnitType", ..ErekirUnitType::VT };

    /// The fields and the constructor body of `TankUnitType(String name)`.
    pub fn new_part(name: &str) -> TankUnitType {
        let this = TankUnitType {
            erekir_unit_type: ErekirUnitType::new_part(name),
        };
        this.square_shape.set(true);
        this.omni_movement.set(false);
        this.rotate_move_first.set(true);
        this.rotate_speed.set(1.3);
        this.env_disabled.set(crate::world::meta::env::Env::none);
        this.speed.set(0.8);
        this
    }

    /// `TankUnitType(String name)`
    pub fn new(name: &str) -> &'static TankUnitType {
        let b = leak(Self::new_part(name));
        UnitType::init(b);
        b
    }
}
