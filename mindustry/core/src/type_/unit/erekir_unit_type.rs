// port of: Mindustry-160.8/core/src/mindustry/type/unit/ErekirUnitType.java

use crate::ctype::content::{leak, ContentVt};
use crate::type_::unit_type::UnitType;

/// `ErekirUnitType`
pub struct ErekirUnitType {
    pub unit_type: UnitType,

}

impl std::ops::Deref for ErekirUnitType {
    type Target = UnitType;

    fn deref(&self) -> &UnitType {
        &self.unit_type
    }
}

crate::impl_content!(ErekirUnitType, unit_type, ErekirUnitType::VT, unlockable);
crate::impl_unit_type!(ErekirUnitType);

impl ErekirUnitType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.unit.ErekirUnitType", ..UnitType::VT };

    /// The fields and the constructor body of `ErekirUnitType(String name)`.
    pub fn new_part(name: &str) -> ErekirUnitType {
        let this = ErekirUnitType {
            unit_type: UnitType::new_part(name),
        };
        this.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        this.env_disabled.set(crate::world::meta::env::Env::space);
        this.research_cost_multiplier.set(10.0);
        this
    }

    /// `ErekirUnitType(String name)`
    pub fn new(name: &str) -> &'static ErekirUnitType {
        let b = leak(Self::new_part(name));
        UnitType::init(b);
        b
    }
}
