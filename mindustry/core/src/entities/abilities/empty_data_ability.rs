// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/EmptyDataAbility.java

use crate::entities::abilities::ability::{leak, Ability, AbilityVt};

/// `EmptyDataAbility`
#[derive(Clone)]
pub struct EmptyDataAbility {
    pub ability: Ability,

}

impl std::ops::Deref for EmptyDataAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(EmptyDataAbility, ability);

impl EmptyDataAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt { ..Ability::AVT };

    /// The fields and the constructor body of `EmptyDataAbility()`.
    pub fn new_part() -> EmptyDataAbility {
        EmptyDataAbility {
            ability: Ability::new_part(),
        }
    }

    /// `EmptyDataAbility()`
    pub fn new() -> &'static EmptyDataAbility {
        leak(Self::new_part())
    }
}
