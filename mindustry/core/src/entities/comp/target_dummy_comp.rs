// port of: Mindustry-160.8/core/src/mindustry/entities/comp/TargetDummyComp.java

use std::rc::Rc;

use mindustry_attrs::*;

use crate::gen_::*;
use crate::world::blocks::defense::target_dummy::TargetDummyBuild;

#[implements(Unitc, Healthc)]
#[component]
pub struct TargetDummyComp {
    building: Option<Rc<dyn Buildingc>>,
}

impl TargetDummyComp {
    /// `update()`
    pub fn update<E: TargetDummyc + ?Sized>(this: &E) {
        let invalid = match this.building() {
            None => true,
            Some(b) => !b.is_payload() && !b.is_valid(),
        };
        if invalid {
            // Don't despawn even if the building is on another team
            if let Some(me) = this.rc_unitc() {
                crate::gen_::call::Call::unit_despawn(Some(me.clone()));
            }
        }
    }

    /// `rawDamage(float amount)`
    #[replace]
    pub fn raw_damage<E: TargetDummyc + ?Sized>(this: &E, amount: f32) {
        if let Some(b) = this.building() {
            if let Some(td) = b.find_class::<TargetDummyBuild>() {
                td.dummy_hit(amount);
            }
        }
    }

    /// `canLand()`
    #[replace]
    pub fn can_land<E: TargetDummyc + ?Sized>(_this: &E) -> bool {
        // dummies should always respect the boost config even when the landing area is obstructed (usually by other dummies)
        true
    }
}
