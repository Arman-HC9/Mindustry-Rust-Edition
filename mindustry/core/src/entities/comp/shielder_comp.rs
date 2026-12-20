// port of: Mindustry-160.8/core/src/mindustry/entities/comp/ShielderComp.java

use mindustry_attrs::*;

use crate::gen_::*;

#[implements(Damagec, Teamc, Posc)]
#[component]
pub struct ShielderComp {}

impl ShielderComp {
    /// `absorb()`
    pub fn absorb<E: Shielderc + ?Sized>(_this: &E) {}
}
