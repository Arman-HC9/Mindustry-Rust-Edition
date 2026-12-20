// port of: Mindustry-160.8/core/src/mindustry/entities/comp/BuildingTetherComp.java

use std::rc::Rc;

use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Unitc)]
#[component]
pub struct BuildingTetherComp {
    building: Option<Rc<dyn Buildingc>>,
}

impl BuildingTetherComp {
    /// `update()`
    pub fn update<E: BuildingTetherc + ?Sized>(this: &E) {
        let invalid = match this.building() {
            None => true,
            Some(b) => !b.is_valid() || !std::ptr::eq(b.team(), this.team()),
        };
        if invalid {
            if let Some(me) = this.rc_unitc() {
                crate::gen_::call::Call::unit_despawn(Some(me.clone()));
            }
        }
    }
}
