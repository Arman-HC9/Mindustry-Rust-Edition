// port of: Mindustry-160.8/core/src/mindustry/type/unit/NeoplasmUnitType.java

use crate::ctype::content::{leak, ContentVt};
use crate::type_::unit_type::UnitType;

/// `NeoplasmUnitType`
pub struct NeoplasmUnitType {
    pub unit_type: UnitType,

}

impl std::ops::Deref for NeoplasmUnitType {
    type Target = UnitType;

    fn deref(&self) -> &UnitType {
        &self.unit_type
    }
}

crate::impl_content!(NeoplasmUnitType, unit_type, NeoplasmUnitType::VT, unlockable);
crate::impl_unit_type!(NeoplasmUnitType);

impl NeoplasmUnitType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.unit.NeoplasmUnitType", ..UnitType::VT };

    /// The fields and the constructor body of `NeoplasmUnitType(String name)`.
    pub fn new_part(name: &str) -> NeoplasmUnitType {
        let this = NeoplasmUnitType {
            unit_type: UnitType::new_part(name),
        };
        this.outline_color.set(crate::graphics::pal::Pal::neoplasmOutline);
        {
            let mut im = this.immunities.borrow_mut();
            im.add(crate::content::status_effects::StatusEffects::burning());
            im.add(crate::content::status_effects::StatusEffects::melting());
        }
        this.env_disabled.set(crate::world::meta::env::Env::none);
        this.draw_cell.set(false);
        // the abilities cancel out the neoplasm puddles they create
        {
            let a = crate::entities::abilities::regen_ability::RegenAbility::new();
            a.percent_amount.set(1.0 / (70.0 * 60.0) * 100.0);
            this.abilities.borrow_mut().push(a);
        }
        {
            let a = crate::entities::abilities::liquid_explode_ability::LiquidExplodeAbility::new();
            a.liquid.set(crate::content::liquids::Liquids::neoplasm_opt());
            this.abilities.borrow_mut().push(a);
        }
        {
            let a = crate::entities::abilities::liquid_regen_ability::LiquidRegenAbility::new();
            a.liquid.set(crate::content::liquids::Liquids::neoplasm_opt());
            a.slurp_effect.set(crate::content::fx::Fx::neoplasm_heal().this());
            this.abilities.borrow_mut().push(a);
        }
        this.heal_flash.set(true);
        this.heal_color.set(crate::graphics::pal::Pal::neoplasm1);
        this
    }

    /// `NeoplasmUnitType(String name)`
    pub fn new(name: &str) -> &'static NeoplasmUnitType {
        let b = leak(Self::new_part(name));
        UnitType::init(b);
        b
    }
}
