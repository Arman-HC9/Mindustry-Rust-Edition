// port of: Mindustry-160.8/core/src/mindustry/entities/comp/ElevationMoveComp.java

use std::rc::Rc;

use mindustry_attrs::*;

use crate::entities::entity_collisions::{EntityCollisions, SolidPred};
use crate::gen_::*;

#[implements(Velc, Posc, Hitboxc, Unitc)]
#[component]
pub struct ElevationMoveComp {}

impl ElevationMoveComp {
    /// `solidity()`
    #[replace]
    pub fn solidity<E: ElevationMovec + ?Sized>(this: &E) -> Option<SolidPred> {
        if this.is_flying() || this.ignore_solids() { None } else { Some(Rc::new(EntityCollisions::solid)) }
    }
}
